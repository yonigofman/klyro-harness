//! The workspace window: the shell that composes session navigation, the
//! conversation, the evidence inspector and the command palette, and owns the
//! commands that act on the active session.
//!
//! State ownership: the session collection belongs to
//! [`SessionStore`](crate::sessions::SessionStore), each session's prompt and
//! local model settings belong to its own [`AgentComposer`], and this view
//! owns only what the window itself needs — which session is open, what is
//! visible, and where focus is.
mod commands;
mod inspector;
mod layout;
mod palette;
mod sidebar;
mod transcript;

use crate::actions::FocusComposer;
use crate::composer::{AgentComposer, ComposerEvent, SAMPLE_MODELS};
use crate::prefs;
use crate::sessions::{RunState, Session, SessionId, SessionIds, SessionStore, State};
use crate::ui::Brand;
use gpui_kit::component::{
    command::CommandState,
    input::{InputEvent as FieldEvent, InputState},
};
use gpui_kit::{prelude::*, *};
use std::time::Duration;

/// The session being renamed in the sidebar, and the input that holds the
/// pending title.
struct Rename {
    session: SessionId,
    input: Entity<InputState>,
}

pub struct Workspace {
    store: SessionStore,
    /// One composer per session, in the store's order. A composer keeps its
    /// session's unsent draft and local model settings while another session
    /// is open.
    composers: Vec<Entity<AgentComposer>>,
    rename: Option<Rename>,
    /// Sidebar title filter. Retained so the query survives a redraw.
    filter: Entity<InputState>,
    palette: Entity<CommandState>,
    palette_open: bool,
    start_focus: FocusHandle,
    show_evidence: bool,
    rail: bool,
    events_tab: bool,
    scroll: ScrollHandle,
    sidebar_scroll: ScrollHandle,
    brand: Brand,
}

impl Workspace {
    /// The window's own entry point: the saved preferences plus either the
    /// recorded fixtures or an empty workspace.
    pub fn launch(empty: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut ids = SessionIds::default();
        let sessions = if empty {
            Vec::new()
        } else {
            crate::fixtures::sessions(&mut ids)
        };
        Self::with_sessions(SessionStore::new(sessions, ids), window, cx)
    }

    /// Builds a workspace over an existing store. Tests use this to start from
    /// a known collection.
    pub fn with_sessions(store: SessionStore, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let composers = store
            .all()
            .iter()
            .map(|session| {
                Self::make_composer(session.id, session.state == State::Failed, window, cx)
            })
            .collect::<Vec<_>>();
        let start_focus = cx.focus_handle();
        if let Some(first) = composers.first() {
            first.read(cx).editor.focus_handle(cx).focus(window, cx);
        } else {
            start_focus.focus(window, cx);
        }
        let filter = cx.new(|cx| InputState::new(window, cx).placeholder("Find a session…"));
        cx.subscribe_in(&filter, window, |_, _, _: &FieldEvent, _, cx| cx.notify())
            .detach();
        Self {
            composers,
            rail: prefs::get(cx).sidebar_collapsed(),
            show_evidence: prefs::get(cx).inspector_visible(),
            store,
            rename: None,
            filter,
            palette: cx.new(|cx| CommandState::new(window, cx)),
            palette_open: false,
            start_focus,
            events_tab: false,
            scroll: ScrollHandle::new(),
            sidebar_scroll: ScrollHandle::new(),
            brand: Brand::new(),
        }
    }

    /// The session collection, for tests and for surfaces that only read it.
    #[cfg(any(test, feature = "capture"))]
    pub fn sessions(&self) -> &SessionStore {
        &self.store
    }

    #[cfg(test)]
    pub fn sessions_mut(&mut self) -> &mut SessionStore {
        &mut self.store
    }

    /// Submits a prompt into the active session, so a review frame shows a
    /// complete exchange rather than only the opening finding.
    #[cfg(feature = "capture")]
    pub fn seed_turn(&mut self, text: &str, cx: &mut Context<Self>) {
        let prompt = crate::composer::Prompt {
            text: text.to_owned(),
            mode: crate::composer::DEFAULT_MODE,
            model: "Atlas",
            effort: Some("Medium"),
            context: vec![],
            skills: vec![],
        };
        if let Some(session) = self.store.active_mut() {
            session.submit(&prompt);
            if let Some(turn) = session.turns.last_mut() {
                turn.state = crate::sessions::RunState::Complete;
            }
        }
        self.scroll.scroll_to_bottom();
        cx.notify();
    }

    /// Opens the active session's recorded tool calls and scrolls to them,
    /// for the review frames.
    #[cfg(feature = "capture")]
    pub fn expand_tool_calls(&mut self, cx: &mut Context<Self>) {
        if let Some(session) = self.store.active_mut() {
            session.trace_expanded = true;
        }
        self.scroll.scroll_to_bottom();
        cx.notify();
    }

    /// The composer at a storage position, for tests.
    #[cfg(test)]
    pub fn composer_at(&self, index: usize) -> &Entity<AgentComposer> {
        &self.composers[index]
    }

    /// Whether the evidence inspector is showing, for tests.
    #[cfg(test)]
    pub fn evidence_visible(&self) -> bool {
        self.show_evidence
    }

    /// The transcript's scroll handle, for tests that check its geometry.
    #[cfg(test)]
    pub fn transcript_scroll(&self) -> &ScrollHandle {
        &self.scroll
    }

    pub(crate) fn active_session(&self) -> &Session {
        self.store
            .active()
            .expect("the workspace renders a session only while one is open")
    }

    pub(crate) fn active_composer(&self) -> &Entity<AgentComposer> {
        &self.composers[self.store.active_index()]
    }

    /// The composer that belongs to one session.
    #[cfg(test)]
    pub fn composer(&self, session: SessionId) -> Option<&Entity<AgentComposer>> {
        self.composers.get(self.store.index_of(session)?)
    }

    fn active_id(&self) -> Option<SessionId> {
        self.store.active_id()
    }

    /// Wires one session's composer to the simulated run loop. The closure
    /// resolves its session by identity, because pinning and deletion change
    /// the row order.
    fn make_composer(
        session: SessionId,
        catalog_unavailable: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<AgentComposer> {
        let composer =
            cx.new(|cx| AgentComposer::new(SAMPLE_MODELS, catalog_unavailable, window, cx));
        cx.subscribe_in(
            &composer,
            window,
            move |this, composer, event, window, cx| {
                let Some(index) = this.store.index_of(session) else {
                    return;
                };
                let active = index == this.store.active_index();
                match event {
                    ComposerEvent::Send(prompt) => {
                        let entry = this.store.get_mut(index).expect("the session exists");
                        let turn = entry.turns.len();
                        let state = entry.submit(prompt);
                        let title = entry.title.clone();
                        let named = turn == 0 && !entry.show_opening;
                        if named && active {
                            window.set_window_title(&format!("{title} · Klyro"));
                        }
                        if active {
                            this.scroll.scroll_to_bottom();
                        }
                        if state == RunState::Complete {
                            composer.update(cx, |composer, cx| {
                                composer.running = false;
                                cx.notify();
                            });
                            cx.notify();
                            return;
                        }
                        Self::advance_turn(session, turn, cx);
                    }
                    ComposerEvent::Stop => {
                        if let Some(turn) = this
                            .store
                            .get_mut(index)
                            .and_then(|session| session.turns.last_mut())
                        {
                            turn.state = RunState::Stopped;
                        }
                        composer.update(cx, |composer, cx| {
                            composer.running = false;
                            cx.notify()
                        });
                    }
                }
                cx.notify();
            },
        )
        .detach();
        composer
    }

    /// Moves a simulated turn from reading to streaming to complete, unless it
    /// was stopped or its session was deleted.
    fn advance_turn(session: SessionId, turn: usize, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            for (delay, state) in [(850, RunState::Streaming), (1650, RunState::Complete)] {
                cx.background_executor()
                    .timer(Duration::from_millis(delay))
                    .await;
                let running = this.update(cx, |this, cx| {
                    let Some(index) = this.store.index_of(session) else {
                        return false;
                    };
                    let Some(entry) = this
                        .store
                        .get_mut(index)
                        .and_then(|session| session.turns.get_mut(turn))
                    else {
                        return false;
                    };
                    if entry.state == RunState::Stopped {
                        return false;
                    }
                    entry.state = state;
                    if state == RunState::Complete {
                        this.composers[index].update(cx, |composer, cx| {
                            composer.running = false;
                            cx.notify()
                        });
                    }
                    if index == this.store.active_index() {
                        this.scroll.scroll_to_bottom();
                    }
                    cx.notify();
                    true
                });
                if !matches!(running, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }

    fn select(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if !self.store.set_active(index) {
            return;
        }
        if let Some(composer) = self.composers.get(index) {
            composer.update(cx, |composer, cx| composer.close_picker(cx));
        }
        self.rename = None;
        window.set_window_title(&format!("{} · Klyro", self.active_session().title));
        self.events_tab = false;
        self.scroll = ScrollHandle::new();
        self.focus_composer(&FocusComposer, window, cx);
        cx.notify();
    }

    pub(crate) fn select_session(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(index) = self.store.index_of(session) {
            self.select(index, window, cx);
        }
    }

    pub(crate) fn focus_composer(
        &mut self,
        _: &FocusComposer,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(composer) = self.composers.get(self.store.active_index()) {
            composer.update(cx, |composer, cx| composer.focus(window, cx));
        }
    }
}
