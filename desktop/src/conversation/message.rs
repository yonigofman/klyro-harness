//! One exchange: the prompt as submitted, the agent's reply, and the actions
//! that act on a message.
use crate::composer::Prompt;
use crate::sessions::RunState;
use crate::ui::{self, caption, technical};
use gpui_kit::assets::IconName as Glyph;
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable, WindowExt,
    bubble::{Bubble, BubbleContent},
    button::{Button, ButtonVariants},
    h_flex,
    label::Label,
    message::MessageAlignment,
    spinner::Spinner,
    text::TextView,
    tooltip::Tooltip,
    v_flex,
};
use gpui_kit::{prelude::*, *};

/// One recorded tool call behind a finding.
pub struct ToolCall {
    pub name: &'static str,
    pub target: &'static str,
    /// What the call returned, in the fewest words that stay accurate.
    pub summary: &'static str,
    /// Whether opening it shows the event view of the inspector.
    pub events: bool,
    /// The recorded duration of the simulated read.
    pub millis: u32,
}

/// The prompt as the person submitted it, with the skills and references it
/// carried.
pub fn prompt_bubble(prompt: &Prompt, cx: &App) -> impl IntoElement {
    let mut content = v_flex()
        .gap_1()
        .min_w_0()
        .child(Label::new(prompt.text.clone()));
    if !prompt.skills.is_empty() {
        content = content.child(technical(prompt.skills.join(" · "), cx));
    }
    if !prompt.context.is_empty() {
        content = content.child(technical(
            prompt
                .context
                .iter()
                .map(|reference| reference.name)
                .collect::<Vec<_>>()
                .join(" · "),
            cx,
        ));
    }
    h_flex().w_full().justify_end().child(
        Bubble::new()
            .alignment(MessageAlignment::End)
            .max_w(relative(0.84))
            .content(BubbleContent::new().child(content)),
    )
}

/// The agent's name, mark and the settings the turn ran with.
pub fn agent_signature(
    index: usize,
    mark: ImageSource,
    prompt: &Prompt,
    cx: &App,
) -> impl IntoElement {
    let settings = {
        let mut settings = format!("{} · {}", prompt.mode, prompt.model);
        if let Some(effort) = prompt.effort {
            settings.push_str(&format!(" / {effort}"));
        }
        settings
    };
    h_flex()
        .id("signature")
        .debug_selector(move || format!("reply-{index}"))
        .self_start()
        .gap_2()
        .child(img(mark).size(px(16.)))
        .child(Label::new("Klyro").font_weight(FontWeight::SEMIBOLD))
        .child(caption("Local preview", cx))
        .tooltip(move |window, cx| Tooltip::new(settings.clone()).build(window, cx))
}

/// Markdown body text: paragraphs, emphasis, lists and fenced code, rendered
/// by the Kit text view so a reply never needs its own parser.
pub fn markdown(index: usize, body: &'static str) -> impl IntoElement {
    div()
        .min_w_0()
        .max_w(px(ui::READING_WIDTH))
        .child(TextView::markdown(("reply-body", index), body).selectable(true))
}

/// Where a turn stands. A finished turn says nothing: its answer is the
/// evidence that it finished.
pub fn run_state(state: RunState, cx: &App) -> Option<AnyElement> {
    let waiting = |label: &'static str| {
        h_flex()
            .gap_2()
            .items_center()
            .child(Spinner::new().xsmall())
            .child(caption(label, cx))
            .into_any_element()
    };
    match state {
        RunState::Reading => Some(waiting("Reading the local fixture")),
        RunState::Streaming => Some(waiting("Answering")),
        RunState::Stopped => Some(
            h_flex()
                .gap_2()
                .items_center()
                .text_color(cx.theme().warning)
                .child(Icon::new(Glyph::CircleSlash).xsmall())
                .child(
                    Label::new("Stopped before it finished")
                        .text_size(px(ui::CAPTION_SIZE))
                        .font_weight(FontWeight::MEDIUM),
                )
                .into_any_element(),
        ),
        RunState::Complete => None,
    }
}

/// The actions that act on one reply. Copy puts the Markdown source on the
/// clipboard; retry replays the recorded read.
pub fn message_actions(
    index: usize,
    body: &'static str,
    on_retry: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let _ = cx;
    h_flex()
        .debug_selector(move || format!("message-actions-{index}"))
        .gap_1()
        .child(
            Button::new(("copy-reply", index))
                .ghost()
                .xsmall()
                .icon(Glyph::Copy)
                .accessibility_label("Copy this reply")
                .tooltip("Copy this reply")
                .on_click(move |_, window, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(body.to_owned()));
                    window.push_notification(
                        gpui_kit::component::notification::Notification::new()
                            .id1::<CopiedReply>(("copied", index))
                            .icon(Icon::new(Glyph::Copy))
                            .message("Copied the reply as Markdown"),
                        cx,
                    );
                }),
        )
        .child(
            Button::new(("retry-reply", index))
                .ghost()
                .xsmall()
                .icon(Glyph::RotateCw)
                .accessibility_label("Read this evidence again")
                .tooltip("Read this evidence again")
                .on_click(on_retry),
        )
}

/// Identity for the copy notification, so repeated copies replace one toast
/// instead of stacking.
struct CopiedReply;
