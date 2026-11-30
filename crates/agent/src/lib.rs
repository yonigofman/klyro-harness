//! Bounded, executor-independent investigation runs shared by the CLI and desktop.
#![forbid(unsafe_code)]

mod fixture;
mod models;
pub use models::ModelInfo;
mod privacy;
pub use async_trait::async_trait;
pub use fixture::{FixtureProvider, FixtureTool};
use futures::{FutureExt, select_biased};
pub use klyro_policy::Risk;
use klyro_policy::allowed;
use std::sync::Arc;
use std::time::{Duration, Instant};
pub use tokio_util::sync::CancellationToken;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunId {
    pub session: u64,
    pub turn: u64,
}

pub struct Request<'a> {
    pub id: RunId,
    pub question: &'a str,
}

#[derive(Clone, Copy)]
pub struct Limits {
    pub steps: usize,
    pub duration: Duration,
    pub bytes: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            steps: 12,
            duration: Duration::from_secs(30),
            bytes: 32 * 1024,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Failure {
    #[error("The run reached its step limit.")]
    Steps,
    #[error("The run timed out.")]
    Timeout,
    #[error("The run exceeded its data limit.")]
    Size,
    #[error("The run was stopped.")]
    Cancelled,
    #[error("The provider is unavailable or returned an invalid response.")]
    Provider,
    #[error("Your provider session has expired. Sign in again and resend your prompt.")]
    SignIn,
    #[error("The provider usage limit was reached. Check your plan and retry later.")]
    UsageLimit,
    #[error("The selected fixture could not be read.")]
    Tool,
}

/// Only registered names can appear in audit events. The step correlates a read with its outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub run: RunId,
    pub sequence: usize,
    pub step: usize,
    pub kind: EventKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventKind {
    Started,
    Requested(Option<&'static str>),
    Denied,
    Read(&'static str),
    AnswerDelta(String),
    Surface(Arc<klyro_genui::Surface>),
    SurfaceRejected(klyro_genui::Rejection),
    Usage(TokenUsage),
    Finished(Result<(), Failure>),
}

/// Counts reported by the provider for this turn. Mock runs supply no counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TokenUsage {
    pub input: u64,
    pub output: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadInput {
    SelectedFixture,
    AttachedResource(usize),
    CurrentNamespace,
}

pub struct Reading(pub String);

pub enum Observation {
    Denied,
    Read(Reading),
}

pub enum Step {
    Read {
        name: String,
        input: ReadInput,
    },
    /// One complete Markdown block or group of blocks. The runtime supplies paragraph breaks.
    Paragraph(String),
    /// A literal piece of an already-formatted provider response.
    TextDelta(String),
    Surface {
        revision: u32,
        patches: String,
    },
    Usage(TokenUsage),
    Finish,
}

#[async_trait]
pub trait Provider: Send {
    async fn next(
        &mut self,
        question: &str,
        observation: Option<&Observation>,
    ) -> Result<Step, Failure>;
}

#[async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &'static str;
    fn risk(&self) -> Risk;
    async fn read(&self, input: ReadInput) -> Result<Reading, Failure>;
}

/// Delivers ordered events as work happens. Dropping the future drops in-flight I/O.
/// Cancellation and the shared deadline cover both provider and tool awaits.
pub async fn run(
    request: Request<'_>,
    provider: &mut dyn Provider,
    tools: &[&dyn Tool],
    limits: Limits,
    cancel: &CancellationToken,
    mut on_event: impl FnMut(Event),
) -> Result<(), Failure> {
    let mut sequence = 0;
    let mut emit = |step, kind| {
        on_event(Event {
            run: request.id,
            sequence,
            step,
            kind,
        });
        sequence += 1;
    };
    emit(0, EventKind::Started);
    let mut step = 0;
    let started = Instant::now();
    let result = {
        let execute = async {
            let mut budget = privacy::Budget(limits.bytes);
            let question = budget.text(request.question)?;
            let mut observation = None;
            let mut answering = false;
            let mut surface = klyro_genui::Surface::default();
            for n in 1..=limits.steps {
                step = n;
                if cancel.is_cancelled() {
                    return Err(Failure::Cancelled);
                }
                if started.elapsed() >= limits.duration {
                    return Err(Failure::Timeout);
                }
                match provider.next(question, observation.as_ref()).await? {
                    Step::Read { name, input } => {
                        budget.take(name.len())?;
                        let tool = tools.iter().find(|tool| tool.name() == name);
                        emit(n, EventKind::Requested(tool.map(|tool| tool.name())));
                        observation = Some(match tool {
                            Some(tool) if allowed(tool.risk()) => {
                                if cancel.is_cancelled() {
                                    return Err(Failure::Cancelled);
                                }
                                let reading = tool.read(input).await?;
                                let clean = budget.text(&reading.0)?;
                                emit(n, EventKind::Read(tool.name()));
                                Observation::Read(Reading(clean.to_owned()))
                            }
                            _ => {
                                emit(n, EventKind::Denied);
                                Observation::Denied
                            }
                        });
                    }
                    Step::Paragraph(text) => {
                        let prefix = if answering { "\n\n" } else { "" };
                        budget.take(prefix.len())?;
                        let clean = budget.text(&text)?;
                        let delta = format!("{prefix}{clean}");
                        emit(n, EventKind::AnswerDelta(delta));
                        answering = true;
                    }
                    Step::TextDelta(text) => {
                        let clean = budget.text(&text)?;
                        emit(n, EventKind::AnswerDelta(clean.to_owned()));
                        answering = true;
                    }
                    Step::Surface { revision, patches } => {
                        let clean = budget.text(&patches)?;
                        let result = if matches!(observation, Some(Observation::Read(_))) {
                            surface.apply_with_text_policy(revision, clean, |label| {
                                privacy::redact(label) == label
                            })
                        } else {
                            Err(klyro_genui::Rejection::MissingSource)
                        };
                        let event = match result {
                            Ok(()) => EventKind::Surface(Arc::new(surface.clone())),
                            Err(reason) => EventKind::SurfaceRejected(reason),
                        };
                        emit(n, event);
                    }
                    Step::Usage(counts) => emit(n, EventKind::Usage(counts)),
                    Step::Finish => return Ok(()),
                }
            }
            Err(Failure::Steps)
        };
        select_biased! {
            _ = cancel.cancelled().fuse() => Err(Failure::Cancelled),
            _ = async_io::Timer::after(limits.duration).fuse() => Err(Failure::Timeout),
            result = execute.fuse() => result,
        }
    };
    emit(step, EventKind::Finished(result));
    result
}

#[cfg(test)]
mod tests;
