//! The keyboard-first command palette. Every command it lists is also
//! reachable from a menu, a button or a shortcut; the palette is the fast
//! path, never the only path.
use super::Workspace;
use crate::actions::{
    self, FindSession, FocusComposer, NewSession, ToggleCommands, ToggleEvidence, ToggleSidebar,
};
use crate::sessions::SessionId;
use crate::ui;
use gpui_kit::assets::IconName as Glyph;
use gpui_kit::component::{
    ActiveTheme, Icon, IndexPath, Sizable, WindowExt,
    command::{Command, CommandGroup, CommandItem},
    h_flex,
    kbd::Kbd,
    label::Label,
};
use gpui_kit::{prelude::*, *};

/// What a palette row does when it is confirmed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    NewSession,
    Rename,
    TogglePin,
    Duplicate,
    Delete,
    NextSession,
    PreviousSession,
    FindSession,
    ToggleSidebar,
    ToggleEvidence,
    ToggleAppearance,
    OpenSettings,
    OpenGallery,
    Open(SessionId),
}

/// One row: its label, glyph, optional shortcut hint and what it runs.
pub struct Entry {
    pub label: String,
    pub glyph: Glyph,
    pub shortcut: Option<&'static str>,
    pub act: Act,
}

fn entry(label: &str, glyph: Glyph, shortcut: Option<&'static str>, act: Act) -> Entry {
    Entry {
        label: label.to_owned(),
        glyph,
        shortcut,
        act,
    }
}

impl Workspace {
    /// The palette's sections, in the order it shows them. Built from the same
    /// state the sidebar and menus read, so a disabled or missing session can
    /// never be offered.
    pub(crate) fn palette_entries(&self, cx: &App) -> Vec<(&'static str, Vec<Entry>)> {
        let mut sections: Vec<(&'static str, Vec<Entry>)> = Vec::new();
        let pinned = self.active_index_pinned().map(|pinned| {
            if pinned {
                "Unpin session"
            } else {
                "Pin session"
            }
        });
        let mut session = vec![entry(
            "New session",
            Glyph::SquarePen,
            Some(actions::NEW_SESSION_KEY),
            Act::NewSession,
        )];
        if !self.store.is_empty() {
            session.push(entry(
                "Rename session…",
                Glyph::PencilLine,
                Some(actions::RENAME_SESSION_KEY),
                Act::Rename,
            ));
            session.push(entry(
                pinned.unwrap_or("Pin session"),
                Glyph::Pin,
                None,
                Act::TogglePin,
            ));
            session.push(entry(
                "Duplicate session",
                Glyph::Copy,
                None,
                Act::Duplicate,
            ));
            session.push(entry("Delete session…", Glyph::Trash, None, Act::Delete));
            session.push(entry(
                "Find a session",
                Glyph::Search,
                Some(actions::FIND_SESSION_KEY),
                Act::FindSession,
            ));
            session.push(entry(
                "Next session",
                Glyph::ChevronDown,
                Some("ctrl-pagedown"),
                Act::NextSession,
            ));
            session.push(entry(
                "Previous session",
                Glyph::ChevronUp,
                Some("ctrl-pageup"),
                Act::PreviousSession,
            ));
        }
        sections.push(("Session", session));
        sections.push((
            "Workspace",
            vec![
                entry(
                    "Toggle session sidebar",
                    Glyph::PanelLeft,
                    Some(actions::SIDEBAR_KEY),
                    Act::ToggleSidebar,
                ),
                entry(
                    "Toggle evidence inspector",
                    Glyph::PanelRight,
                    Some(actions::EVIDENCE_KEY),
                    Act::ToggleEvidence,
                ),
                entry(
                    if cx.theme().is_dark() {
                        "Switch to light appearance"
                    } else {
                        "Switch to dark appearance"
                    },
                    if cx.theme().is_dark() {
                        Glyph::Sun
                    } else {
                        Glyph::Moon
                    },
                    None,
                    Act::ToggleAppearance,
                ),
                entry(
                    "Settings…",
                    Glyph::Settings,
                    Some(actions::SETTINGS_KEY),
                    Act::OpenSettings,
                ),
            ],
        ));
        if crate::gallery::available() {
            sections
                .last_mut()
                .expect("workspace section")
                .1
                .push(entry(
                    "Component gallery…",
                    Glyph::LayoutGrid,
                    None,
                    Act::OpenGallery,
                ));
        }
        let open: Vec<Entry> = self
            .visible_order(cx)
            .into_iter()
            .filter_map(|id| {
                let session = self.store.by_id(id)?;
                Some(Entry {
                    label: session.title.clone(),
                    glyph: if session.pinned {
                        Glyph::Pin
                    } else {
                        Glyph::MessageSquare
                    },
                    shortcut: None,
                    act: Act::Open(id),
                })
            })
            .collect();
        if !open.is_empty() {
            sections.push(("Go to session", open));
        }
        sections
    }

    fn active_index_pinned(&self) -> Option<bool> {
        Some(self.store.active()?.pinned)
    }

    /// Opens the palette, or closes it when it is already the active dialog.
    pub(crate) fn toggle_palette(
        &mut self,
        _: &ToggleCommands,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.palette_open {
            self.palette_open = false;
            window.close_dialog(cx);
            self.focus_composer(&FocusComposer, window, cx);
            return;
        }
        let state = self.palette.clone();
        state.update(cx, |state, cx| {
            state.set_query("", window, cx);
            state.focus(window, cx);
        });
        let workspace = cx.entity().downgrade();
        self.palette_open = true;
        window.open_dialog(cx, move |dialog, window, cx| {
            let state = state.clone();
            state.update(cx, |state, cx| state.focus(window, cx));
            let sections = workspace
                .read_with(cx, |this, cx| this.palette_entries(cx))
                .unwrap_or_default();
            let confirm = workspace.clone();
            let cancel = workspace.clone();
            let mut command = Command::new(&state)
                .placeholder("Search commands and sessions…")
                .bordered(false)
                .empty(|_, _, cx| ui::caption("No command matches", cx))
                .on_confirm(move |path: IndexPath, window, cx| {
                    window.close_dialog(cx);
                    let _ = confirm.update(cx, |this, cx| {
                        this.palette_open = false;
                        this.run_palette(path, window, cx);
                    });
                })
                .on_cancel(move |_, cx| {
                    let _ = cancel.update(cx, |this, _| this.palette_open = false);
                });
            for (title, entries) in &sections {
                let mut group = CommandGroup::new().label(*title);
                for item in entries {
                    let label = item.label.clone();
                    let shortcut = item.shortcut;
                    let glyph = item.glyph;
                    group = group.item(CommandItem::new().label(item.label.clone()).child(
                        move |_, cx| {
                            h_flex()
                                .w_full()
                                .gap_2()
                                .items_center()
                                .child(
                                    Icon::new(glyph)
                                        .small()
                                        .text_color(cx.theme().muted_foreground),
                                )
                                .child(Label::new(label.clone()).flex_1().min_w_0().truncate())
                                .when_some(shortcut, |row, shortcut| {
                                    row.child(shortcut_tag(shortcut))
                                })
                        },
                    ));
                }
                command = command.group(group);
            }
            dialog.w(px(540.)).close_button(false).child(
                div()
                    .debug_selector(|| "command-palette".into())
                    .child(command),
            )
        });
        cx.notify();
    }

    fn run_palette(&mut self, path: IndexPath, window: &mut Window, cx: &mut Context<Self>) {
        let sections = self.palette_entries(cx);
        let Some(act) = sections
            .get(path.section)
            .and_then(|(_, entries)| entries.get(path.row))
            .map(|entry| entry.act)
        else {
            return;
        };
        let active = self.active_id();
        match act {
            Act::NewSession => self.new_session(&NewSession, window, cx),
            Act::Rename => {
                if let Some(id) = active {
                    self.start_rename(id, window, cx)
                }
            }
            Act::TogglePin => {
                if let Some(id) = active {
                    self.toggle_pin(id, cx)
                }
            }
            Act::Duplicate => {
                if let Some(id) = active {
                    self.duplicate_session(id, window, cx)
                }
            }
            Act::Delete => {
                if let Some(id) = active {
                    self.confirm_delete(id, window, cx)
                }
            }
            Act::FindSession => self.find_session(&FindSession, window, cx),
            Act::NextSession => self.step_session(true, window, cx),
            Act::PreviousSession => self.step_session(false, window, cx),
            Act::ToggleSidebar => self.toggle_sidebar(&ToggleSidebar, window, cx),
            Act::ToggleEvidence => self.toggle_evidence(&ToggleEvidence, window, cx),
            Act::ToggleAppearance => self.toggle_appearance(cx),
            Act::OpenSettings => self.open_settings(&actions::OpenSettings, window, cx),
            Act::OpenGallery => crate::gallery::open(cx),
            Act::Open(id) => self.select_session(id, window, cx),
        }
    }
}

/// A shortcut hint, formatted for this platform where GPUI can parse it.
fn shortcut_tag(shortcut: &'static str) -> Kbd {
    match Keystroke::parse(shortcut) {
        Ok(stroke) => Kbd::new(stroke),
        Err(_) => Kbd::label(shortcut),
    }
}
