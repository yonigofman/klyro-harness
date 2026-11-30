mod composer;
mod context;
mod context_picker;
mod session;
mod ui;

use composer::{AgentComposer, ComposerEvent, SAMPLE_MODELS};
use gpui_kit::assets::IconName as Glyph;
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, Selectable, Sizable, ThemeMode,
    alert::Alert,
    button::{Button, ButtonVariants},
    description_list::DescriptionList,
    h_flex,
    label::Label,
    resizable::{h_resizable, resizable_panel},
    scroll::ScrollableElement,
    tab::{Tab, TabBar},
    v_flex,
};
use gpui_kit::{prelude::*, *};
use session::{RunState, SAMPLES, Session, Snapshot, State, Turn};
use std::time::Duration;
use ui::{caption, technical};
gpui_kit::actions!(
    klyro,
    [
        FocusComposer,
        ToggleEvidence,
        NewSession,
        PreviousSession,
        NextSession
    ]
);

const COMPOSER_KEY: &str = if cfg!(target_os = "macos") {
    "cmd-l"
} else {
    "ctrl-l"
};
const EVIDENCE_KEY: &str = if cfg!(target_os = "macos") {
    "cmd-shift-e"
} else {
    "ctrl-shift-e"
};
const NEW_SESSION_KEY: &str = if cfg!(target_os = "macos") {
    "cmd-n"
} else {
    "ctrl-n"
};

struct Workspace {
    sessions: Vec<Session>,
    composers: Vec<Entity<AgentComposer>>,
    active: usize,
    start_focus: FocusHandle,
    show_evidence: bool,
    rail: bool,
    events_tab: bool,
    scroll: ScrollHandle,
    wordmark: [std::sync::Arc<Image>; 2],
    mark: [std::sync::Arc<Image>; 2],
}
impl Workspace {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::from_sessions(Session::fixtures(), window, cx)
    }
    fn from_sessions(sessions: Vec<Session>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let composers = (0..sessions.len())
            .map(|i| Self::make_composer(i, sessions[i].state == State::Failed, window, cx))
            .collect::<Vec<_>>();
        let start_focus = cx.focus_handle();
        if let Some(first) = composers.first() {
            first.read(cx).editor.focus_handle(cx).focus(window, cx);
        } else {
            start_focus.focus(window, cx);
        }
        let asset =
            |bytes: &[u8]| std::sync::Arc::new(Image::from_bytes(ImageFormat::Svg, bytes.to_vec()));
        Self {
            sessions,
            composers,
            active: 0,
            start_focus,
            show_evidence: true,
            rail: false,
            events_tab: false,
            scroll: ScrollHandle::new(),
            wordmark: [
                asset(include_bytes!("../assets/klyro-wordmark-dark.svg")),
                asset(include_bytes!("../assets/klyro-wordmark-light.svg")),
            ],
            mark: [
                asset(include_bytes!("../assets/klyro-mark-dark.svg")),
                asset(include_bytes!("../assets/klyro-mark-light.svg")),
            ],
        }
    }
    fn make_composer(
        index: usize,
        catalog_unavailable: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<AgentComposer> {
        let composer =
            cx.new(|cx| AgentComposer::new(SAMPLE_MODELS, catalog_unavailable, window, cx));
        cx.subscribe_in(
            &composer,
            window,
            move |this, composer, event, window, cx| {
                match event {
                    ComposerEvent::Send(prompt) => {
                        let session = &mut this.sessions[index];
                        let turn = session.turns.len();
                        let state = session.submit(prompt);
                        if turn == 0 && !session.show_opening && index == this.active {
                            window.set_window_title(&format!("{} · Klyro", session.title));
                        }
                        if index == this.active {
                            this.scroll.scroll_to_bottom();
                        }
                        if state == RunState::Complete {
                            composer.update(cx, |c, cx| {
                                c.running = false;
                                cx.notify();
                            });
                            cx.notify();
                            return;
                        }
                        cx.spawn(async move |this, cx| {
                            for (delay, state) in
                                [(850, RunState::Streaming), (1650, RunState::Complete)]
                            {
                                cx.background_executor()
                                    .timer(Duration::from_millis(delay))
                                    .await;
                                let active = this.update(cx, |this, cx| {
                                    let entry = &mut this.sessions[index].turns[turn];
                                    if entry.state == RunState::Stopped {
                                        return false;
                                    }
                                    entry.state = state;
                                    if state == RunState::Complete {
                                        this.composers[index].update(cx, |c, cx| {
                                            c.running = false;
                                            cx.notify()
                                        });
                                    }
                                    if index == this.active {
                                        this.scroll.scroll_to_bottom();
                                    }
                                    cx.notify();
                                    true
                                });
                                if !matches!(active, Ok(true)) {
                                    break;
                                }
                            }
                        })
                        .detach();
                    }
                    ComposerEvent::Stop => {
                        if let Some(turn) = this.sessions[index].turns.last_mut() {
                            turn.state = RunState::Stopped;
                        }
                        this.composers[index].update(cx, |c, cx| {
                            c.running = false;
                            cx.notify()
                        });
                    }
                }
                cx.notify();
            },
        )
        .detach();
        composer
    }
    fn select(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.composers[self.active].update(cx, |c, cx| c.close_picker(cx));
        self.active = index;
        window.set_window_title(&format!("{} · Klyro", self.sessions[index].title));
        self.events_tab = false;
        self.scroll = ScrollHandle::new();
        self.focus_composer(&FocusComposer, window, cx);
        cx.notify();
    }
    fn focus_composer(&mut self, _: &FocusComposer, window: &mut Window, cx: &mut Context<Self>) {
        self.composers[self.active].update(cx, |c, cx| c.focus(window, cx));
    }
    fn new_session(&mut self, _: &NewSession, window: &mut Window, cx: &mut Context<Self>) {
        let i = self.sessions.len();
        let number = self.sessions.iter().filter(|s| !s.show_opening).count() + 1;
        self.sessions
            .push(Session::empty(format!("Untitled session {number}")));
        self.composers
            .push(Self::make_composer(i, false, window, cx));
        self.select(i, window, cx);
    }
    fn choose_sample(
        &mut self,
        sample: &'static Snapshot,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let session = &mut self.sessions[self.active];
        session.choose_sample(sample);
        self.events_tab = false;
        self.scroll.scroll_to_bottom();
        self.focus_composer(&FocusComposer, window, cx);
        cx.notify();
    }
    fn toggle_evidence(&mut self, _: &ToggleEvidence, _: &mut Window, cx: &mut Context<Self>) {
        if self.sessions[self.active].state != State::Ready {
            return;
        }
        self.show_evidence = !self.show_evidence;
        cx.notify();
    }
    fn retry(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        let index = self.active;
        self.sessions[index].state = State::Loading;
        cx.notify();
        let delay = cx.background_executor().timer(Duration::from_millis(650));
        cx.spawn(async move |this, cx| {
            delay.await;
            let _ = this.update(cx, |this, cx| {
                this.sessions[index].state = State::Ready;
                cx.notify();
            });
        })
        .detach();
    }

    fn sidebar(&self, compact: bool, cx: &Context<Self>) -> Div {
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
                        img(self.mark[usize::from(!cx.theme().is_dark())].clone())
                            .w(px(24.))
                            .h(px(26.))
                    } else {
                        img(self.wordmark[usize::from(!cx.theme().is_dark())].clone())
                            .w(px(88.))
                            .h(px(32.))
                    }),
            );
        let new = ui::navigation_button("new-session", Glyph::SquarePen, "New session", compact)
            .debug_selector(|| "new-session".into())
            .tooltip("New session · ⌘/Ctrl N")
            .on_click(cx.listener(|this, _, w, cx| this.new_session(&NewSession, w, cx)));
        nav = nav.child(v_flex().px_2().py_2().child(new));
        let mut rows = v_flex()
            .min_h_0()
            .flex_1()
            .px_2()
            .gap_1()
            .when(!compact, |r| {
                r.child(div().px_2().pt_3().pb_1().child(caption("Sessions", cx)))
            });
        for (i, session) in self.sessions.iter().enumerate() {
            let active = i == self.active;
            rows = rows.child(
                div().debug_selector(move || format!("session-{i}")).child(
                    ui::navigation_button(
                        ("session", i),
                        Glyph::MessageSquare,
                        &session.title,
                        compact,
                    )
                    .selected(active)
                    .when(active, |row| {
                        row.accessibility_label(format!("{}, current session", session.title))
                    })
                    .tooltip(session.title.clone())
                    .on_click(cx.listener(move |this, _, w, cx| this.select(i, w, cx))),
                ),
            );
        }
        nav.child(rows.overflow_y_scrollbar().id("sessions")).child(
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
                            .child(caption("Synthetic data", cx)),
                    )
                }),
        )
    }
    fn inspect(&mut self, events: bool, cx: &mut Context<Self>) {
        self.show_evidence = true;
        self.events_tab = events;
        cx.notify();
    }
    fn trace_row(
        &self,
        icon: Glyph,
        label: &'static str,
        value: &'static str,
        events: bool,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        Button::new(label)
            .ghost()
            .small()
            .w_full()
            .icon(icon)
            .tooltip("Inspect this fixture")
            .child(
                h_flex()
                    .w_full()
                    .gap_3()
                    .child(technical(label, cx))
                    .child(caption(value, cx)),
            )
            .on_click(cx.listener(move |this, _, _, cx| this.inspect(events, cx)))
    }
    fn conversation(&self, cx: &Context<Self>) -> Div {
        let s = &self.sessions[self.active];
        let viewport = v_flex()
            .id(("conversation", self.active))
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
                    thread = thread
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
                                .child(
                                    img(self.mark[usize::from(!cx.theme().is_dark())].clone())
                                        .size(px(20.)),
                                )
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
                                .child(
                                    div()
                                        .max_w(px(ui::READING_WIDTH))
                                        .line_height(px(22.))
                                        .child(Label::new(snapshot.answer)),
                                )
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
                        .child(
                            v_flex()
                                .max_w(px(ui::READING_WIDTH))
                                .pt_2()
                                .border_t_1()
                                .border_color(cx.theme().border)
                                .child(
                                    h_flex().debug_selector(|| "recorded-reads".into()).child(
                                        Button::new("recorded-reads")
                                            .small()
                                            .ghost()
                                            .icon(if s.trace_expanded {
                                                Glyph::ChevronDown
                                            } else {
                                                Glyph::ChevronRight
                                            })
                                            .label("2 recorded tool calls")
                                            .aria_expanded(s.trace_expanded)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                let session = &mut this.sessions[this.active];
                                                session.trace_expanded = !session.trace_expanded;
                                                cx.notify();
                                            })),
                                    ),
                                )
                                .child(
                                    gpui_kit::component::collapsible::Collapsible::new()
                                        .open(s.trace_expanded)
                                        .content(
                                            v_flex()
                                                .max_w(px(ui::READING_WIDTH))
                                                .pl_3()
                                                .border_l_1()
                                                .border_color(cx.theme().border)
                                                .child(self.trace_row(
                                                    Glyph::Box,
                                                    "deployment.get",
                                                    snapshot.workload,
                                                    false,
                                                    cx,
                                                ))
                                                .child(self.trace_row(
                                                    Glyph::ListTree,
                                                    "events.list",
                                                    "1 event",
                                                    true,
                                                    cx,
                                                )),
                                        ),
                                ),
                        );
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
                thread = thread
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(ui::QUESTION_SIZE))
                            .child(Label::new("What should we look into?")),
                    )
                    .child(caption(
                        "Add a sample resource with @ or start with a question.",
                        cx,
                    ))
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
                        .child(self.composers[self.active].clone()),
                ),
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
        let bubble = v_flex()
            .self_end()
            .min_w_0()
            .max_w(relative(0.84))
            .px_3()
            .py_2()
            .gap_1()
            .rounded(px(ui::COMPOSER_RADIUS))
            .bg(cx.theme().secondary)
            .child(Label::new(prompt.text.clone()))
            .when(!prompt.skills.is_empty(), |r| {
                r.child(technical(prompt.skills.join(" · "), cx))
            })
            .when(!prompt.context.is_empty(), |r| {
                r.child(technical(
                    prompt
                        .context
                        .iter()
                        .map(|r| r.name)
                        .collect::<Vec<_>>()
                        .join(" · "),
                    cx,
                ))
            });
        let mut exchange = v_flex()
            .id(("turn", index))
            .debug_selector(move || format!("turn-{index}"))
            .w_full()
            .gap_4()
            .child(bubble);
        let answer = turn.output();
        let choose_sample = answer.is_none() && is_last;
        if answer.is_some() || index == 0 {
            let stamp = h_flex()
                .id("signature")
                .debug_selector(move || format!("reply-{index}"))
                .self_start()
                .gap_2()
                .child(img(self.mark[usize::from(!cx.theme().is_dark())].clone()).size(px(16.)))
                .child(Label::new("Klyro").font_weight(FontWeight::SEMIBOLD))
                .child(caption("Local preview", cx));
            let mode = prompt.mode;
            let model = prompt.model;
            let effort = prompt.effort;
            let stamp = stamp.tooltip(move |window, cx| {
                let mut settings = format!("{mode} · {model}");
                if let Some(effort) = effort {
                    settings.push_str(&format!(" / {effort}"));
                }
                gpui_kit::component::tooltip::Tooltip::new(settings).build(window, cx)
            });
            let reply = v_flex()
                .max_w(px(ui::READING_WIDTH))
                .gap_2()
                .child(stamp)
                .child(
                    h_flex()
                        .items_start()
                        .gap_2()
                        .when(
                            matches!(turn.state, RunState::Reading | RunState::Streaming),
                            |r| r.child(gpui_kit::component::spinner::Spinner::new().xsmall()),
                        )
                        .child(div().min_w_0().line_height(px(22.)).child(Label::new(
                            answer.unwrap_or("Which workload should we investigate?"),
                        ))),
                );
            exchange = exchange.child(reply);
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

    fn evidence(&self, cx: &Context<Self>) -> Div {
        let s = &self.sessions[self.active];
        let panel = v_flex()
            .debug_selector(|| "evidence".into())
            .size_full()
            .px_4()
            .py_5()
            .gap_4()
            .bg(cx.theme().sidebar)
            .child(
                h_flex()
                    .gap_2()
                    .child(Icon::new(Glyph::PanelRight).small())
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(Label::new("Evidence inspector")),
                    ),
            );
        let (State::Ready, Some(snapshot)) = (s.state, &s.snapshot) else {
            return panel.child(caption("No snapshot available", cx));
        };
        let mut panel = panel.child(
            TabBar::new("inspector-tabs")
                .small()
                .underline()
                .selected_index(usize::from(self.events_tab))
                .children(
                    ["Resource", "Events"]
                        .into_iter()
                        .map(|label| Tab::new().aria_label(label).child(label)),
                )
                .on_click(cx.listener(|this, index: &usize, _, cx| this.inspect(*index == 1, cx))),
        );
        if self.events_tab {
            panel = panel
                .child(caption("Sample event log", cx))
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(Label::new(snapshot.event)),
                )
                .child(technical(snapshot.detail, cx));
        } else {
            let (ready, total) = snapshot.replicas;
            panel = panel
                .child(
                    v_flex().gap_1().child(caption("Deployment", cx)).child(
                        div()
                            .text_size(px(ui::RESOURCE_SIZE))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(Label::new(snapshot.workload)),
                    ),
                )
                .child(
                    v_flex()
                        .py_3()
                        .gap_2()
                        .border_y_1()
                        .border_color(cx.theme().border)
                        .child(
                            h_flex()
                                .justify_between()
                                .gap_2()
                                .child(
                                    v_flex().gap_1().child(caption("Ready replicas", cx)).child(
                                        technical(format!("{ready} / {total}"), cx)
                                            .text_size(px(24.))
                                            .font_weight(FontWeight::MEDIUM),
                                    ),
                                )
                                .when(ready < total, |r| {
                                    r.child(caption("Degraded", cx).text_color(cx.theme().warning))
                                }),
                        )
                        .child(h_flex().gap_1().children((0..total).map(|i| {
                            div().flex_1().h(px(5.)).bg(if i < ready {
                                cx.theme().muted_foreground
                            } else {
                                cx.theme().warning
                            })
                        }))),
                )
                .child(v_flex().gap_2().child(caption("Replicas", cx)).children(
                    snapshot.pods.iter().enumerate().map(|(i, pod)| {
                        h_flex()
                            .id(("replica", i))
                            .tooltip(move |w, cx| {
                                gpui_kit::component::tooltip::Tooltip::new(*pod).build(w, cx)
                            })
                            .gap_2()
                            .justify_between()
                            .child(technical(*pod, cx).min_w_0().truncate())
                            .child(
                                Label::new(if i < ready { "Ready" } else { "Not ready" })
                                    .flex_shrink_0()
                                    .text_size(px(ui::CAPTION_SIZE))
                                    .text_color(if i < ready {
                                        cx.theme().muted_foreground
                                    } else {
                                        cx.theme().warning
                                    }),
                            )
                    }),
                ))
                .child(
                    DescriptionList::horizontal()
                        .bordered(false)
                        .columns(1)
                        .label_width(px(78.))
                        .small()
                        .item(
                            caption("Namespace", cx).into_any_element(),
                            technical("staging", cx).into_any_element(),
                            1,
                        )
                        .item(
                            caption("Cluster", cx).into_any_element(),
                            technical("demo-cluster", cx).into_any_element(),
                            1,
                        )
                        .item(
                            caption("Source", cx).into_any_element(),
                            Label::new("Local fixture").into_any_element(),
                            1,
                        ),
                );
        }
        div()
            .size_full()
            .child(panel.overflow_y_scrollbar().id("inspector-scroll"))
    }
}
impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.sessions.is_empty() {
            return v_flex()
                .size_full()
                .bg(cx.theme().background)
                .text_color(cx.theme().foreground)
                .font_family(cx.theme().font_family.clone())
                .key_context("Klyro")
                .on_action(cx.listener(Self::new_session))
                .child(
                    gpui_kit::component::empty::Empty::new()
                        .child(
                            img(self.wordmark[usize::from(!cx.theme().is_dark())].clone())
                                .w(px(104.))
                                .h(px(36.)),
                        )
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
                                .on_click(cx.listener(|this, _, w, cx| {
                                    this.new_session(&NewSession, w, cx)
                                })),
                        ),
                )
                .into_any_element();
        }
        let center = self.conversation(cx);
        let has_snapshot = self.sessions[self.active].state == State::Ready
            && self.sessions[self.active].snapshot.is_some();
        let body = if self.show_evidence && has_snapshot {
            h_resizable("investigation-split")
                .child(
                    resizable_panel()
                        .size_range(px(340.)..px(4000.))
                        .child(center),
                )
                .child(
                    resizable_panel()
                        .size(px(ui::INSPECTOR_WIDTH))
                        .size_range(px(210.)..px(420.))
                        .child(self.evidence(cx)),
                )
                .into_any_element()
        } else {
            center.into_any_element()
        };
        h_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .font_family(cx.theme().font_family.clone())
            .key_context("Klyro")
            .on_action(cx.listener(Self::focus_composer))
            .on_action(cx.listener(Self::toggle_evidence))
            .on_action(cx.listener(Self::new_session))
            .on_action(cx.listener(|this, _: &PreviousSession, w, cx| {
                this.select(
                    (this.active + this.sessions.len() - 1) % this.sessions.len(),
                    w,
                    cx,
                )
            }))
            .on_action(cx.listener(|this, _: &NextSession, w, cx| {
                this.select((this.active + 1) % this.sessions.len(), w, cx)
            }))
            .child(self.sidebar(
                self.rail || window.viewport_size().width < px(ui::COMPACT_BREAKPOINT),
                cx,
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(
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
                                    .when(
                                        window.viewport_size().width >= px(ui::COMPACT_BREAKPOINT),
                                        |row| {
                                            row.child(
                                                Button::new("toggle-sidebar")
                                                    .small()
                                                    .ghost()
                                                    .icon(Glyph::PanelLeft)
                                                    .accessibility_label("Toggle session sidebar")
                                                    .tooltip("Toggle session sidebar")
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.rail = !this.rail;
                                                        cx.notify();
                                                    })),
                                            )
                                        },
                                    )
                                    .child(
                                        Label::new(self.sessions[self.active].title.clone())
                                            .min_w_0()
                                            .truncate(),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap_1()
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
                                            .on_click(cx.listener(|_, _, _, cx| {
                                                let mode = if cx.theme().is_dark() {
                                                    ThemeMode::Light
                                                } else {
                                                    ThemeMode::Dark
                                                };
                                                ui::apply_mode(mode, cx);
                                            })),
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
                            ),
                    )
                    .child(div().flex_1().min_h_0().child(body)),
            )
            .into_any_element()
    }
}
fn init(cx: &mut App) {
    gpui_kit::init(cx);
    ui::install(cx);
    cx.bind_keys([
        KeyBinding::new("ctrl-pageup", PreviousSession, Some("Klyro")),
        KeyBinding::new("ctrl-pagedown", NextSession, Some("Klyro")),
        KeyBinding::new(COMPOSER_KEY, FocusComposer, Some("Klyro")),
        KeyBinding::new(EVIDENCE_KEY, ToggleEvidence, Some("Klyro")),
        KeyBinding::new(NEW_SESSION_KEY, NewSession, Some("Klyro")),
    ]);
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
            init(cx);
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            gpui_kit::open_window(window_options(cx), cx, |window, cx| {
                cx.new(|cx| {
                    if std::env::args_os().any(|a| a == "--empty-workspace") {
                        Workspace::from_sessions(Vec::new(), window, cx)
                    } else {
                        Workspace::new(window, cx)
                    }
                })
            })
            .expect("open Klyro window");
            cx.activate(true);
        });
}

fn window_options(cx: &App) -> WindowOptions {
    let bounds = Bounds::centered(None, size(px(1120.), px(720.)), cx);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(800.), px(480.))),
        titlebar: Some(TitlebarOptions {
            title: Some("Klyro".into()),
            ..Default::default()
        }),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests;
