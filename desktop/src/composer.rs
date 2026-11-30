//! Native, session-local prompt composition. All selectable data is synthetic.
use crate::{
    context::{ContextKind, ContextRef},
    context_picker::{ContextPicker, PickerEvent, glyph},
};
use gpui_kit::{
    assets::IconName as Glyph,
    component::{
        ActiveTheme, Disableable, Icon, IndexPath, Selectable, Sizable,
        button::{Button, ButtonVariants},
        h_flex,
        input::{InputEvent, Textarea, TextareaState},
        select::{SearchableVec, Select, SelectEvent, SelectItem, SelectState},
        v_flex,
    },
    prelude::*,
    *,
};
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Model {
    name: &'static str,
    provider: &'static str,
    capacity: usize,
    efforts: &'static [&'static str],
}

impl Model {
    fn default_effort(self, preferred: Option<&str>) -> Option<IndexPath> {
        let index = |name| self.efforts.iter().position(|effort| *effort == name);
        preferred
            .and_then(index)
            .or_else(|| index("Medium"))
            .or_else(|| (!self.efforts.is_empty()).then_some(0))
            .map(|row| IndexPath::default().row(row))
    }
}

impl SelectItem for Model {
    type Value = Self;
    fn title(&self) -> SharedString {
        format!("{} · {}", self.name, self.provider).into()
    }
    fn value(&self) -> &Self {
        self
    }
}

// The selector consumes capabilities rather than branching on a provider ID.
pub const SAMPLE_MODELS: &[Model] = &[
    Model {
        name: "Atlas",
        provider: "Mock local",
        capacity: 32000,
        efforts: &["Low", "Medium", "High"],
    },
    Model {
        name: "Swift",
        provider: "Mock local",
        capacity: 8000,
        efforts: &[],
    },
    Model {
        name: "Meridian",
        provider: "Mock lab",
        capacity: 64000,
        efforts: &["Low", "High"],
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Trigger {
    Resources,
    Skills,
}

fn completion(text: &str, cursor: usize) -> Option<(Trigger, Range<usize>, &str)> {
    let prefix = text.get(..cursor)?;
    let start = prefix
        .rfind(char::is_whitespace)
        .map_or(0, |i| i + prefix[i..].chars().next().unwrap().len_utf8());
    let word = &prefix[start..];
    let picker = match word.as_bytes().first()? {
        b'@' => Trigger::Resources,
        b'/' => Trigger::Skills,
        _ => return None,
    };
    let end = text[cursor..]
        .find(char::is_whitespace)
        .map_or(text.len(), |i| cursor + i);
    Some((picker, start..end, &word[1..]))
}

#[derive(Clone)]
pub struct Prompt {
    pub text: String,
    pub mode: &'static str,
    pub model: &'static str,
    pub effort: Option<&'static str>,
    pub context: Vec<ContextRef>,
    pub skills: Vec<&'static str>,
}
pub enum ComposerEvent {
    Send(Prompt),
    Stop,
}
type Choice = SelectState<Vec<&'static str>>;

pub struct AgentComposer {
    pub editor: Entity<TextareaState>,
    models: Entity<SelectState<SearchableVec<Model>>>,
    mode: Entity<Choice>,
    effort: Entity<Choice>,
    model: Model,
    context: Entity<ContextPicker>,
    skills: Vec<&'static str>,
    skill_menu: bool,
    mention_active: bool,
    highlighted: usize,
    pub running: bool,
    history_units: usize,
}
impl EventEmitter<ComposerEvent> for AgentComposer {}
impl AgentComposer {
    pub fn new(
        models: &[Model],
        catalog_unavailable: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let model = models[0];
        let editor = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 5)
                .submit_on_enter(true)
                .placeholder("Ask about this workspace, @ a resource, or / a skill…")
        });
        let choices = |items, index, window: &mut Window, cx: &mut Context<Self>| {
            cx.new(|cx| SelectState::new(items, Some(IndexPath::default().row(index)), window, cx))
        };
        let mode = choices(vec!["Ask", "Investigate", "Plan"], 1, window, cx);
        let effort = cx.new(|cx| {
            SelectState::new(
                model.efforts.to_vec(),
                model.default_effort(None),
                window,
                cx,
            )
        });
        let models = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(models.to_vec()),
                Some(IndexPath::default()),
                window,
                cx,
            )
            .searchable(true)
        });
        cx.subscribe_in(
            &models,
            window,
            |this, _, event: &SelectEvent<SearchableVec<Model>>, window, cx| {
                if let SelectEvent::Confirm(Some(model)) = event {
                    this.model = *model;
                    this.effort.update(cx, |state, cx| {
                        let next = model.default_effort(state.selected_value().copied());
                        state.set_items(model.efforts.to_vec(), window, cx);
                        state.set_selected_index(next, window, cx);
                    });
                    cx.notify();
                }
            },
        )
        .detach();
        let context = cx.new(|cx| ContextPicker::new(catalog_unavailable, window, cx));
        cx.subscribe_in(&context, window, |this, _, event, window, cx| {
            match event {
                PickerEvent::Changed if this.mention_active => {
                    this.mention_active = false;
                    this.consume_token(Trigger::Resources, window, cx);
                }
                PickerEvent::Dismissed => {
                    this.mention_active = false;
                    this.focus(window, cx);
                }
                _ => {}
            }
            cx.notify();
        })
        .detach();
        cx.subscribe_in(&editor, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::Change) {
                let input = this.editor.read(cx);
                let value = input.value();
                let token = completion(&value, input.cursor());
                this.skill_menu = matches!(token, Some((Trigger::Skills, _, _)));
                if let Some((Trigger::Resources, _, query)) = token {
                    this.mention_active = true;
                    this.context.update(cx, |p, cx| {
                        p.show(Some(ContextKind::Resource), query, window, cx)
                    });
                }
                this.highlighted = 0;
                cx.notify();
            }
        })
        .detach();
        Self {
            editor,
            models,
            mode,
            effort,
            model,
            context,
            skills: Vec::new(),
            skill_menu: false,
            mention_active: false,
            highlighted: 0,
            running: false,
            history_units: 0,
        }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.editor.update(cx, |input, cx| input.focus(window, cx));
    }
    fn options(&self, cx: &App) -> Vec<&'static str> {
        if !self.skill_menu {
            return vec![];
        }
        let input = self.editor.read(cx);
        let text = input.value();
        let query = completion(&text, input.cursor())
            .filter(|(k, _, _)| *k == Trigger::Skills)
            .map_or("", |(_, _, q)| q)
            .to_lowercase();
        ["rollout-review", "probe-analysis", "summarize"]
            .iter()
            .copied()
            .filter(|s| s.contains(&query))
            .collect()
    }
    fn move_highlight(&mut self, down: bool, cx: &mut Context<Self>) {
        let count = self.options(cx).len();
        if count > 0 {
            self.highlighted = (self.highlighted + if down { 1 } else { count - 1 }) % count;
            cx.notify();
            cx.stop_propagation();
        }
    }
    fn accept_highlight(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(&value) = self.options(cx).get(self.highlighted) {
            self.attach(value, window, cx)
        }
    }
    fn attach(&mut self, value: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        self.skill_menu = false;
        self.consume_token(Trigger::Skills, window, cx);
        if value == "summarize" {
            self.editor.update(cx, |input, cx| {
                input.insert("Summarize the available evidence. ", window, cx)
            });
        } else if !self.skills.contains(&value) {
            self.skills.push(value);
        }
        self.focus(window, cx);
        cx.notify();
    }
    fn consume_token(&mut self, kind: Trigger, w: &mut Window, cx: &mut Context<Self>) {
        self.editor.update(cx, |input, cx| {
            if let Some((active, range, _)) = completion(&input.value(), input.cursor())
                && active == kind
            {
                input.set_selected_range(range, cx);
                input.replace("", w, cx);
            }
        });
    }
    pub fn close_picker(&mut self, cx: &mut Context<Self>) {
        self.context.update(cx, |p, cx| p.hide(cx));
        self.mention_active = false;
    }
    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.editor.read(cx).value().trim().to_owned();
        if text.is_empty() || self.running {
            return;
        }
        let prompt = Prompt {
            text,
            mode: self
                .mode
                .read(cx)
                .selected_value()
                .copied()
                .unwrap_or("Ask"),
            model: self.model.name,
            effort: self.effort.read(cx).selected_value().copied(),
            context: self.context.update(cx, |p, cx| p.take_selected(cx)),
            skills: std::mem::take(&mut self.skills),
        };
        self.history_units += prompt.text.len().div_ceil(4) + prompt.context.len() * 128;
        self.running = true;
        self.skill_menu = false;
        self.close_picker(cx);
        self.editor.update(cx, |input, cx| {
            input.set_value("", window, cx);
            input.focus(window, cx)
        });
        cx.emit(ComposerEvent::Send(prompt));
        cx.notify();
    }
}

impl Render for AgentComposer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.editor.focus_handle(cx).is_focused(window);
        let used = self.history_units
            + self.editor.read(cx).value().len().div_ceil(4)
            + self.context.read(cx).selected().len() * 128;
        let percent = (100 * used).div_ceil(self.model.capacity).min(100);
        let can_send = !self.editor.read(cx).value().trim().is_empty();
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
        for &r in self.context.read(cx).selected() {
            attachments = attachments.child(
                div()
                    .debug_selector(move || format!("chip-{}", r.id))
                    .child(
                        Button::new(r.id)
                            .xsmall()
                            .icon(glyph(r.kind))
                            .label(format!("{}  ×", r.name))
                            .tooltip(format!("Remove {}", r.name))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.context.update(cx, |p, cx| p.remove(r.id, cx));
                                cx.notify();
                            })),
                    ),
            );
        }
        for &name in &self.skills {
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
        box_view = box_view.child(attachments);
        let submit = Button::new("send-stop")
            .small()
            .primary()
            .icon(if self.running {
                Glyph::Square
            } else {
                Glyph::ArrowUp
            })
            .accessibility_label(if self.running {
                "Stop simulation"
            } else {
                "Send prompt"
            })
            .tooltip(if self.running {
                "Stop simulation"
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
                    .appearance(false)
                    .aria_label("Agent prompt")
                    .accessibility_id("agent-prompt"),
            )
            .child(
                h_flex()
                    .justify_between()
                    .gap_1()
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w_0()
                            .items_center()
                            .gap_1()
                            .child(
                                Button::new("attach-resource")
                                    .small()
                                    .ghost()
                                    .icon(Glyph::AtSign)
                                    .tooltip("Mention a resource")
                                    .on_click(cx.listener(|this, _, w, cx| {
                                        this.skill_menu = false;
                                        this.context.update(cx, |p, cx| {
                                            p.show(Some(ContextKind::Resource), "", w, cx)
                                        });
                                        cx.notify();
                                    })),
                            )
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
                            ),
                    )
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
                            div().debug_selector(|| "model-picker".into()).child(
                                Select::new(&self.models)
                                    .accessibility_label("Model and provider")
                                    .icon(Glyph::Cpu)
                                    .small()
                                    .w(px(150.))
                                    .search_placeholder("Find a mock model or provider…")
                                    .menu_width(px(260.)),
                            ),
                        )
                        .child(
                            div().debug_selector(|| "effort-picker".into()).child(
                                Select::new(&self.effort)
                                    .accessibility_label("Reasoning effort")
                                    .icon(Glyph::Gauge)
                                    .small()
                                    .w(px(84.))
                                    .menu_width(px(124.))
                                    .placeholder("Fixed")
                                    .disabled(self.model.efforts.is_empty()),
                            ),
                        ),
                )
                .child(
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
                ),
        )
    }
}
