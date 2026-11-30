//! The window's layout: the empty workspace, the header and the split between
//! the conversation and the evidence inspector.
use super::Workspace;
use crate::actions::{
    DeleteSession, DuplicateSession, NewSession, NextSession, PreviousSession, RenameSession,
    ToggleAppearance, ToggleCommands, ToggleEvidence, TogglePin, ToggleSidebar,
};
use crate::sessions::State;
use crate::ui::{self, caption};
use gpui_kit::assets::IconName as Glyph;
use gpui_kit::component::{
    ActiveTheme, Disableable, Selectable, Sizable,
    button::{Button, ButtonVariants},
    h_flex,
    label::Label,
    resizable::{h_resizable, resizable_panel},
    v_flex,
};
use gpui_kit::{prelude::*, *};

impl Workspace {
    fn has_snapshot(&self) -> bool {
        self.store
            .active()
            .is_some_and(|session| session.state == State::Ready && session.snapshot.is_some())
    }

    fn empty_workspace(&self, cx: &mut Context<Self>) -> AnyElement {
        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .font_family(cx.theme().font_family.clone())
            .key_context("Klyro")
            .on_action(cx.listener(Self::new_session))
            .on_action(cx.listener(Self::toggle_palette))
            .child(
                gpui_kit::component::empty::Empty::new()
                    .child(img(self.brand.wordmark(cx)).w(px(104.)).h(px(36.)))
                    .child(Label::new("No sessions yet").text_size(px(ui::QUESTION_SIZE)))
                    .child(caption(
                        "Start an investigation in this local workspace.",
                        cx,
                    ))
                    .child(
                        Button::new("start-session")
                            .primary()
                            .icon(Glyph::SquarePen)
                            .label("New session")
                            .track_focus(&self.start_focus)
                            .on_click(
                                cx.listener(|this, _, w, cx| this.new_session(&NewSession, w, cx)),
                            ),
                    ),
            )
            .into_any_element()
    }

    /// The window header: the sidebar toggle, the session's name and the two
    /// view switches.
    /// `wide` is true while the window is large enough to keep both the
    /// sidebar and the inspector, which is also when the sidebar can be
    /// collapsed by hand.
    fn header(&self, wide: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let has_snapshot = self.has_snapshot();
        let scope = self
            .cluster_panels
            .get(&self.active_session().id)
            .and_then(|panel| panel.read(cx).scope())
            .map(|scope| format!("{} / {}", scope.context, scope.namespace));
        let cluster_status = self
            .cluster_panels
            .get(&self.active_session().id)
            .and_then(|panel| panel.read(cx).connection_status())
            .map(str::to_owned);
        h_flex()
            .px_4()
            .h(px(ui::HEADER_HEIGHT))
            .flex_shrink_0()
            .justify_between()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(
                h_flex()
                    .gap_2()
                    .when(wide, |row| {
                        row.child(
                            Button::new("toggle-sidebar")
                                .small()
                                .ghost()
                                .icon(Glyph::PanelLeft)
                                .selected(self.rail)
                                .accessibility_label("Toggle session sidebar")
                                .tooltip("Toggle session sidebar · ⌘/Ctrl B")
                                .on_click(cx.listener(|this, _, w, cx| {
                                    this.toggle_sidebar(&ToggleSidebar, w, cx)
                                })),
                        )
                    })
                    .child(
                        Label::new(self.active_session().title.clone())
                            .min_w_0()
                            .truncate(),
                    ),
            )
            .child(
                h_flex()
                    .gap_1()
                    .child(
                        Button::new("commands")
                            .ghost()
                            .small()
                            .icon(Glyph::Command)
                            .selected(self.palette_open)
                            .accessibility_label("Open the command palette")
                            .tooltip("Commands · ⌘/Ctrl K")
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.toggle_palette(&ToggleCommands, w, cx)
                            })),
                    )
                    .child(
                        Button::new("show-kubernetes")
                            .debug_selector(|| "show-kubernetes".into())
                            .small()
                            .ghost()
                            .selected(self.show_kubernetes)
                            .icon(Glyph::Network)
                            .accessibility_label("Kubernetes evidence")
                            .tooltip(
                                scope
                                    .clone()
                                    .or(cluster_status)
                                    .unwrap_or_else(|| "Kubernetes evidence".into()),
                            )
                            .when(scope.is_some(), |button| {
                                button
                                    .max_w(px(if wide { 220. } else { 132. }))
                                    .child(div().truncate().child(scope.unwrap_or_default()))
                            })
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.toggle_kubernetes(window, cx);
                            })),
                    )
                    .child(
                        Button::new("theme")
                            .ghost()
                            .small()
                            .icon(if cx.theme().is_dark() {
                                Glyph::Sun
                            } else {
                                Glyph::Moon
                            })
                            .tooltip("Switch appearance")
                            .accessibility_label("Switch appearance")
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_appearance(cx))),
                    )
                    .child(
                        Button::new("toggle-evidence")
                            .ghost()
                            .small()
                            .icon(Glyph::PanelRight)
                            .selected(self.show_evidence && has_snapshot)
                            .disabled(!has_snapshot)
                            .tooltip("Toggle inspector · ⌘/Ctrl Shift E")
                            .accessibility_label("Toggle evidence inspector")
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.toggle_evidence(&ToggleEvidence, w, cx)
                            })),
                    ),
            )
    }
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.store.is_empty() {
            return self.empty_workspace(cx);
        }
        let wide = window.viewport_size().width >= px(ui::COMPACT_BREAKPOINT);
        let compact = self.rail || !wide;
        let body = if self.show_kubernetes {
            div()
                .size_full()
                .children(self.cluster_panels.get(&self.active_session().id).cloned())
                .into_any_element()
        } else if self.show_evidence && self.has_snapshot() {
            h_resizable("investigation-split")
                .child(
                    resizable_panel()
                        .size_range(px(340.)..px(4000.))
                        .child(self.conversation(cx)),
                )
                .child(
                    resizable_panel()
                        .size(px(ui::INSPECTOR_WIDTH))
                        .size_range(px(210.)..px(420.))
                        .child(self.evidence(cx)),
                )
                .into_any_element()
        } else {
            self.conversation(cx).into_any_element()
        };
        h_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .font_family(cx.theme().font_family.clone())
            .key_context("Klyro")
            .on_action(cx.listener(Self::focus_composer))
            .on_action(cx.listener(Self::toggle_evidence))
            .on_action(cx.listener(Self::toggle_sidebar))
            .on_action(cx.listener(Self::new_session))
            .on_action(cx.listener(Self::find_session))
            .on_action(cx.listener(Self::toggle_palette))
            .on_action(cx.listener(Self::open_settings))
            .on_action(cx.listener(|this, _: &ToggleAppearance, _, cx| this.toggle_appearance(cx)))
            .on_action(
                cx.listener(|this, _: &PreviousSession, w, cx| this.step_session(false, w, cx)),
            )
            .on_action(cx.listener(|this, _: &NextSession, w, cx| this.step_session(true, w, cx)))
            .on_action(cx.listener(|this, _: &RenameSession, w, cx| {
                if let Some(id) = this.active_id() {
                    this.start_rename(id, w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &TogglePin, _, cx| {
                if let Some(id) = this.active_id() {
                    this.toggle_pin(id, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &DuplicateSession, w, cx| {
                if let Some(id) = this.active_id() {
                    this.duplicate_session(id, w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &DeleteSession, w, cx| {
                if let Some(id) = this.active_id() {
                    this.confirm_delete(id, w, cx)
                }
            }))
            .child(self.sidebar(compact, cx))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(self.header(wide, cx))
                    .child(div().flex_1().min_h_0().child(body)),
            )
            .into_any_element()
    }
}
