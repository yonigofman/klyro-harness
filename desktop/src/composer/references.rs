//! Selection in the catalogue is a projection of the editor's atomic inline tokens.
use super::{AgentComposer, Draft, Trigger, completion};
use crate::context::{ContextMention, ContextRef};
use crate::fixtures::FIXTURES;
use gpui_kit::component::input::{InlineToken, InputContent};
use gpui_kit::{App, Context, Window};

impl Draft {
    pub(super) fn editor_content(&self) -> InputContent {
        self.context
            .iter()
            .try_fold(InputContent::new(self.text.clone()), |content, mention| {
                content.with_token(mention.range.clone(), token(&mention.item))
            })
            .unwrap_or_else(|_| InputContent::new(self.text.clone()))
    }
}

fn token(item: &ContextRef) -> InlineToken {
    InlineToken::new(item.id.to_string(), format!("@{}", item.name))
}

impl AgentComposer {
    pub(super) fn references(&self, cx: &App) -> Vec<ContextMention> {
        self.editor
            .read(cx)
            .tokens()
            .iter()
            .filter_map(|span| {
                let id = span.token().id().as_ref();
                let item = self
                    .known_references
                    .get(id)
                    .or_else(|| FIXTURES.iter().find(|r| r.id == id))?
                    .clone();
                Some(ContextMention {
                    range: span.range(),
                    item,
                })
            })
            .collect()
    }

    pub(super) fn refresh_selection(&self, cx: &mut Context<Self>) {
        let mut selected = Vec::new();
        for mention in self.references(cx) {
            if !selected.contains(&mention.item) {
                selected.push(mention.item);
            }
        }
        self.context
            .update(cx, |picker, cx| picker.set_selected(selected, cx));
    }

    pub(super) fn pick_reference(
        &mut self,
        item: ContextRef,
        mention: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if item.live.is_some() {
            self.known_references
                .insert(item.id.to_string(), item.clone());
        }
        self.editor.update(cx, |input, cx| {
            let text = input.value();
            if !mention
                && input
                    .tokens()
                    .iter()
                    .any(|span| span.token().id().as_ref() == item.id)
            {
                let mut selection = input.selected_range();
                let ranges: Vec<_> = input
                    .tokens()
                    .iter()
                    .filter(|span| span.token().id().as_ref() == item.id)
                    .map(|span| span.range())
                    .collect();
                for mut range in ranges.into_iter().rev() {
                    if text[range.end..].starts_with(' ') {
                        range.end += 1;
                    }
                    let shift = |at: usize| at - at.saturating_sub(range.start).min(range.len());
                    selection = shift(selection.start)..shift(selection.end);
                    input.set_selected_range(range, cx);
                    input.replace("", window, cx);
                }
                input.set_selected_range(selection, cx);
                return;
            }
            let range = if mention {
                let Some((Trigger::Resources, range, _)) = completion(&text, input.cursor()) else {
                    return;
                };
                range
            } else {
                input.selected_range()
            };
            let before = text[..range.start].chars().next_back();
            let after = text[range.end..].chars().next();
            let start = range.start;
            let label = token(&item);
            let end = start + label.text().len();
            if input
                .replace_range_with_token(range, label, window, cx)
                .is_err()
            {
                return;
            }
            let leading_space = before.is_some_and(|c| c.is_alphanumeric() || c == '_');
            if leading_space {
                input.set_selected_range(start..start, cx);
                input.insert(" ", window, cx);
            }
            let end = end + usize::from(leading_space);
            let caret = end + usize::from(after == Some(' '));
            input.set_selected_range(caret..caret, cx);
            if after.is_none_or(|c| c.is_alphanumeric() || c == '_') {
                input.insert(" ", window, cx);
            }
        });
        self.refresh_selection(cx);
        if mention {
            self.close_picker(cx);
            self.focus(window, cx);
        }
    }
}
