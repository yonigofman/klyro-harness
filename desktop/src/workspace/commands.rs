//! The commands that act on the active session or on the window itself.
//!
//! Each one is reachable three ways — a row menu, the command palette and a
//! key binding — so they live together here rather than beside one surface.
use super::{Rename, Workspace};
use crate::actions::{FocusComposer, NewSession, ToggleSidebar};
use crate::prefs;
#[cfg(test)]
use crate::sessions::SessionRecord;
use crate::sessions::{SessionId, State};
use crate::ui;
use gpui_kit::component::{
    ActiveTheme, ThemeMode, WindowExt,
    input::{InputEvent as FieldEvent, InputState},
    label::Label,
};
use gpui_kit::{prelude::*, *};
use std::time::SystemTime;

impl Workspace {
    pub(crate) fn new_session(
        &mut self,
        _: &NewSession,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let number = self.store.untitled_count() + 1;
        let (id, index) = self.store.create(format!("Untitled session {number}"));
        self.composers
            .push(Self::make_composer(id, false, window, cx));
        self.clear_filter(window, cx);
        self.select(index, window, cx);
        self.connect_new_session(id, window, cx);
    }

    /// Pins or unpins a session. Pinning is reversible, so it commits at once.
    pub(crate) fn toggle_pin(&mut self, session: SessionId, cx: &mut Context<Self>) {
        if self.store.toggle_pin(session).is_some() {
            self.save_metadata();
            cx.notify();
        }
    }

    /// Copies a session, its conversation, evidence and unsent draft into a
    /// new session, then opens the copy.
    pub(crate) fn duplicate_session(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(source) = self.store.index_of(session) else {
            return;
        };
        let draft = self.composers[source].read(cx).draft(cx);
        let failed = self.store.all()[source].state == State::Failed;
        let Some((id, index)) = self.store.duplicate(session) else {
            return;
        };
        let composer = Self::make_composer(id, failed, window, cx);
        composer.update(cx, |composer, cx| composer.restore(&draft, window, cx));
        self.composers.push(composer);
        self.clear_filter(window, cx);
        self.select(index, window, cx);
    }

    /// Starts an in-place rename. A title is edited in the expanded sidebar,
    /// so the rail opens first.
    pub(crate) fn start_rename(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(title) = self
            .store
            .by_id(session)
            .map(|session| session.title.clone())
        else {
            return;
        };
        self.set_rail(false, cx);
        let input = cx.new(|cx| InputState::new(window, cx).default_value(title));
        input.update(cx, |state, cx| {
            state.focus(window, cx);
            state.select_all(window, cx);
        });
        cx.subscribe_in(&input, window, move |this, input, event, window, cx| {
            match event {
                FieldEvent::PressEnter { .. } => {
                    let title = input.read(cx).value().to_string();
                    this.commit_rename(session, &title, window, cx);
                }
                // Leaving the field keeps what was typed; Escape discards it
                // by clearing the pending rename before the blur arrives.
                FieldEvent::Blur => {
                    let title = input.read(cx).value().to_string();
                    this.commit_rename(session, &title, window, cx);
                }
                _ => {}
            }
        })
        .detach();
        self.rename = Some(Rename { session, input });
        cx.notify();
    }

    fn commit_rename(
        &mut self,
        session: SessionId,
        title: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self
            .rename
            .as_ref()
            .is_some_and(|rename| rename.session == session)
        {
            return;
        }
        self.rename = None;
        if self.store.rename(session, title) && self.active_id() == Some(session) {
            window.set_window_title(&format!("{} · Klyro", self.active_session().title));
        }
        self.focus_composer(&FocusComposer, window, cx);
        cx.notify();
    }

    pub(crate) fn cancel_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.rename.take().is_some() {
            self.focus_composer(&FocusComposer, window, cx);
            cx.notify();
        }
    }

    /// Asks before deleting: the conversation and its draft are only in
    /// memory, so the removal cannot be undone.
    pub(crate) fn confirm_delete(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(title) = self
            .store
            .by_id(session)
            .map(|session| session.title.clone())
        else {
            return;
        };
        let workspace = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |alert, _, _| {
            let workspace = workspace.clone();
            alert
                .confirm()
                .title(Label::new(format!("Delete “{title}”?")))
                .description(Label::new(
                    "Its conversation, evidence and unsent draft are removed. This cannot be undone.",
                ))
                .ok_text("Delete")
                .ok_variant(gpui_kit::component::button::ButtonVariant::Danger)
                .cancel_text("Cancel")
                .on_ok(move |_, window, cx| {
                    let _ =
                        workspace.update(cx, |this, cx| this.delete_session(session, window, cx));
                    true
                })
        });
    }

    pub(crate) fn delete_session(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(index) = self.store.index_of(session) else {
            return;
        };
        let was_active = self.active_id() == Some(session);
        // Hand over to the neighbour the person can see, not the neighbour in
        // storage order.
        let successor = was_active
            .then(|| {
                self.store
                    .successor(session, &self.filter_query(cx), SystemTime::now())
            })
            .flatten();
        self.cancel_run(session);
        self.cluster_panels.remove(&session);
        self.store.remove(session);
        self.composers.remove(index);
        if self.rename.as_ref().is_some_and(|r| r.session == session) {
            self.rename = None;
        }
        if self.store.is_empty() {
            self.save_metadata();
            self.start_focus.focus(window, cx);
            window.set_window_title("Klyro");
            cx.notify();
            return;
        }
        let next = successor
            .and_then(|id| self.store.index_of(id))
            .unwrap_or(self.store.active_index());
        self.select(next, window, cx);
    }

    /// Full in-memory snapshots used to verify duplication, including unsent drafts.
    #[cfg(test)]
    pub fn records(&self, cx: &App) -> Vec<SessionRecord> {
        self.store
            .all()
            .iter()
            .zip(&self.composers)
            .map(|(session, composer)| session.record(composer.read(cx).draft(cx)))
            .collect()
    }

    fn set_rail(&mut self, collapsed: bool, cx: &mut Context<Self>) {
        if self.rail != collapsed {
            self.rail = collapsed;
            prefs::update(cx, |prefs| prefs.set_sidebar_collapsed(collapsed));
            cx.notify();
        }
    }

    pub(crate) fn toggle_sidebar(
        &mut self,
        _: &ToggleSidebar,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.set_rail(!self.rail, cx);
    }

    pub(crate) fn toggle_appearance(&mut self, cx: &mut Context<Self>) {
        let dark = !cx.theme().is_dark();
        prefs::update(cx, |prefs| prefs.set_appearance(dark));
        ui::apply_mode(
            if dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            cx,
        );
        cx.notify();
    }

    pub(crate) fn open_settings(
        &mut self,
        _: &crate::actions::OpenSettings,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        crate::settings::open(cx);
    }
}
