//! The conversation column: the opening question, each turn, the agent's
//! reply, the recorded tool calls and the sample chooser.
use super::Workspace;
use crate::conversation;
use crate::fixtures::SAMPLES;
use crate::sessions::{RunState, Snapshot, State, Turn};
use crate::ui::{self, caption, technical};
use gpui_kit::assets::IconName as Glyph;
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable,
    alert::Alert,
    button::{Button, ButtonVariants},
    h_flex,
    label::Label,
    scroll::ScrollableElement,
    v_flex,
};
use gpui_kit::{prelude::*, *};

impl Workspace {
    pub(super) fn conversation(&self, cx: &Context<Self>) -> Div {
        let Some(s) = self.store.active() else {
            return v_flex();
        };
        let scroll = self.scroll.clone();
        let previous_max = self.previous_scroll_max.clone();
        let has_result = s.turns.last().is_some_and(|t| t.surface.is_some());
        let viewport = v_flex()
            .on_children_prepainted(move |_, window, cx| {
                // Markdown can remeasure after the final result event. Keep the
                // bottom visible only when the reader was already at that edge.
                let new_max = scroll.max_offset().y;
                let old_max = previous_max.replace(Some(new_max));
                if has_result
                    && old_max.is_some_and(|old| {
                        new_max > old && (scroll.offset().y + old).abs() <= px(1.)
                    })
                {
                    scroll.scroll_to_bottom();
                    window.defer(cx, |window, _| window.refresh());
                }
            })
            .id(("conversation", self.store.active_index()))
            .track_scroll(&self.scroll)
            .overflow_y_scroll()
            .size_full()
            .when(s.state == State::Empty && s.turns.is_empty(), |v| {
                v.justify_center()
            });
        let mut thread = v_flex()
            .w_full()
            .max_w(px(ui::CONVERSATION_WIDTH))
            .flex_shrink_0()
            .gap_4();
        match s.state {
            State::Ready => {
                if let Some(snapshot) = s.snapshot.filter(|_| s.show_opening) {
                    thread =
                        thread
                            .child(
                                h_flex()
                                    .gap_2()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(Icon::new(Glyph::Network).small())
                                    .child(technical("demo-cluster  /  staging", cx)),
                            )
                            .child(
                                div()
                                    .text_size(px(ui::QUESTION_SIZE))
                                    .line_height(px(32.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(Label::new(snapshot.question)),
                            )
                            .child(
                                h_flex()
                                    .mt_2()
                                    .gap_2()
                                    .child(img(self.brand.mark(cx)).size(px(20.)))
                                    .child(
                                        div()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(Label::new("Klyro")),
                                    )
                                    .child(caption("Simulated investigation", cx)),
                            )
                            .child(
                                v_flex()
                                    .gap_2()
                                    .child(
                                        div()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_size(px(ui::RESULT_SIZE))
                                            .child(Label::new(snapshot.event)),
                                    )
                                    .child(conversation::markdown(usize::MAX, snapshot.answer))
                                    .child(
                                        h_flex()
                                            .mt_2()
                                            .gap_2()
                                            .child(
                                                Icon::new(Glyph::CornerDownRight)
                                                    .small()
                                                    .text_color(cx.theme().muted_foreground),
                                            )
                                            .child(
                                                Button::new("event-detail")
                                                    .small()
                                                    .ghost()
                                                    .label(snapshot.detail)
                                                    .tooltip("Open recorded event")
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.inspect(true, cx)
                                                    })),
                                            ),
                                    ),
                            )
                            .child(div().max_w(px(ui::READING_WIDTH)).child(
                                conversation::tool_calls(
                                    snapshot.tools,
                                    s.trace_expanded,
                                    cx.listener(|this, _, _, cx| {
                                        if let Some(session) = this.store.active_mut() {
                                            session.trace_expanded = !session.trace_expanded;
                                        }
                                        cx.notify();
                                    }),
                                    cx.listener(|this, events: &bool, _, cx| {
                                        this.inspect(*events, cx)
                                    }),
                                    cx,
                                ),
                            ));
                }
            }
            State::Failed => {
                thread = thread
                    .child(
                        Alert::error("snapshot-error", "The local sample could not be read.")
                            .title("Snapshot unavailable"),
                    )
                    .child(
                        h_flex().child(
                            div().debug_selector(|| "retry".into()).child(
                                Button::new("retry")
                                    .small()
                                    .icon(Glyph::RotateCw)
                                    .label("Reload sample")
                                    .on_click(cx.listener(Self::retry)),
                            ),
                        ),
                    )
            }
            State::Loading => thread = thread.child(caption("Reading the sample…", cx)),
            State::Empty if s.turns.is_empty() => {
                let demo = self.active_composer().read(cx).provider.is_demo();
                thread = thread
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(ui::QUESTION_SIZE))
                            .child(Label::new("What should we look into?")),
                    )
                    .when(demo,|thread|thread.child(caption(
                        "Ask a question, attach a sample resource with @, or open a recorded investigation.",
                        cx,
                    ))
                    .child(self.starting_points(cx)))
            }
            State::Empty => {}
        }
        thread = thread.children(
            s.turns
                .iter()
                .enumerate()
                .map(|(index, turn)| self.exchange(index, turn, index + 1 == s.turns.len(), cx)),
        );
        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        viewport.child(
                            v_flex()
                                .items_center()
                                .w_full()
                                .flex_shrink_0()
                                .px_6()
                                .py_6()
                                .child(thread),
                        ),
                    )
                    .vertical_scrollbar(&self.scroll),
            )
            .child(
                v_flex().items_center().px_6().pb_4().pt_2().child(
                    div()
                        .debug_selector(|| "composer-column".into())
                        .w_full()
                        .max_w(px(ui::CONVERSATION_WIDTH))
                        .child(self.active_composer().clone()),
                ),
            )
    }
    /// A new session's starting points: the recorded investigations this build
    /// can open. The same chooser appears after an unresolved prompt, so one
    /// control teaches both.
    fn starting_points(&self, cx: &Context<Self>) -> impl IntoElement {
        v_flex()
            .pt_4()
            .gap_2()
            .child(caption("Recorded investigations", cx))
            .child(
                h_flex()
                    .debug_selector(|| "starting-points".into())
                    .flex_wrap()
                    .gap_2()
                    .children(SAMPLES.iter().map(|sample| {
                        Button::new(SharedString::from(format!("start-{}", sample.workload)))
                            .debug_selector(move || format!("start-{}", sample.workload))
                            .small()
                            .outline()
                            .h(px(28.))
                            .px_3()
                            .icon(Glyph::Box)
                            .label(sample.title)
                            .tooltip(sample.question)
                            .on_click(
                                cx.listener(move |this, _, w, cx| {
                                    this.choose_sample(sample, w, cx)
                                }),
                            )
                    })),
            )
    }

    fn exchange(
        &self,
        index: usize,
        turn: &Turn,
        is_last: bool,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let prompt = &turn.prompt;
        let mut exchange = v_flex()
            .id(("turn", index))
            .debug_selector(move || format!("turn-{index}"))
            .w_full()
            .gap_4()
            .child(conversation::prompt_bubble(prompt, cx));
        let answer = turn.output();
        let live = !prompt.model.provider.is_demo();
        let choose_sample = !live && answer.is_none() && is_last;
        if answer.is_some() || index == 0 {
            let body = answer.unwrap_or("Which workload should we investigate?");
            let reply = v_flex()
                .max_w(px(ui::READING_WIDTH))
                .gap_2()
                .child(conversation::agent_signature(
                    index,
                    self.brand.mark(cx),
                    prompt,
                    cx,
                ))
                .children(conversation::run_state(turn.state, live, cx))
                .when(!live, |reply| {
                    reply.child(conversation::markdown(index, body.to_owned()))
                })
                .when(live && !turn.reports.is_empty(), |reply| {
                    reply.child(caption("Model assessment", cx))
                })
                .when(
                    live && turn.state == RunState::Complete
                        && turn.reports.is_empty()
                        && prompt.kubernetes_scope.is_some(),
                    |reply| {
                        reply.child(caption(
                            "No Kubernetes evidence was read for this turn.",
                            cx,
                        ))
                    },
                )
                .when(live && turn.state != RunState::Reading, |reply| {
                    reply.child(conversation::chat_markdown(index, body.to_owned()))
                })
                .when(
                    turn.state == RunState::Complete && answer.is_some(),
                    |reply| {
                        reply.child(conversation::message_actions(
                            index,
                            body.to_owned(),
                            !live,
                            cx.listener(Self::retry),
                            cx,
                        ))
                    },
                );
            exchange = exchange.child(reply);
            if let (Some(surface), Some(evidence)) = (&turn.surface, turn.evidence) {
                exchange = exchange.child(self.generated_result(index, surface, evidence, cx));
            }
            exchange = exchange.children(turn.reports.iter().enumerate().map(
                |(report_index, report)| self.observation(index, report_index, turn, report, cx),
            ));
            if !turn.activity.is_empty() {
                exchange = exchange.child(conversation::run_activity(
                    index,
                    &turn.activity,
                    turn.activity_expanded,
                    cx.listener(move |this, _, _, cx| this.toggle_run_activity(index, cx)),
                    cx,
                ));
            }
        }
        if choose_sample {
            exchange = exchange.child(
                v_flex()
                    .gap_2()
                    .child(caption("Recorded samples", cx))
                    .child(
                        h_flex()
                            .debug_selector(|| "sample-choices".into())
                            .flex_wrap()
                            .gap_2()
                            .children(SAMPLES.iter().map(|sample| {
                                Button::new(sample.resource_id)
                                    .debug_selector(move || format!("choose-{}", sample.workload))
                                    .small()
                                    .h(px(28.))
                                    .px_3()
                                    .icon(Glyph::Box)
                                    .label(sample.title)
                                    .tooltip(format!(
                                        "Use the {} snapshot in this conversation",
                                        sample.workload
                                    ))
                                    .on_click(cx.listener(move |this, _, w, cx| {
                                        this.choose_sample(sample, w, cx)
                                    }))
                            })),
                    ),
            );
        }
        exchange
    }

    pub(crate) fn toggle_run_activity(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(session) = self.store.active_mut() else {
            return;
        };
        let last = index + 1 == session.turns.len();
        let Some(turn) = session.turns.get_mut(index) else {
            return;
        };
        turn.activity_expanded = !turn.activity_expanded;
        if last && turn.activity_expanded {
            self.scroll.scroll_to_bottom();
        }
        cx.notify();
    }

    fn choose_sample(
        &mut self,
        sample: &'static Snapshot,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(session) = self.store.active_mut() {
            session.choose_sample(sample);
            self.save_metadata();
        }
        self.events_tab = false;
        self.scroll.scroll_to_bottom();
        self.focus_composer(&crate::actions::FocusComposer, window, cx);
        cx.notify();
    }

    /// Re-reads a snapshot that failed to load. The read is simulated, so the
    /// delay is the fixture's, not a provider's.
    fn retry(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.store.active_id() else {
            return;
        };
        if let Some(session) = self.store.by_id_mut(id) {
            session.state = State::Loading;
        }
        cx.notify();
        let delay = cx
            .background_executor()
            .timer(std::time::Duration::from_millis(650));
        cx.spawn(async move |this, cx| {
            delay.await;
            let _ = this.update(cx, |this, cx| {
                if let Some(session) = this.store.by_id_mut(id) {
                    session.state = State::Ready;
                    this.save_metadata();
                }
                cx.notify();
            });
        })
        .detach();
    }
}
