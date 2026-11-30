//! Session navigation: recency grouping, pinning, and the per-session
//! commands behind the row's `⋯` menu and its context menu.
//!
//! Rows stay Kit buttons rather than `SidebarMenuItem` because a row must be a
//! tab stop: the pinned revision renders that item as a plain `div`, so Tab
//! would skip every session and the keyboard context menu would have nothing
//! to open from.
use super::Workspace;
use crate::actions::{FindSession, NewSession};
use crate::sessions::SessionId;
use crate::ui;
use gpui_kit::assets::IconName as Glyph;
use gpui_kit::component::{
    ActiveTheme, Icon, Selectable, Sizable,
    button::{Button, ButtonVariants},
    h_flex,
    input::Input,
    label::Label,
    menu::{ContextMenuExt, DropdownMenu, PopupMenu, PopupMenuItem},
    scroll::ScrollableElement,
    separator::Separator,
    v_flex,
};
use gpui_kit::{prelude::*, *};

/// Styling group for one row, so its quiet trailing action can appear while
/// the pointer is anywhere on the row.
const ROW_GROUP: &str = "klyro-session-row";
/// Width of the row's trailing action lane. Reserved on every row so a title
/// never shifts when the `⋯` button appears.
const ACTION_LANE: f32 = 24.;

impl Workspace {
    /// The sidebar's title filter, normalized for comparison.
    pub(crate) fn filter_query(&self, cx: &App) -> String {
        self.filter.read(cx).value().trim().to_lowercase()
    }

    pub(crate) fn clear_filter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.filter.read(cx).value().is_empty() {
            self.filter
                .update(cx, |state, cx| state.set_value("", window, cx));
            cx.notify();
        }
    }

    pub(crate) fn find_session(
        &mut self,
        _: &FindSession,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.rail = false;
        self.filter.update(cx, |state, cx| {
            state.focus(window, cx);
            state.select_all(window, cx);
        });
        cx.notify();
    }

    /// Sessions as the sidebar shows them, for the current filter.
    pub(crate) fn session_groups(&self, cx: &App) -> Vec<crate::sessions::SessionGroup> {
        self.store
            .groups(&self.filter_query(cx), std::time::SystemTime::now())
    }

    /// The sessions the sidebar currently lists, in the order it lists them.
    pub(crate) fn visible_order(&self, cx: &App) -> Vec<SessionId> {
        self.store
            .order(&self.filter_query(cx), std::time::SystemTime::now())
    }

    /// Moves to the next or previous session in sidebar order.
    pub(crate) fn step_session(
        &mut self,
        forward: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let order = self.visible_order(cx);
        if order.is_empty() {
            return;
        }
        let at = self
            .active_id()
            .and_then(|id| order.iter().position(|item| *item == id))
            .unwrap_or(0);
        let next = if forward {
            (at + 1) % order.len()
        } else {
            (at + order.len() - 1) % order.len()
        };
        self.select_session(order[next], window, cx);
    }

    /// The commands that act on one session. The same builder serves the row's
    /// `⋯` button and its context menu, so both carry the same verbs, icons
    /// and order.
    fn session_menu(
        &self,
        session: SessionId,
        cx: &Context<Self>,
    ) -> impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + use<> {
        let workspace = cx.entity().downgrade();
        let pinned = self
            .store
            .by_id(session)
            .is_some_and(|session| session.pinned);
        move |menu, _, _| {
            let (rename, pin, duplicate, delete) = (
                workspace.clone(),
                workspace.clone(),
                workspace.clone(),
                workspace.clone(),
            );
            menu.item(
                PopupMenuItem::new("Rename…")
                    .icon(Glyph::PencilLine)
                    .on_click(move |_, window, cx| {
                        let _ =
                            rename.update(cx, |this, cx| this.start_rename(session, window, cx));
                    }),
            )
            .item(
                PopupMenuItem::new(if pinned { "Unpin" } else { "Pin" })
                    .icon(if pinned { Glyph::PinOff } else { Glyph::Pin })
                    .on_click(move |_, _, cx| {
                        let _ = pin.update(cx, |this, cx| this.toggle_pin(session, cx));
                    }),
            )
            .item(PopupMenuItem::new("Duplicate").icon(Glyph::Copy).on_click(
                move |_, window, cx| {
                    let _ = duplicate
                        .update(cx, |this, cx| this.duplicate_session(session, window, cx));
                },
            ))
            .separator()
            .item(
                PopupMenuItem::new("Delete…")
                    .icon(Glyph::Trash)
                    .danger()
                    .on_click(move |_, window, cx| {
                        let _ =
                            delete.update(cx, |this, cx| this.confirm_delete(session, window, cx));
                    }),
            )
        }
    }

    fn session_row(&self, index: usize, compact: bool, cx: &Context<Self>) -> AnyElement {
        let Some(session) = self.store.get(index) else {
            return div().into_any_element();
        };
        let id = session.id;
        let active = index == self.store.active_index();
        let title = session.title.clone();
        if let Some(rename) = self.rename.as_ref().filter(|r| r.session == id && !compact) {
            return div()
                .debug_selector(|| "rename-session".into())
                .px(px(1.))
                // Escape must reach the row before the editor consumes it.
                .capture_action(cx.listener(
                    |this, _: &gpui_kit::component::input::Escape, window, cx| {
                        this.cancel_rename(window, cx);
                        cx.stop_propagation();
                    },
                ))
                .child(
                    Input::new(&rename.input)
                        .small()
                        .aria_label("Session title")
                        .accessibility_id("session-title"),
                )
                .into_any_element();
        }
        let row = Button::new(("session", id.get()))
            .ghost()
            .small()
            .h(px(32.))
            .w_full()
            .min_w_0()
            .icon(if session.pinned {
                Glyph::Pin
            } else {
                Glyph::MessageSquare
            })
            .selected(active)
            .accessibility_label(if active {
                format!("{title}, current session")
            } else {
                title.clone()
            })
            .tooltip(if compact {
                title.clone()
            } else {
                format!(
                    "Started {} · Last active {}",
                    crate::sessions::stamp(session.created_at),
                    crate::sessions::stamp(session.last_activity)
                )
            })
            .when(!compact, |row| {
                // The trailing lane sits over the row, so the title reserves
                // its width instead of running underneath it.
                row.pr(px(ACTION_LANE))
                    .child(Label::new(title).w_full().min_w_0().truncate())
            })
            .on_click(cx.listener(move |this, _, window, cx| this.select_session(id, window, cx)));
        let mut line = div().relative().w_full().child(row);
        if !compact {
            line = line.child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right(px(2.))
                    .w(px(ACTION_LANE - 2.))
                    .flex()
                    .items_center()
                    .justify_center()
                    // Quiet at rest: the same commands stay on the row's
                    // context menu and on the session shortcuts.
                    .when(!active, |lane| {
                        lane.opacity(0.)
                            .group_hover(ROW_GROUP, |lane| lane.opacity(1.))
                    })
                    .child(
                        Button::new(("session-menu", id.get()))
                            .ghost()
                            .xsmall()
                            .icon(Glyph::Ellipsis)
                            .tab_stop(false)
                            .accessibility_label("Session actions")
                            .tooltip("Session actions")
                            .dropdown_menu(self.session_menu(id, cx)),
                    ),
            );
        }
        div()
            .id(("session-row", id.get()))
            .debug_selector(move || format!("session-{index}"))
            .group(ROW_GROUP)
            .child(line)
            .context_menu(self.session_menu(id, cx))
            .into_any_element()
    }

    pub(crate) fn sidebar(&self, compact: bool, cx: &Context<Self>) -> Div {
        let theme = cx.theme();
        let mut nav = v_flex()
            .h_full()
            .w(px(if compact {
                ui::SIDEBAR_RAIL
            } else {
                ui::SIDEBAR_WIDTH
            }))
            .flex_shrink_0()
            .bg(theme.sidebar)
            .border_r_1()
            .border_color(theme.border)
            .child(
                h_flex()
                    .when(compact, |row| row.justify_center())
                    .when(!compact, |row| row.px_4())
                    .h(px(ui::HEADER_HEIGHT))
                    .border_b_1()
                    .border_color(theme.border)
                    .child(if compact {
                        img(self.brand.mark(cx)).w(px(24.)).h(px(26.))
                    } else {
                        img(self.brand.wordmark(cx)).w(px(88.)).h(px(32.))
                    }),
            );
        let new = ui::navigation_button("new-session", Glyph::SquarePen, "New session", compact)
            .debug_selector(|| "new-session".into())
            .tooltip("New session · ⌘/Ctrl N")
            .on_click(cx.listener(|this, _, w, cx| this.new_session(&NewSession, w, cx)));
        let mut actions = v_flex().px_2().py_2().gap_1().child(new);
        if !self.store.is_empty() {
            actions = actions.child(if compact {
                ui::navigation_button("find-session", Glyph::Search, "Find a session", true)
                    .tooltip("Find a session · ⌘/Ctrl F")
                    .on_click(cx.listener(|this, _, w, cx| this.find_session(&FindSession, w, cx)))
                    .into_any_element()
            } else {
                div()
                    .debug_selector(|| "session-filter".into())
                    .child(
                        Input::new(&self.filter)
                            .small()
                            .prefix(Icon::new(Glyph::Search).xsmall())
                            .cleanable(true)
                            .aria_label("Find a session")
                            .accessibility_id("session-filter"),
                    )
                    .into_any_element()
            });
        }
        nav = nav.child(actions);
        let groups = self.session_groups(cx);
        let mut rows = v_flex().min_h_0().flex_1().px_2().gap_1().pb_2();
        if groups.is_empty() && !self.store.is_empty() {
            rows = rows.child(
                v_flex()
                    .debug_selector(|| "no-session-matches".into())
                    .px_2()
                    .pt_3()
                    .gap_2()
                    .when(!compact, |empty| {
                        empty.child(ui::caption("No sessions match", cx)).child(
                            Button::new("clear-session-filter")
                                .debug_selector(|| "clear-session-filter".into())
                                .small()
                                .ghost()
                                .label("Clear filter")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.clear_filter(window, cx);
                                })),
                        )
                    }),
            );
        }
        for (position, group) in groups.iter().enumerate() {
            if compact {
                if position > 0 {
                    rows = rows.child(div().py_1().child(Separator::horizontal()));
                }
            } else {
                rows = rows.child(
                    div()
                        .px_2()
                        .pt(px(if position == 0 { 8. } else { 12. }))
                        .pb_1()
                        .child(ui::caption(group.title, cx)),
                );
            }
            for id in &group.rows {
                if let Some(index) = self.store.index_of(*id) {
                    rows = rows.child(self.session_row(index, compact, cx));
                }
            }
        }
        nav.child(
            div()
                .relative()
                .min_h_0()
                .flex_1()
                .child(
                    rows.id("sessions")
                        .track_scroll(&self.sidebar_scroll)
                        .overflow_y_scroll(),
                )
                .vertical_scrollbar(&self.sidebar_scroll),
        )
        .child(
            h_flex()
                .gap_2()
                .py_4()
                .when(compact, |row| row.justify_center())
                .when(!compact, |row| row.px_4())
                .child(
                    Icon::new(Glyph::HardDrive)
                        .small()
                        .text_color(theme.muted_foreground),
                )
                .when(!compact, |r| {
                    r.child(
                        v_flex()
                            .child(div().text_size(px(ui::CODE_SIZE)).child("Local workspace"))
                            .child(ui::caption(
                                if self
                                    .store
                                    .active_id()
                                    .and_then(|id| self.cluster_panels.get(&id))
                                    .is_some_and(|panel| panel.read(cx).scope().is_some())
                                {
                                    "Live Kubernetes catalog"
                                } else if self.store.active().is_some()
                                    && !self.active_composer().read(cx).provider.is_demo()
                                {
                                    "Sample context catalog"
                                } else {
                                    "Synthetic data"
                                },
                                cx,
                            )),
                    )
                }),
        )
    }
}
