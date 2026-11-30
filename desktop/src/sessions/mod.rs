//! Session domain state: identity, titles, pinning, activity and the
//! conversation itself. No GPUI and no mock data live here; the fixtures that
//! populate a local workspace are in [`crate::fixtures`].
//!
//! The workspace keeps sessions in creation order and addresses them by
//! [`SessionId`]. Only the allowlisted metadata in `metadata` crosses the disk boundary.
use std::time::{Duration, SystemTime};

/// Stable identity for one investigation. Element IDs, menus and persistence
/// derive from this value rather than from a row index, so pinning, renaming,
/// duplicating and deleting cannot move state between sessions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SessionId(u64);

impl SessionId {
    /// The identity as a number, for element IDs and persistence.
    pub fn get(self) -> u64 {
        self.0
    }
}

/// Hands out session identities in creation order. An identity is never
/// reused, so a deleted session cannot be confused with its successor.
#[derive(Default)]
pub struct SessionIds(u64);

impl SessionIds {
    /// The next unused identity.
    pub fn allocate(&mut self) -> SessionId {
        self.0 += 1;
        SessionId(self.0)
    }
}

/// Where a session belongs in the sidebar's recency grouping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recency {
    Today,
    Yesterday,
    Older,
}

impl Recency {
    /// The sidebar group heading.
    pub fn title(self) -> &'static str {
        match self {
            Self::Today => "Today",
            Self::Yesterday => "Yesterday",
            Self::Older => "Older",
        }
    }

    /// The group for `moment` relative to `now`, by local calendar day rather
    /// than by elapsed hours: a session touched at 23:50 is "Yesterday" at
    /// 00:10, not "Today".
    pub fn of(moment: SystemTime, now: SystemTime) -> Self {
        let day = |at: SystemTime| chrono::DateTime::<chrono::Local>::from(at).date_naive();
        match (day(now) - day(moment)).num_days() {
            ..=0 => Self::Today,
            1 => Self::Yesterday,
            _ => Self::Older,
        }
    }

    /// Groups in sidebar order.
    pub const ORDER: [Self; 3] = [Self::Today, Self::Yesterday, Self::Older];
}

/// A local date and time for a session tooltip.
pub fn stamp(at: SystemTime) -> String {
    chrono::DateTime::<chrono::Local>::from(at)
        .format("%-d %b %H:%M")
        .to_string()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum State {
    Ready,
    Failed,
    Loading,
    Empty,
}

#[derive(Clone, Copy)]
pub struct Replica {
    pub name: &'static str,
    pub ready: bool,
}
pub struct Snapshot {
    pub title: &'static str,
    pub resource_id: &'static str,
    pub workload: &'static str,
    pub question: &'static str,
    /// The finding, as Markdown. The transcript renders it with the shared
    /// text view, so emphasis, lists and fenced code are the author's choice
    /// rather than a special case in the view.
    pub answer: &'static str,
    pub event: &'static str,
    pub detail: &'static str,
    pub pods: &'static [Replica],
    /// The reads this finding came from, in the order they ran.
    pub tools: &'static [crate::conversation::ToolCall],
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RunState {
    Reading,
    Streaming,
    Complete,
    Stopped,
    Failed,
}

#[derive(Clone)]
pub struct Turn {
    pub surface: Option<std::sync::Arc<klyro_genui::Surface>>,
    pub reports: Vec<std::sync::Arc<crate::workspace::investigation::Report>>,
    pub selected_live_pod: Option<(usize, String)>,
    pub expanded_report: Option<usize>,
    pub evidence: Option<&'static Snapshot>,
    pub prompt: crate::composer::Prompt,
    pub activity: Vec<klyro_agent::Event>,
    pub activity_expanded: bool,
    pub answer: Option<String>,
    pub state: RunState,
}

pub struct Session {
    pub id: SessionId,
    pub trace_expanded: bool,
    pub selected_replica: Option<&'static str>,
    pub title: String,
    pub pinned: bool,
    pub created_at: SystemTime,
    pub last_activity: SystemTime,
    pub show_opening: bool,
    pub snapshot: Option<&'static Snapshot>,
    pub state: State,
    pub turns: Vec<Turn>,
    pub turn_count: u64,
}

/// In-memory session and composer snapshot used for duplication checks.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone)]
pub struct SessionRecord {
    pub id: SessionId,
    pub title: String,
    pub pinned: bool,
    pub created_at: SystemTime,
    pub last_activity: SystemTime,
    /// Resource identity of the attached infrastructure snapshot, if any.
    pub snapshot: Option<&'static str>,
    pub turns: usize,
    pub draft: crate::composer::Draft,
}

impl Turn {
    pub fn output(&self) -> Option<&str> {
        match self.state {
            RunState::Reading if !self.prompt.model.provider.is_demo() => {
                Some("Waiting for a response…")
            }
            RunState::Stopped if !self.prompt.model.provider.is_demo() => {
                Some(self.answer.as_deref().unwrap_or("Response stopped."))
            }
            RunState::Reading => Some("Reading the local fixture…"),
            RunState::Stopped => Some("Simulation stopped."),
            _ => self.answer.as_deref(),
        }
    }
}

impl Session {
    pub(crate) fn sample_answer(&self, mode: &str) -> Option<&'static str> {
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

    pub fn empty(id: SessionId, title: String) -> Self {
        let now = SystemTime::now();
        Self {
            id,
            title,
            pinned: false,
            created_at: now,
            last_activity: now,
            trace_expanded: false,
            selected_replica: None,
            show_opening: false,
            snapshot: None,
            state: State::Empty,
            turns: vec![],
            turn_count: 0,
        }
    }

    /// A session that opens on a recorded snapshot, `age` before now.
    pub fn from_snapshot(
        id: SessionId,
        snapshot: &'static Snapshot,
        state: State,
        age: Duration,
    ) -> Self {
        let now = SystemTime::now();
        Self {
            snapshot: Some(snapshot),
            show_opening: true,
            state,
            last_activity: now - age,
            created_at: now - age,
            ..Self::empty(id, snapshot.title.into())
        }
    }

    /// A copy of this session under a new identity: the same conversation and
    /// evidence, its own unpinned place in the sidebar and its own activity.
    pub fn duplicate(&self, id: SessionId) -> Self {
        Self {
            id,
            title: format!("{} copy", self.title),
            pinned: false,
            trace_expanded: self.trace_expanded,
            show_opening: self.show_opening,
            snapshot: self.snapshot,
            state: self.state,
            turn_count: self.turn_count,
            turns: self
                .turns
                .iter()
                .cloned()
                .map(|mut turn| {
                    if matches!(turn.state, RunState::Reading | RunState::Streaming) {
                        turn.state = RunState::Stopped;
                    }
                    turn
                })
                .collect(),
            ..Self::empty(id, String::new())
        }
    }

    /// Accepts a new title. A blank or unchanged entry keeps the old one, so a
    /// dismissed rename cannot leave a session unnamed.
    pub fn rename(&mut self, title: &str) -> bool {
        let title = title.trim();
        if title.is_empty() || title == self.title {
            return false;
        }
        self.title = title.to_owned();
        true
    }

    pub fn recency(&self, now: SystemTime) -> Recency {
        Recency::of(self.last_activity, now)
    }

    /// Snapshot of the full in-memory session, including the live draft.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn record(&self, draft: crate::composer::Draft) -> SessionRecord {
        SessionRecord {
            id: self.id,
            title: self.title.clone(),
            pinned: self.pinned,
            created_at: self.created_at,
            last_activity: self.last_activity,
            snapshot: self.snapshot.map(|snapshot| snapshot.resource_id),
            turns: self.turns.len(),
            draft,
        }
    }

    pub fn submit(&mut self, prompt: &crate::composer::Prompt) -> RunState {
        if !self.show_opening && self.turn_count == 0 {
            let first_line = prompt.text.lines().next().unwrap_or_default();
            let mut chars = first_line.trim().chars();
            self.title = chars.by_ref().take(48).collect();
            if chars.next().is_some() {
                self.title.push('…');
            }
        }
        if prompt.model.provider.is_demo() && self.snapshot.is_none() {
            let mut matches = crate::fixtures::SAMPLES.iter().filter(|sample| {
                prompt.text.eq_ignore_ascii_case(sample.workload)
                    || prompt.text.eq_ignore_ascii_case(sample.title)
                    || prompt
                        .context
                        .iter()
                        .any(|mention| mention.item.id == sample.resource_id)
            });
            if let (Some(sample), None) = (matches.next(), matches.next()) {
                self.use_sample(sample);
            }
        }
        let state = if !prompt.model.provider.is_demo() || self.sample_answer(prompt.mode).is_some()
        {
            RunState::Reading
        } else {
            RunState::Complete
        };
        self.turn_count += 1;
        self.turns.push(Turn {
            surface: None,
            reports: Vec::new(),
            selected_live_pod: None,
            expanded_report: None,
            evidence: self
                .snapshot
                .filter(|_| prompt.model.provider.is_demo() && self.state == State::Ready),
            answer: None,
            activity: Vec::new(),
            activity_expanded: false,
            prompt: prompt.clone(),
            state,
        });
        self.last_activity = SystemTime::now();
        state
    }

    pub fn choose_sample(&mut self, sample: &'static Snapshot) {
        self.use_sample(sample);
        if let Some(turn) = self.turns.last_mut() {
            turn.answer = Some(sample.reply(turn.prompt.mode).to_owned());
        }
        self.last_activity = SystemTime::now();
    }

    fn use_sample(&mut self, sample: &'static Snapshot) {
        self.selected_replica = None;
        self.snapshot = Some(sample);
        self.state = State::Ready;
    }
}

impl Snapshot {
    pub fn readiness(&self) -> (usize, usize) {
        (
            self.pods.iter().filter(|pod| pod.ready).count(),
            self.pods.len(),
        )
    }

    fn reply(&self, mode: &str) -> &'static str {
        if mode == "Plan" {
            "Inspect the workload readiness. Compare the event with the expected state and review the failing replica."
        } else {
            self.answer
        }
    }
}

mod metadata;
pub use metadata::MetadataWriter;
mod store;
pub use store::{SessionGroup, SessionStore};
