//! In-memory fixtures for the native shell. All evidence is authored locally.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum State {
    Ready,
    Failed,
    Loading,
    Empty,
}

pub struct Snapshot {
    pub title: &'static str,
    pub resource_id: &'static str,
    pub workload: &'static str,
    pub question: &'static str,
    pub answer: &'static str,
    pub event: &'static str,
    pub detail: &'static str,
    pub pods: &'static [&'static str],
    pub replicas: (usize, usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RunState {
    Reading,
    Streaming,
    Complete,
    Stopped,
}
pub struct Turn {
    pub prompt: crate::composer::Prompt,
    pub answer: Option<&'static str>,
    pub state: RunState,
}
pub struct Session {
    pub trace_expanded: bool,
    pub title: String,
    pub show_opening: bool,
    pub snapshot: Option<&'static Snapshot>,
    pub state: State,
    pub turns: Vec<Turn>,
}

impl Turn {
    pub fn output(&self) -> Option<&'static str> {
        let answer = self.answer?;
        Some(match self.state {
            RunState::Reading => "Reading the local fixture…",
            RunState::Streaming => answer.split_once(". ").map_or(answer, |(first, _)| first),
            RunState::Stopped => "Simulation stopped.",
            RunState::Complete => answer,
        })
    }
}

impl Session {
    fn sample_answer(&self, mode: &str) -> Option<&'static str> {
        let snapshot = self.snapshot?;
        Some(match self.state {
            State::Ready => snapshot.reply(mode),
            State::Failed => {
                "The sample read failed. Reload the snapshot to recover its recorded evidence."
            }
            State::Loading => "The snapshot is loading. Retry after the local read finishes.",
            State::Empty => return None,
        })
    }

    pub fn empty(title: String) -> Self {
        Self {
            title,
            trace_expanded: false,
            show_opening: false,
            snapshot: None,
            state: State::Empty,
            turns: vec![],
        }
    }

    pub fn fixtures() -> Vec<Self> {
        SAMPLES
            .iter()
            .zip([State::Ready, State::Failed])
            .map(|(sample, state)| Self {
                snapshot: Some(sample),
                show_opening: true,
                state,
                ..Self::empty(sample.title.into())
            })
            .collect()
    }

    pub fn submit(&mut self, prompt: &crate::composer::Prompt) -> RunState {
        if !self.show_opening && self.turns.is_empty() {
            let first_line = prompt.text.lines().next().unwrap_or_default();
            let mut chars = first_line.trim().chars();
            self.title = chars.by_ref().take(48).collect();
            if chars.next().is_some() {
                self.title.push('…');
            }
        }
        if self.snapshot.is_none() {
            let mut matches = SAMPLES.iter().filter(|sample| {
                prompt.text.eq_ignore_ascii_case(sample.workload)
                    || prompt.text.eq_ignore_ascii_case(sample.title)
                    || prompt
                        .context
                        .iter()
                        .any(|item| item.id == sample.resource_id)
            });
            if let (Some(sample), None) = (matches.next(), matches.next()) {
                self.use_sample(sample);
            }
        }
        let answer = self.sample_answer(prompt.mode);
        let state = if answer.is_some() {
            RunState::Reading
        } else {
            RunState::Complete
        };
        self.turns.push(Turn {
            answer,
            prompt: prompt.clone(),
            state,
        });
        state
    }

    pub fn choose_sample(&mut self, sample: &'static Snapshot) {
        self.use_sample(sample);
        if let Some(turn) = self.turns.last_mut() {
            turn.answer = Some(sample.reply(turn.prompt.mode));
        }
    }

    fn use_sample(&mut self, sample: &'static Snapshot) {
        self.snapshot = Some(sample);
        self.state = State::Ready;
    }
}

impl Snapshot {
    fn reply(&self, mode: &str) -> &'static str {
        if mode == "Plan" {
            "Inspect the workload readiness. Compare the event with the expected state and review the failing replica."
        } else {
            self.answer
        }
    }
}

pub const SAMPLES: &[Snapshot] = &[
    Snapshot {
        title: "Checkout rollout",
        resource_id: "sample:deploy:staging:checkout-api",
        workload: "checkout-api",
        question: "Why is the checkout rollout stalled?",
        answer: "Two of three replicas are ready. The new replica is running, but its readiness probe returns HTTP 503. It is still outside the service endpoints.",
        event: "Readiness probe failed",
        detail: "GET /ready returned HTTP 503.",
        pods: &[
            "checkout-api-7cf8",
            "checkout-api-86a1",
            "checkout-api-9db2",
        ],
        replicas: (2, 3),
    },
    Snapshot {
        title: "Worker restarts",
        resource_id: "sample:deploy:staging:queue-worker",
        workload: "queue-worker",
        question: "Why is the queue worker restarting?",
        answer: "The worker exited after reaching its memory limit. The last termination reason in this snapshot is OOMKilled.",
        event: "Container restarted",
        detail: "Previous termination: OOMKilled.",
        pods: &["queue-worker-b15a"],
        replicas: (0, 1),
    },
];
