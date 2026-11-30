//! How the composer draws itself: the editor, its attachments and the two rows
//! of local settings and actions.
use super::{AgentComposer, ComposerEvent};
use crate::providers::ConnectionState as State;
use gpui_kit::assets::IconName as Glyph;
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, Selectable, Sizable,
    button::{Button, ButtonVariants},
    h_flex,
    input::{InputToken, Textarea},
    select::Select,
    v_flex,
};
use gpui_kit::{prelude::*, *};

impl Render for AgentComposer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.editor.focus_handle(cx).is_focused(window);
        let live = !self.provider.is_demo();
        let used = self.history_units
            + self.editor.read(cx).value().len().div_ceil(4)
            + self.context.read(cx).selected().len() * 128;
        let percent = (100 * used)
            .div_ceil(
                self.model
                    .as_ref()
                    .and_then(|m| m.info.context_window)
                    .unwrap_or(1),
            )
            .min(100);
        let can_send = self.can_send(cx) && !self.editor.read(cx).value().trim().is_empty();
        let mut box_view = v_flex()
            .id("agent-composer")
            .gap_1()
            .p_3()
            .rounded(px(crate::ui::COMPOSER_RADIUS))
            .border_1()
            .bg(cx.theme().secondary)
            .border_color(if focused {
                cx.theme().ring.opacity(0.65)
            } else {
                cx.theme().border
            })
            .capture_action(cx.listener(
                |this, action: &gpui_kit::component::input::Enter, w, cx| {
                    if action.shift || !this.editor.focus_handle(cx).is_focused(w) {
                        return;
                    }
                    if this.skill_menu {
                        this.accept_highlight(w, cx)
                    } else {
                        this.send(w, cx)
                    }
                    cx.stop_propagation();
                },
            ))
            .capture_action(
                cx.listener(|this, _: &gpui_kit::component::input::MoveDown, _, cx| {
                    this.move_highlight(true, cx)
                }),
            )
            .capture_action(
                cx.listener(|this, _: &gpui_kit::component::input::MoveUp, _, cx| {
                    this.move_highlight(false, cx)
                }),
            )
            .capture_action(
                cx.listener(|this, _: &gpui_kit::component::input::Escape, w, cx| {
                    if this.skill_menu {
                        this.skill_menu = false;
                        cx.notify();
                        cx.stop_propagation();
                    } else if this.running && this.editor.focus_handle(cx).is_focused(w) {
                        cx.emit(ComposerEvent::Stop);
                        cx.stop_propagation();
                    }
                }),
            );
        if self.skill_menu {
            let options = self.options(cx);
            let mut list = v_flex()
                .gap_1()
                .pb_1()
                .child(crate::ui::caption("Skills & commands", cx));
            if options.is_empty() {
                list = list.child(crate::ui::caption("No matching samples", cx));
            }
            for (i, value) in options.into_iter().enumerate() {
                list = list.child(
                    Button::new(("suggest", i))
                        .small()
                        .ghost()
                        .selected(i == self.highlighted)
                        .icon(Glyph::Command)
                        .child(div().w_full().child(value))
                        .on_click(cx.listener(move |this, _, w, cx| this.attach(value, w, cx))),
                );
            }
            box_view = box_view.child(list);
        }
        let mut attachments = h_flex().gap_1().flex_wrap().child(
            div()
                .debug_selector(|| "context-trigger".into())
                .child(self.context.clone()),
        );
        // References are written into the prompt as atomic `@name` tokens, so
        // there is no second place to keep them.
        for &name in self.skills.iter().filter(|_| !live) {
            attachments = attachments.child(
                Button::new(name)
                    .xsmall()
                    .icon(Glyph::Command)
                    .label(format!("{name}  ×"))
                    .tooltip(format!("Remove {name}"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.skills.retain(|s| *s != name);
                        cx.notify();
                    })),
            );
        }
        if live {
            let state = self.account.read(cx).state;
            let (action, detail) = match state {
                State::Unknown | State::Checking => ("Checking account…", ""),
                State::SignedOut => ("Sign in with ChatGPT", "Use your Codex allowance"),
                State::Connecting => ("Cancel sign-in", "Continue in your browser"),
                State::Connected => ("Sign out", "Sends chat and approved tool results to OpenAI"),
                State::Error(reason) => ("Retry sign-in", reason),
            };
            box_view = box_view.child(
                h_flex()
                    .debug_selector(move || {
                        match state {
                            State::Connected => "chatgpt-connected",
                            State::SignedOut => "chatgpt-signed-out",
                            _ => "chatgpt-connecting",
                        }
                        .into()
                    })
                    .gap_2()
                    .items_center()
                    .flex_wrap()
                    .child(attachments)
                    .child(
                        Button::new("chatgpt-account")
                            .small()
                            .ghost()
                            .label(action)
                            .debug_selector(|| "chatgpt-account".into())
                            .disabled(
                                self.running || self.account.read(cx).state == State::Checking,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.account.update(cx, |account, cx| account.activate(cx))
                            })),
                    )
                    .child(crate::ui::caption(detail, cx)),
            );
        } else {
            box_view = box_view.child(attachments);
        }
        if let Some(message) = self.live_context_blocker(cx) {
            box_view = box_view.child(crate::ui::caption(message, cx));
        }
        let submit = Button::new("send-stop")
            .small()
            .primary()
            .icon(if self.running {
                Glyph::Square
            } else {
                Glyph::ArrowUp
            })
            .accessibility_label(if self.running {
                "Stop response"
            } else {
                "Send prompt"
            })
            .tooltip(if self.running {
                "Stop response"
            } else {
                "Send · Enter  /  New line · Shift Enter"
            })
            .disabled(!self.running && !can_send)
            .on_click(cx.listener(|this, _, w, cx| {
                if this.running {
                    cx.emit(ComposerEvent::Stop)
                } else {
                    this.send(w, cx)
                }
            }));
        box_view = box_view
            .child(
                Textarea::new(&self.editor)
                    .token({
                        let composer = cx.weak_entity();
                        move |span, _, cx| {
                            let chip = InputToken::new(span);
                            let id = span.token().id().as_ref();
                            let kind = composer
                                .upgrade()
                                .and_then(|composer| {
                                    composer
                                        .read(cx)
                                        .known_references
                                        .get(id)
                                        .map(|item| item.kind)
                                })
                                .or_else(|| {
                                    crate::fixtures::FIXTURES
                                        .iter()
                                        .find(|item| item.id == id)
                                        .map(|item| item.kind)
                                });
                            chip.when_some(kind, |chip, kind| {
                                chip.icon(crate::context_picker::glyph(kind))
                            })
                        }
                    })
                    .appearance(false)
                    .aria_label("Agent prompt")
                    .accessibility_id("agent-prompt"),
            )
            .child(
                h_flex()
                    .justify_between()
                    .gap_1()
                    .child(h_flex().flex_1().min_w_0().items_center().gap_1().when(
                        !live,
                        |controls| {
                            controls
                                .child(
                                    Button::new("choose-skill")
                                        .small()
                                        .ghost()
                                        .icon(Glyph::Slash)
                                        .selected(self.skill_menu)
                                        .tooltip("Skills & commands")
                                        .on_click(cx.listener(|this, _, w, cx| {
                                            this.skill_menu = !this.skill_menu;
                                            this.highlighted = 0;
                                            this.focus(w, cx);
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    div().debug_selector(|| "mode-picker".into()).child(
                                        Select::new(&self.mode)
                                            .accessibility_label("Agent mode")
                                            .small()
                                            .w(px(104.))
                                            .menu_width(px(150.)),
                                    ),
                                )
                        },
                    ))
                    .child(submit),
            );
        box_view.child(
            h_flex()
                .mt_1()
                .pt_2()
                .border_t_1()
                .border_color(cx.theme().border)
                .flex_wrap()
                .justify_between()
                .gap_1()
                .child(
                    h_flex()
                        .gap_1()
                        .child(
                            div().debug_selector(|| "provider-picker".into()).child(
                                Select::new(&self.providers)
                                    .small()
                                    .w(px(110.))
                                    .menu_width(px(160.))
                                    .accessibility_label("Provider")
                                    .disabled(self.running),
                            ),
                        )
                        .when(self.model.is_some(), |row| {
                            row.child(
                                div().debug_selector(|| "model-picker".into()).child(
                                    Select::new(&self.models)
                                        .accessibility_label("Model")
                                        .icon(Glyph::Cpu)
                                        .small()
                                        .w(px(140.))
                                        .disabled(self.running)
                                        .search_placeholder("Find a model…")
                                        .menu_width(px(245.)),
                                ),
                            )
                        })
                        .when(self.model.is_some(), |row| {
                            row.child(
                                div().debug_selector(|| "effort-picker".into()).child(
                                    Select::new(&self.effort)
                                        .accessibility_label("Reasoning effort")
                                        .icon(Glyph::Gauge)
                                        .small()
                                        .w(px(84.))
                                        .menu_width(px(124.))
                                        .placeholder("Fixed")
                                        .disabled(
                                            self.running
                                                || self
                                                    .model
                                                    .as_ref()
                                                    .is_none_or(|m| m.info.efforts.is_empty()),
                                        ),
                                ),
                            )
                        }),
                )
                .when(live, |row| {
                    row.child(crate::ui::caption("Temporary chat", cx))
                })
                .when(!live, |row| {
                    row.child(
                        h_flex()
                            .gap_1()
                            .text_color(cx.theme().muted_foreground)
                            .id("context-budget")
                            .role(Role::Label)
                            .aria_value(format!("Read-only, about {percent}% mock context"))
                            .text_size(px(crate::ui::STATUS_SIZE))
                            .child(Icon::new(Glyph::LockKeyhole).xsmall())
                            .child("Read-only")
                            .child(format!(" · ~{percent}% mock context")),
                    )
                }),
        )
    }
}
