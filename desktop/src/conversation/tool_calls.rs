//! The recorded tool calls behind a finding: a disclosure that names how many
//! there are, and one row per call with what it read and how long it took.
//!
//! The rows stay buttons so the keyboard reaches them, and the disclosure
//! reports its state to assistive technology as well as visually.
use super::ToolCall;
use crate::ui::{caption, technical};
use gpui_kit::assets::IconName as Glyph;
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable,
    button::{Button, ButtonVariants},
    collapsible::Collapsible,
    h_flex, v_flex,
};
use gpui_kit::{prelude::*, *};
use std::rc::Rc;

/// `on_toggle` opens and closes the disclosure; `on_open` receives a call's
/// `events` flag so the caller can show it in the right inspector view.
pub fn tool_calls(
    calls: &'static [ToolCall],
    expanded: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_open: impl Fn(&bool, &mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let on_open = Rc::new(on_open);
    let label = match calls.len() {
        1 => "1 recorded tool call".to_owned(),
        count => format!("{count} recorded tool calls"),
    };
    v_flex()
        .pt_2()
        .border_t_1()
        .border_color(cx.theme().border)
        .child(
            h_flex().debug_selector(|| "recorded-reads".into()).child(
                Button::new("recorded-reads")
                    .small()
                    .ghost()
                    .icon(if expanded {
                        Glyph::ChevronDown
                    } else {
                        Glyph::ChevronRight
                    })
                    .label(label)
                    .aria_expanded(expanded)
                    .on_click(on_toggle),
            ),
        )
        .child(
            Collapsible::new().open(expanded).content(
                v_flex()
                    .pl_3()
                    .border_l_1()
                    .border_color(cx.theme().border)
                    .children(calls.iter().map(|call| {
                        let open = on_open.clone();
                        let events = call.events;
                        Button::new(call.name)
                            .ghost()
                            .small()
                            .w_full()
                            .icon(if call.events {
                                Glyph::ListTree
                            } else {
                                Glyph::Box
                            })
                            .accessibility_label(format!("{} on {}", call.name, call.target))
                            .tooltip("Open this read in the inspector")
                            .child(
                                h_flex()
                                    .w_full()
                                    .min_w_0()
                                    .gap_3()
                                    .items_center()
                                    .child(technical(call.name, cx))
                                    .child(
                                        div().flex_1().min_w_0().child(caption(call.summary, cx)),
                                    )
                                    .child(
                                        h_flex()
                                            .flex_shrink_0()
                                            .gap_2()
                                            .items_center()
                                            // Recorded reads are complete by
                                            // definition: the mark reports
                                            // that they ran, not a verdict.
                                            .child(
                                                Icon::new(Glyph::Check)
                                                    .xsmall()
                                                    .text_color(cx.theme().muted_foreground),
                                            )
                                            .child(caption(format!("{} ms", call.millis), cx)),
                                    ),
                            )
                            .on_click(move |_, window, cx| open(&events, window, cx))
                    })),
            ),
        )
}

/// The actual runtime lifecycle for this turn. Recorded evidence retains its own disclosure.
pub fn run_activity(
    index: usize,
    events: &[klyro_agent::Event],
    expanded: bool,
    toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    use klyro_agent::EventKind;
    let button = Button::new(("run-activity", index))
        .small()
        .ghost()
        .debug_selector(move || format!("run-activity-{index}"))
        .icon(if expanded {
            Glyph::ChevronDown
        } else {
            Glyph::ChevronRight
        })
        .label("Run activity")
        .aria_expanded(expanded)
        .on_click(toggle);
    v_flex().items_start().child(button).when(expanded, |view| {
        view.child(
            v_flex()
                .pl_3()
                .gap_1()
                .children(events.iter().filter_map(|event| {
                    let label = match &event.kind {
                        EventKind::Started => "Started".to_owned(),
                        EventKind::Requested(name) => {
                            format!("Requested {}", name.unwrap_or("unknown tool"))
                        }
                        EventKind::Denied => "Read denied".to_owned(),
                        EventKind::Read(name) => format!("Read {name}"),
                        EventKind::Finished(Ok(())) => "Finished".to_owned(),
                        EventKind::Finished(Err(error)) => error.to_string(),
                        EventKind::Usage(counts) => {
                            format!("{} input · {} output tokens", counts.input, counts.output)
                        }
                        EventKind::SurfaceRejected(_) => {
                            "Skipped an invalid result update".to_owned()
                        }
                        EventKind::Surface(_) | EventKind::AnswerDelta(_) => return None,
                    };
                    Some(caption(label, cx))
                })),
        )
    })
}
