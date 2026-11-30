//! Applies runtime events to the originating turn, including when a different session is open.
use super::{RunState, SessionId, Workspace};
use gpui_kit::prelude::*;
use klyro_agent::{
    CancellationToken, EventKind, Failure, FixtureProvider, FixtureTool, Limits, Request, RunId,
    run,
};

pub(super) enum Source {
    Fixture(&'static str),
    Subscription {
        provider: Box<dyn klyro_agent::Provider>,
        investigation: Option<super::investigation::Investigation>,
    },
}

/// Only successful ChatGPT exchanges from this session are eligible for replay.
pub(super) fn chat_input(
    prior: &[crate::sessions::Turn],
    prompt: &crate::composer::Prompt,
) -> String {
    let mut messages = Vec::new();
    let mut remaining = 12 * 1024;
    for turn in prior
        .iter()
        .rev()
        .filter(|turn| {
            !turn.prompt.model.provider.is_demo()
                && turn.state == RunState::Complete
                && turn.prompt.kubernetes_scope.is_none()
        })
        .take(6)
    {
        let Some(answer) = turn.answer.as_deref() else {
            continue;
        };
        let size = answer.len() + turn.prompt.text.len();
        if size > remaining {
            break;
        }
        remaining -= size;
        messages.push(serde_json::json!({"user":turn.prompt.text,"assistant":answer}));
    }
    let context = crate::fixtures::selected_context(&prompt.context);
    let live: Vec<_> = super::investigation::targets(prompt)
        .into_iter()
        .enumerate()
        .map(|(index, item)| {
            serde_json::json!({
                "resource": index + 1, "kind": item.resource_type.as_ref(),
                "name": item.name.as_ref(), "namespace": item.namespace.as_ref()
            })
        })
        .collect();
    if messages.is_empty() && context.is_empty() && live.is_empty() {
        return prompt.text.clone();
    }
    messages.reverse();
    serde_json::json!({
        "previous_exchanges": messages,
        "current_user_message": prompt.text,
        "selected_context": context,
        "selected_kubernetes_resources": live
    })
    .to_string()
}

impl Workspace {
    pub(super) fn cancel_run(&mut self, session: SessionId) {
        if let Some(cancel) = self.runs.remove(&session) {
            cancel.cancel();
        }
    }

    pub(super) fn start_run(
        &mut self,
        session: SessionId,
        turn: usize,
        id: RunId,
        question: String,
        source: Source,
        cx: &mut Context<Self>,
    ) {
        let show_replicas = self
            .store
            .by_id(session)
            .and_then(|s| s.turns.get(turn))
            .is_some_and(|t| t.evidence.is_some());
        self.cancel_run(session);
        let cancel = CancellationToken::new();
        self.runs.insert(session, cancel.clone());
        let timer = cx.background_executor().clone();
        cx.spawn(async move |workspace, cx| {
            let fixture_tool;
            let mut provider: Box<dyn klyro_agent::Provider>;
            let mut limits = Limits::default();
            let investigation;
            let scoped_tools;
            let tools: Vec<&dyn klyro_agent::Tool>;
            match source {
                Source::Fixture(fixture) => {
                    investigation = None;
                    provider = Box::new(
                        FixtureProvider::new(move |duration| timer.timer(duration))
                            .with_replica_surface(show_replicas),
                    );
                    fixture_tool = FixtureTool(fixture);
                    tools = vec![&fixture_tool];
                }
                Source::Subscription {
                    provider: subscription,
                    investigation: attached,
                } => {
                    provider = subscription;
                    investigation = attached;
                    scoped_tools = investigation
                        .as_ref()
                        .map(|reads| reads.tools())
                        .unwrap_or_default();
                    tools = scoped_tools
                        .iter()
                        .map(|tool| tool as &dyn klyro_agent::Tool)
                        .collect();
                    limits.steps = 2048;
                    limits.duration = std::time::Duration::from_secs(120);
                }
            }
            let _ = run(
                Request {
                    id,
                    question: &question,
                },
                provider.as_mut(),
                &tools,
                limits,
                &cancel,
                |event| {
                    let _ = workspace.update(cx, |this, cx| {
                        let Some(index) = this.store.index_of(session) else {
                            return;
                        };
                        let Some(entry) = this
                            .store
                            .get_mut(index)
                            .and_then(|s| s.turns.get_mut(turn))
                        else {
                            return;
                        };
                        if !matches!(
                            event.kind,
                            EventKind::AnswerDelta(_) | EventKind::Surface(_)
                        ) {
                            entry.activity.push(event.clone());
                        }
                        if entry.state == RunState::Stopped {
                            cx.notify();
                            return;
                        }
                        match event.kind {
                            EventKind::Read(_) => {
                                if let Some(reads) = &investigation {
                                    entry.reports = reads.reports();
                                }
                            }
                            EventKind::Surface(surface) => entry.surface = Some(surface),
                            EventKind::AnswerDelta(text) => {
                                entry.answer.get_or_insert_with(String::new).push_str(&text);
                                entry.state = RunState::Streaming;
                            }
                            EventKind::Finished(result) => {
                                entry.state = match result {
                                    Ok(()) => RunState::Complete,
                                    Err(Failure::Cancelled) => RunState::Stopped,
                                    Err(error) => {
                                        if error == Failure::SignIn {
                                            crate::providers::Account::expired(cx);
                                        }
                                        let answer = entry.answer.get_or_insert_default();
                                        if !answer.is_empty() {
                                            answer.push_str("\n\n");
                                        }
                                        answer.push_str(&error.to_string());
                                        RunState::Failed
                                    }
                                };
                                this.runs.remove(&session);
                                this.composers[index].update(cx, |composer, cx| {
                                    composer.running = false;
                                    cx.notify();
                                });
                            }
                            _ => {}
                        }
                        if index == this.store.active_index() {
                            this.scroll.scroll_to_bottom();
                        }
                        cx.notify();
                    });
                },
            )
            .await;
        })
        .detach();
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        for token in self.runs.values() {
            token.cancel();
        }
    }
}
