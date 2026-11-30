//! Native, session-local prompt composition: the retained editor, the local
//! model settings, the staged context and the skill completion.
//!
//! One composer belongs to one session, so switching sessions never moves a
//! draft. Provider catalogs supply models and reasoning options; context
//! references resolve against the current session scope or the sample catalog.

mod references;
mod view;

use crate::providers::{Account, ConnectionState, Model, PROVIDERS, Provider};
use crate::{
    context::{ContextKind, ContextMention, ContextRef, LiveCatalog},
    context_picker::{ContextPicker, PickerEvent},
};
use gpui_kit::{
    component::{
        IndexPath, WindowExt,
        input::{InputEvent, TextareaState},
        label::Label,
        select::{SearchableVec, SelectEvent, SelectState},
    },
    prelude::*,
    *,
};
use std::{collections::HashMap, ops::Range, sync::Arc};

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
/// duplicated. Drafts stay in memory.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Draft {
    pub text: String,
    pub mode: &'static str,
    pub provider: Provider,
    pub model: Option<String>,
    pub effort: Option<String>,
    pub context: Vec<ContextMention>,
    pub skills: Vec<&'static str>,
    /// Mock context estimate for the conversation so far, in the same units
    /// the composer's usage indicator reports.
    pub context_units: usize,
}

#[derive(Clone)]
pub struct Prompt {
    pub kubernetes_scope: Option<klyro_kubernetes::Scope>,
    pub text: String,
    pub mode: &'static str,
    pub model: Model,
    pub effort: Option<String>,
    pub context: Vec<ContextMention>,
    pub skills: Vec<&'static str>,
}
pub enum ComposerEvent {
    Send(Prompt),
    Stop,
    ProviderChanged,
}
type Choice = SelectState<Vec<&'static str>>;

pub struct AgentComposer {
    account: Entity<Account>,
    pub(crate) provider: Provider,
    providers: Entity<SelectState<Vec<Provider>>>,
    preferred_model: Option<String>,
    preferred_effort: Option<String>,
    pub editor: Entity<TextareaState>,

    models: Entity<SelectState<SearchableVec<Model>>>,
    mode: Entity<Choice>,
    effort: Entity<SelectState<Vec<SharedString>>>,
    model: Option<Model>,
    context: Entity<ContextPicker>,
    known_references: HashMap<String, ContextRef>,
    skills: Vec<&'static str>,
    skill_menu: bool,
    highlighted: usize,
    pub running: bool,
    history_units: usize,
}
impl EventEmitter<ComposerEvent> for AgentComposer {}
impl AgentComposer {
    pub fn new(
        provider: Provider,
        catalog_unavailable: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let account = Account::shared(cx);
        if !provider.is_demo() {
            account.update(cx, |account, cx| account.check(cx));
        }
        let catalog = account.read(cx).models(provider).to_vec();
        let initial = catalog
            .iter()
            .position(|m| m.info.is_default)
            .or_else(|| (!catalog.is_empty()).then_some(0));
        let model = initial.map(|i| catalog[i].clone());
        let providers = cx.new(|cx| {
            SelectState::new(
                PROVIDERS.to_vec(),
                PROVIDERS
                    .iter()
                    .position(|p| *p == provider)
                    .map(|i| IndexPath::default().row(i)),
                window,
                cx,
            )
        });
        cx.subscribe_in(
            &providers,
            window,
            |this, _, event: &SelectEvent<Vec<Provider>>, window, cx| {
                if let SelectEvent::Confirm(Some(provider)) = event {
                    this.select_provider(*provider, window, cx);
                }
            },
        )
        .detach();
        cx.observe_in(&account, window, |this, _, window, cx| {
            this.refresh_catalog(window, cx);
            cx.notify();
        })
        .detach();
        let editor = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 5)
                .submit_on_enter(true)
                .placeholder(provider.placeholder())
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
        let effort = cx.new(|cx| SelectState::new(Vec::<SharedString>::new(), None, window, cx));
        let models = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(catalog),
                initial.map(|i| IndexPath::default().row(i)),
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
                    this.preferred_model = Some(model.info.id.clone());
                    this.set_model(Some(model.clone()), None, window, cx);
                }
            },
        )
        .detach();
        let context = cx.new(|cx| ContextPicker::new(catalog_unavailable, window, cx));
        cx.subscribe_in(&context, window, |this, _, event, window, cx| {
            match event {
                PickerEvent::Picked { item, mention } => {
                    this.pick_reference(item.clone(), *mention, window, cx)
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
                let token = completion(&value, input.cursor()).filter(|(kind, range, _)| {
                    (*kind == Trigger::Resources || this.provider.is_demo())
                        && input.focus_handle(cx).is_focused(window)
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
        let mut this = Self {
            account,
            providers,
            provider,
            preferred_model: None,
            preferred_effort: None,
            editor,

            models,
            mode,
            effort,
            model: None,
            context,
            known_references: HashMap::new(),
            skills: Vec::new(),
            skill_menu: false,
            highlighted: 0,
            running: false,
            history_units: 0,
        };
        this.set_model(model, None, window, cx);
        this
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.editor.update(cx, |input, cx| input.focus(window, cx));
    }

    fn select_provider(&mut self, provider: Provider, window: &mut Window, cx: &mut Context<Self>) {
        self.provider = provider;
        self.preferred_model = None;
        self.preferred_effort = None;
        self.model = None;
        self.skill_menu = false;
        self.close_picker(cx);
        self.editor.update(cx, |editor, cx| {
            editor.set_placeholder(provider.placeholder(), window, cx)
        });
        if !provider.is_demo() {
            self.account.update(cx, |a, cx| a.check(cx));
        }
        self.refresh_catalog(window, cx);
        cx.emit(ComposerEvent::ProviderChanged);
        cx.notify();
    }

    fn refresh_catalog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let catalog = self.account.read(cx).models(self.provider).to_vec();
        let index = catalog
            .iter()
            .position(|m| Some(&m.info.id) == self.preferred_model.as_ref())
            .or_else(|| catalog.iter().position(|m| m.info.is_default))
            .or_else(|| (!catalog.is_empty()).then_some(0));
        let selected = index.map(|i| catalog[i].clone());
        self.models.update(cx, |s, cx| {
            s.set_items(SearchableVec::new(catalog), window, cx);
            s.set_selected_index(index.map(|i| IndexPath::default().row(i)), window, cx);
        });
        let preferred = self.preferred_effort.take().or_else(|| {
            self.effort
                .read(cx)
                .selected_value()
                .map(ToString::to_string)
        });
        if selected.is_none() {
            self.preferred_effort = preferred.clone();
        }
        self.set_model(selected, preferred.as_deref(), window, cx);
    }

    fn set_model(
        &mut self,
        model: Option<Model>,
        preferred: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let efforts = model
            .as_ref()
            .map(|m| {
                m.info
                    .efforts
                    .iter()
                    .cloned()
                    .map(SharedString::from)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let find = |name: &str| efforts.iter().position(|e| e.as_ref() == name);
        let index = preferred
            .and_then(find)
            .or_else(|| {
                model
                    .as_ref()?
                    .info
                    .default_effort
                    .as_deref()
                    .and_then(find)
            })
            .or_else(|| (!efforts.is_empty()).then_some(0));
        self.effort.update(cx, |s, cx| {
            s.set_items(efforts, window, cx);
            s.set_selected_index(index.map(|i| IndexPath::default().row(i)), window, cx);
        });
        self.model = model;
        cx.notify();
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
            provider: self.provider,
            model: self.model.as_ref().map(|m| m.info.id.clone()),
            effort: self
                .effort
                .read(cx)
                .selected_value()
                .map(ToString::to_string),
            context: self.references(cx),
            skills: self.skills.clone(),
            context_units: self.history_units,
        }
    }

    /// Adopts a draft taken from another session, or restored from storage.
    /// An unknown mode or model keeps this composer's own selection, so a
    /// stale record cannot clear the local catalog.
    pub fn restore(&mut self, draft: &Draft, window: &mut Window, cx: &mut Context<Self>) {
        self.known_references.extend(
            draft
                .context
                .iter()
                .filter(|mention| mention.item.live.is_some())
                .map(|mention| (mention.item.id.to_string(), mention.item.clone())),
        );
        self.editor.update(cx, |input, cx| {
            input.set_value(draft.editor_content(), window, cx)
        });
        if let Some(row) = MODES.iter().position(|mode| *mode == draft.mode) {
            self.mode.update(cx, |state, cx| {
                state.set_selected_index(Some(IndexPath::default().row(row)), window, cx)
            });
        }
        self.select_provider(draft.provider, window, cx);
        self.providers.update(cx, |s, cx| {
            s.set_selected_index(
                PROVIDERS
                    .iter()
                    .position(|p| *p == draft.provider)
                    .map(|i| IndexPath::default().row(i)),
                window,
                cx,
            )
        });
        self.preferred_model = draft.model.clone();
        self.preferred_effort = draft.effort.clone();
        self.refresh_catalog(window, cx);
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
    pub(crate) fn has_live_catalog(&self, cx: &App) -> bool {
        self.context.read(cx).has_live_catalog()
    }

    pub(crate) fn set_live_catalog(
        &self,
        catalog: Option<Arc<LiveCatalog>>,
        cx: &mut Context<Self>,
    ) {
        self.context
            .update(cx, |picker, cx| picker.set_live_catalog(catalog, cx));
        cx.notify();
    }

    fn live_context_blocker(&self, cx: &App) -> Option<&'static str> {
        let picker = self.context.read(cx);
        let mut attached = picker
            .selected()
            .iter()
            .filter(|item| item.live.is_some())
            .peekable();
        if attached.peek().is_none() {
            None
        } else if attached.any(|item| !picker.contains_live(item)) {
            Some("Reconnect this scope or remove the unavailable Kubernetes tags.")
        } else if self.provider.is_demo() {
            Some("Choose ChatGPT to send Kubernetes tags. Offline demo uses recorded samples.")
        } else {
            None
        }
    }

    fn can_send(&self, cx: &App) -> bool {
        self.model.is_some()
            && (self.provider.is_demo()
                || self.account.read(cx).state == ConnectionState::Connected)
            && self.live_context_blocker(cx).is_none()
    }

    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.editor.read(cx).value().trim().is_empty() || self.running || !self.can_send(cx) {
            return;
        }
        let catalog = self.context.read(cx).live_catalog();
        let scope = (!self.provider.is_demo())
            .then(|| catalog.as_ref().map(|catalog| catalog.scope.clone()))
            .flatten();
        let Some(scope) = scope else {
            self.submit(None, window, cx);
            return;
        };
        let draft = self.draft(cx);
        let attached = draft
            .context
            .iter()
            .any(|mention| mention.item.live.is_some());
        let composer = cx.weak_entity();
        window.open_alert_dialog(cx, move |alert, _, _| {
            let composer = composer.clone();
            let draft = draft.clone();
            let scope = scope.clone();
            let catalog = catalog.clone();
            let detail = if attached {
                "OpenAI can receive the Deployment count, tagged resource identities and bounded read results."
            } else {
                "OpenAI can receive the deployment count for this namespace."
            };
            alert.confirm()
                .title(Label::new(format!("Allow Kubernetes reads in {}?", scope.namespace)))
                .description(Label::new(detail))
                .ok_text("Send to ChatGPT")
                .cancel_text("Keep editing")
                .on_ok(move |_, window, cx| {
                    let _ = composer.update(cx, |this, cx| {
                        let current = this.context.read(cx).live_catalog();
                        let same_catalog = current.as_ref().zip(catalog.as_ref())
                            .is_some_and(|(current, approved)| Arc::ptr_eq(current, approved));
                        if same_catalog && this.draft(cx) == draft && this.can_send(cx) && !this.running {
                            this.submit(Some(scope.clone()), window, cx);
                        }
                    });
                    true
                })
        });
    }

    fn submit(
        &mut self,
        kubernetes_scope: Option<klyro_kubernetes::Scope>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let value = self.editor.read(cx).value();
        let text = value.trim();
        let leading = value.len() - value.trim_start().len();
        let mut context = self.references(cx);
        for mention in &mut context {
            mention.range = mention.range.start - leading..mention.range.end - leading;
        }
        let Some(model) = self.model.clone() else {
            return;
        };
        let prompt = Prompt {
            kubernetes_scope,
            text: text.to_owned(),
            mode: if !self.provider.is_demo() {
                "Ask"
            } else {
                self.mode
                    .read(cx)
                    .selected_value()
                    .copied()
                    .unwrap_or("Ask")
            },
            model,
            effort: self
                .effort
                .read(cx)
                .selected_value()
                .map(ToString::to_string),
            context,
            skills: if self.provider.is_demo() {
                std::mem::take(&mut self.skills)
            } else {
                vec![]
            },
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
