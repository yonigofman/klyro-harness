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
mod execution;
mod generated;
#[cfg(any(test, feature = "capture"))]
pub(crate) use generated::ReplicaIntent;
mod inspector;
pub(crate) mod investigation;
mod kubernetes;
mod layout;
mod observations;
mod palette;
mod sidebar;
mod transcript;

use crate::actions::FocusComposer;
use crate::composer::{AgentComposer, ComposerEvent};
use crate::prefs;
use crate::sessions::{
    MetadataWriter, RunState, Session, SessionId, SessionIds, SessionStore, State,
};
use crate::ui::Brand;
use gpui_kit::component::{
    command::CommandState,
    input::{InputEvent as FieldEvent, InputState},
};
use gpui_kit::{prelude::*, *};
use klyro_agent::CancellationToken;
use std::collections::HashMap;

/// The session being renamed in the sidebar, and the input that holds the
/// pending title.
struct Rename {
    session: SessionId,
    input: Entity<InputState>,
}

pub struct Workspace {
    store: SessionStore,
    runs: HashMap<SessionId, CancellationToken>,
    cluster_panels: HashMap<SessionId, Entity<kubernetes::KubernetesPanel>>,
    show_kubernetes: bool,
    metadata: Option<MetadataWriter>,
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
    previous_scroll_max: std::rc::Rc<std::cell::Cell<Option<Pixels>>>,
    sidebar_scroll: ScrollHandle,
    brand: Brand,
}

impl Workspace {
    /// The window's own entry point: the saved preferences plus either the
    /// recorded fixtures or an empty workspace.
    pub fn launch(empty: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let persisted = prefs::get(cx)
            .session_metadata_path()
            .filter(|_| !empty)
            .and_then(|path| match MetadataWriter::open(path) {
                Ok(parts) => Some(parts),
                Err(_) => {
                    eprintln!(
                        "Klyro could not open session metadata. This window is in memory only."
                    );
                    None
                }
            });
        let (metadata, restored) = persisted
            .map(|(writer, store)| (Some(writer), store))
            .unwrap_or_default();
        let fresh = restored.is_none();
        let store = restored.unwrap_or_else(|| {
            let mut ids = SessionIds::default();
            let sessions = if empty {
                vec![]
            } else if !cx.global::<crate::providers::LaunchProvider>().0.is_demo() {
                vec![crate::sessions::Session::empty(
                    ids.allocate(),
                    "New session".into(),
                )]
            } else {
                crate::fixtures::sessions(&mut ids)
            };
            SessionStore::new(sessions, ids)
        });
        let mut workspace = Self::with_sessions(store, window, cx);
        workspace.metadata = metadata;
        if fresh && let Some(session) = workspace.active_id() {
            workspace.connect_new_session(session, window, cx);
        }
        workspace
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
        if let Some(first) = composers.get(store.active_index()) {
            first.read(cx).editor.focus_handle(cx).focus(window, cx);
        } else {
            start_focus.focus(window, cx);
        }
        let filter = cx.new(|cx| InputState::new(window, cx).placeholder("Find a session…"));
        cx.subscribe_in(&filter, window, |_, _, _: &FieldEvent, _, cx| cx.notify())
            .detach();
        Self {
            composers,
            runs: HashMap::new(),
            cluster_panels: HashMap::new(),
            show_kubernetes: false,
            metadata: None,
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
            previous_scroll_max: Default::default(),
            sidebar_scroll: ScrollHandle::new(),
            brand: Brand::new(),
        }
    }

    fn open_cluster_panel(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.cluster_panels.entry(session).or_insert_with(|| {
            let panel = cx.new(|cx| kubernetes::KubernetesPanel::new(window, cx));
            cx.observe(&panel, move |this, panel, cx| {
                if let Some(index) = this.store.index_of(session) {
                    let catalog = panel.read(cx).live_catalog();
                    if catalog.is_none()
                        && this.composers[index].read(cx).has_live_catalog(cx)
                        && this
                            .store
                            .get(index)
                            .and_then(|entry| entry.turns.last())
                            .is_some_and(|turn| turn.prompt.kubernetes_scope.is_some())
                    {
                        this.cancel_run(session);
                    }
                    this.composers[index]
                        .update(cx, |composer, cx| composer.set_live_catalog(catalog, cx));
                }
                cx.notify();
            })
            .detach();
            panel
        });
    }

    fn connect_new_session(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(approved) = prefs::get(cx).approved_default_context().map(str::to_owned) else {
            return;
        };
        self.open_cluster_panel(session, window, cx);
        self.cluster_panels[&session]
            .update(cx, |panel, cx| panel.connect_default(approved, window, cx));
    }

    fn focus_cluster_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let id = self.active_session().id;
        self.open_cluster_panel(id, window, cx);
        if let Some(panel) = self.cluster_panels.get(&id) {
            panel.update(cx, |panel, cx| panel.focus(window, cx));
        }
    }

    #[cfg(test)]
    pub(crate) fn use_test_live_catalog(
        &mut self,
        catalog: Option<crate::context::LiveCatalog>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id = self.active_session().id;
        self.open_cluster_panel(id, window, cx);
        self.cluster_panels[&id].update(cx, |panel, cx| panel.use_test_live_catalog(catalog, cx));
    }

    #[cfg(test)]
    pub(crate) fn selected_cluster_scope(&self, cx: &App) -> Option<klyro_kubernetes::Scope> {
        self.cluster_panels
            .get(&self.active_session().id)?
            .read(cx)
            .selected_scope(cx)
    }

    pub(crate) fn toggle_kubernetes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_kubernetes = !self.show_kubernetes;
        if self.show_kubernetes {
            self.focus_cluster_panel(window, cx);
        } else {
            self.focus_composer(&FocusComposer, window, cx);
        }
        cx.notify();
    }

    #[cfg(feature = "capture")]
    pub(crate) fn preview_kubernetes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let id = self.active_session().id;
        self.show_kubernetes = true;
        self.open_cluster_panel(id, window, cx);
        if let Some(panel) = self.cluster_panels.get(&id) {
            panel.update(cx, |panel, cx| panel.preview(cx));
        }
        cx.notify();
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
            kubernetes_scope: None,
            text: text.to_owned(),
            mode: crate::composer::DEFAULT_MODE,
            model: crate::fixtures::DEMO_MODELS[0].clone(),
            effort: Some("Medium".into()),
            context: vec![],
            skills: vec![],
        };
        if let Some(session) = self.store.active_mut() {
            session.submit(&prompt);
            let answer = session.sample_answer(prompt.mode);
            if let Some(turn) = session.turns.last_mut() {
                turn.state = crate::sessions::RunState::Complete;
                turn.answer = answer.map(str::to_owned);
            }
        }
        self.scroll.scroll_to_bottom();
        cx.notify();
    }

    #[cfg(feature = "capture")]
    pub(crate) fn seed_recorded_investigation(&mut self, cx: &mut Context<Self>) {
        self.seed_turn("Why is the checkout rollout stalled?", cx);
        if let Some(turn) = self
            .store
            .active_mut()
            .and_then(|session| session.turns.last_mut())
        {
            turn.answer = Some("The recorded readiness probe returned HTTP 503. Two of three replicas were ready at the time of the snapshot.".into());
            turn.reports
                .push(std::sync::Arc::new(investigation::Report::Deployment(
                    crate::fixtures::kubernetes_rollout(),
                )));
        }
        self.scroll.set_offset(point(px(0.), px(0.)));
        cx.notify();
    }

    #[cfg(feature = "capture")]
    pub(crate) fn expand_recorded_investigation(&mut self, cx: &mut Context<Self>) {
        if let Some(turn) = self.store.active_mut().and_then(|s| s.turns.last_mut()) {
            turn.expanded_report = Some(0);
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

    fn save_metadata(&self) {
        if let Some(writer) = &self.metadata {
            writer.checkpoint(&self.store);
        }
    }

    fn active_id(&self) -> Option<SessionId> {
        self.store.active_id()
    }

    /// Wires one session's composer to its selected provider. The closure
    /// resolves its session by identity, because pinning and deletion change
    /// the row order.
    fn make_composer(
        session: SessionId,
        catalog_unavailable: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<AgentComposer> {
        let provider = cx.global::<crate::providers::LaunchProvider>().0;
        let composer = cx.new(|cx| AgentComposer::new(provider, catalog_unavailable, window, cx));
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
                        let investigation = this
                            .cluster_panels
                            .get(&session)
                            .and_then(|panel| panel.read(cx).investigation(prompt));
                        let entry = this.store.get_mut(index).expect("the session exists");
                        let turn = entry.turns.len();
                        entry.submit(prompt);
                        let run_id = klyro_agent::RunId {
                            session: session.get(),
                            turn: entry.turn_count,
                        };
                        let title = entry.title.clone();
                        let named = entry.turn_count == 1 && !entry.show_opening;
                        let source = match prompt.model.provider {
                            crate::providers::Provider::Demo => entry
                                .sample_answer(prompt.mode)
                                .map(execution::Source::Fixture),
                            crate::providers::Provider::ChatGpt => {
                                crate::providers::Account::backend(cx).map(|backend| {
                                    let mut provider = backend.provider(
                                        &prompt.model.info.model,
                                        prompt.effort.as_deref(),
                                    );
                                    if let Some(reads) = investigation.as_ref() {
                                        provider = provider.with_scoped_reads(
                                            reads.specifications(),
                                            reads.count(),
                                        );
                                    }
                                    execution::Source::Subscription {
                                        provider: Box::new(provider),
                                        investigation,
                                    }
                                })
                            }
                        };
                        if !prompt.model.provider.is_demo() && source.is_none() {
                            entry.turns[turn].state = RunState::Failed;
                            entry.turns[turn].answer =
                                Some(klyro_agent::Failure::SignIn.to_string());
                        }
                        let question = if !prompt.model.provider.is_demo() {
                            execution::chat_input(&entry.turns[..turn], prompt)
                        } else {
                            prompt.text.clone()
                        };
                        this.save_metadata();
                        if named && active {
                            window.set_window_title(&format!("{title} · Klyro"));
                        }
                        if active {
                            this.scroll.scroll_to_bottom();
                        }
                        if let Some(source) = source {
                            this.start_run(session, turn, run_id, question, source, cx);
                        } else {
                            composer.update(cx, |composer, cx| {
                                composer.running = false;
                                cx.notify();
                            });
                        }
                    }
                    ComposerEvent::ProviderChanged => {}
                    ComposerEvent::Stop => {
                        this.cancel_run(session);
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

    fn select(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if !self.store.set_active(index) {
            return;
        }
        if let Some(composer) = self.composers.get(index) {
            composer.update(cx, |composer, cx| composer.close_picker(cx));
        }
        self.save_metadata();
        self.rename = None;
        window.set_window_title(&format!("{} · Klyro", self.active_session().title));
        self.events_tab = false;
        self.scroll = ScrollHandle::new();
        self.previous_scroll_max = Default::default();
        if self.show_kubernetes {
            self.focus_cluster_panel(window, cx);
        } else {
            self.focus_composer(&FocusComposer, window, cx);
        }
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
        if self.show_kubernetes {
            self.show_kubernetes = false;
            cx.notify();
        }
        if let Some(composer) = self.composers.get(self.store.active_index()) {
            composer.update(cx, |composer, cx| composer.focus(window, cx));
        }
    }
}
