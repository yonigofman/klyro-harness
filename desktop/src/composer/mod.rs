//! Native, session-local prompt composition: the retained editor, the local
//! model settings, the staged context and the skill completion.
//!
//! One composer belongs to one session, so switching sessions never moves a
//! draft. All selectable data is synthetic; [`Draft`] is the snapshot a
//! duplicate adopts and Phase 02 persists.
mod references;
mod view;

use crate::{
    context::{ContextKind, ContextMention},
    context_picker::{ContextPicker, PickerEvent},
};
use gpui_kit::{
    component::{
        IndexPath,
        input::{InputEvent, TextareaState},
        select::{SearchableVec, SelectEvent, SelectItem, SelectState},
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
    pub fn name(self) -> &'static str {
        self.name
    }

    pub fn provider(self) -> &'static str {
        self.provider
    }

    /// The reasoning efforts this model exposes; empty when it has none.
    pub fn efforts(self) -> &'static [&'static str] {
        self.efforts
    }

    /// The mock context window, in units the usage indicator counts.
    pub fn capacity(self) -> usize {
        self.capacity
    }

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
    if let Some(at) = word.rfind('@')
        && word[..at]
            .chars()
            .next_back()
            .is_none_or(|c| matches!(c, '(' | '[' | '{' | '"' | '\''))
    {
        return Some((Trigger::Resources, start + at..cursor, &word[at + 1..]));
    }
    let query = word.strip_prefix('/')?;
    let end = text[cursor..]
        .find(char::is_whitespace)
        .map_or(text.len(), |i| cursor + i);
    Some((Trigger::Skills, start..end, query))
}

/// The agent modes this local build offers.
pub const MODES: &[&str] = &["Ask", "Investigate", "Plan"];
/// The mode a session starts in when no preference is stored.
pub const DEFAULT_MODE: &str = MODES[1];

/// An unsent prompt and the local model settings around it. The composer owns
/// the live values; this is the snapshot the workspace copies when a session is
/// duplicated and the shape Phase 02 persists with its session.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Draft {
    pub text: String,
    pub mode: &'static str,
    pub model: &'static str,
    pub effort: Option<&'static str>,
    pub context: Vec<ContextMention>,
    pub skills: Vec<&'static str>,
    /// Mock context estimate for the conversation so far, in the same units
    /// the composer's usage indicator reports.
    pub context_units: usize,
}

#[derive(Clone)]
pub struct Prompt {
    pub text: String,
    pub mode: &'static str,
    pub model: &'static str,
    pub effort: Option<&'static str>,
    pub context: Vec<ContextMention>,
    pub skills: Vec<&'static str>,
}
pub enum ComposerEvent {
    Send(Prompt),
    Stop,
}
type Choice = SelectState<Vec<&'static str>>;

pub struct AgentComposer {
    pub editor: Entity<TextareaState>,
    catalog: &'static [Model],
    models: Entity<SelectState<SearchableVec<Model>>>,
    mode: Entity<Choice>,
    effort: Entity<Choice>,
    model: Model,
    context: Entity<ContextPicker>,
    skills: Vec<&'static str>,
    skill_menu: bool,
    highlighted: usize,
    pub running: bool,
    history_units: usize,
}
impl EventEmitter<ComposerEvent> for AgentComposer {}
impl AgentComposer {
    pub fn new(
        catalog: &'static [Model],
        catalog_unavailable: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let model = catalog[0];
        let editor = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 5)
                .submit_on_enter(true)
                .placeholder("Ask about this workspace, @ a resource, or / a skill…")
        });
        let choices = |items, index, window: &mut Window, cx: &mut Context<Self>| {
            cx.new(|cx| SelectState::new(items, Some(IndexPath::default().row(index)), window, cx))
        };
        let preferred = crate::prefs::get(cx).agent_mode().to_owned();
        let mode = choices(
            MODES.to_vec(),
            MODES
                .iter()
                .position(|mode| *mode == preferred)
                .unwrap_or(1),
            window,
            cx,
        );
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
                SearchableVec::new(catalog.to_vec()),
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
                PickerEvent::Picked { item, mention } => {
                    this.pick_reference(*item, *mention, window, cx)
                }
                PickerEvent::Dismissed => this.focus(window, cx),
            }
            cx.notify();
        })
        .detach();
        cx.subscribe_in(&editor, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::Change) {
                this.refresh_selection(cx);
                let input = this.editor.read(cx);
                let value = input.value();
                let token = completion(&value, input.cursor()).filter(|(_, range, _)| {
                    input.focus_handle(cx).is_focused(window)
                        && !input
                            .tokens()
                            .iter()
                            .any(|span| span.range().contains(&range.start))
                });
                this.skill_menu = matches!(token, Some((Trigger::Skills, _, _)));
                if let Some((Trigger::Resources, _, query)) = token {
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
            catalog,
            models,
            mode,
            effort,
            model,
            context,
            skills: Vec::new(),
            skill_menu: false,
            highlighted: 0,
            running: false,
            history_units: 0,
        }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.editor.update(cx, |input, cx| input.focus(window, cx));
    }

    /// The unsent prompt and local settings as they stand now.
    pub fn draft(&self, cx: &App) -> Draft {
        Draft {
            text: self.editor.read(cx).value().to_string(),
            mode: self
                .mode
                .read(cx)
                .selected_value()
                .copied()
                .unwrap_or(MODES[0]),
            model: self.model.name,
            effort: self.effort.read(cx).selected_value().copied(),
            context: self.references(cx),
            skills: self.skills.clone(),
            context_units: self.history_units,
        }
    }

    /// Adopts a draft taken from another session, or restored from storage.
    /// An unknown mode or model keeps this composer's own selection, so a
    /// stale record cannot clear the local catalog.
    pub fn restore(&mut self, draft: &Draft, window: &mut Window, cx: &mut Context<Self>) {
        self.editor.update(cx, |input, cx| {
            input.set_value(draft.editor_content(), window, cx)
        });
        if let Some(row) = MODES.iter().position(|mode| *mode == draft.mode) {
            self.mode.update(cx, |state, cx| {
                state.set_selected_index(Some(IndexPath::default().row(row)), window, cx)
            });
        }
        if let Some(row) = self
            .catalog
            .iter()
            .position(|model| model.name == draft.model)
        {
            self.model = self.catalog[row];
            self.models.update(cx, |state, cx| {
                state.set_selected_index(Some(IndexPath::default().row(row)), window, cx)
            });
        }
        let model = self.model;
        self.effort.update(cx, |state, cx| {
            state.set_items(model.efforts.to_vec(), window, cx);
            state.set_selected_index(model.default_effort(draft.effort), window, cx);
        });
        self.refresh_selection(cx);
        self.skills = draft.skills.clone();
        self.history_units = draft.context_units;
        cx.notify();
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
        crate::fixtures::SKILLS
            .iter()
            .map(|(name, _)| *name)
            .filter(|name| name.contains(&query))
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
    }
    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let value = self.editor.read(cx).value();
        let text = value.trim();
        if text.is_empty() || self.running {
            return;
        }
        let leading = value.len() - value.trim_start().len();
        let mut context = self.references(cx);
        for mention in &mut context {
            mention.range = mention.range.start - leading..mention.range.end - leading;
        }
        let prompt = Prompt {
            text: text.to_owned(),
            mode: self
                .mode
                .read(cx)
                .selected_value()
                .copied()
                .unwrap_or("Ask"),
            model: self.model.name,
            effort: self.effort.read(cx).selected_value().copied(),
            context,
            skills: std::mem::take(&mut self.skills),
        };
        self.history_units += prompt.text.len().div_ceil(4) + prompt.context.len() * 128;
        self.running = true;
        self.skill_menu = false;
        self.close_picker(cx);
        self.context
            .update(cx, |picker, cx| picker.set_selected(vec![], cx));
        self.editor.update(cx, |input, cx| {
            input.set_value("", window, cx);
            input.focus(window, cx)
        });
        cx.emit(ComposerEvent::Send(prompt));
        cx.notify();
    }
}
