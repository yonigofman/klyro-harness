//! The evidence inspector: the resource a finding came from, its replicas and
//! the recorded event behind it.
use super::Workspace;
use crate::sessions::State;
use crate::ui::{self, caption, technical};
use gpui_kit::assets::IconName as Glyph;
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable,
    button::{Button, ButtonVariants},
    description_list::DescriptionList,
    h_flex,
    label::Label,
    scroll::ScrollableElement,
    tab::{Tab, TabBar},
    v_flex,
};
use gpui_kit::{prelude::*, *};

impl Workspace {
    pub(super) fn evidence(&self, cx: &Context<Self>) -> Div {
        let Some(s) = self.store.active() else {
            return v_flex();
        };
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
        } else if let Some(pod) = snapshot
            .pods
            .iter()
            .find(|pod| Some(pod.name) == s.selected_replica)
        {
            panel = panel
                .child(
                    h_flex().child(
                        Button::new("back-to-workload")
                            .small()
                            .ghost()
                            .icon(Glyph::ChevronLeft)
                            .label(snapshot.workload)
                            .accessibility_label("Back to deployment")
                            .on_click(cx.listener(|this, _, _, cx| this.inspect(false, cx))),
                    ),
                )
                .child(
                    v_flex().gap_1().child(caption("Pod", cx)).child(
                        technical(pod.name, cx)
                            .text_size(px(ui::RESOURCE_SIZE))
                            .font_weight(FontWeight::SEMIBOLD),
                    ),
                )
                .child(
                    DescriptionList::horizontal()
                        .bordered(false)
                        .columns(1)
                        .small()
                        .item(
                            caption("Readiness", cx).into_any_element(),
                            ui::replica_status(pod.ready, cx).into_any_element(),
                            1,
                        )
                        .item(
                            caption("Namespace", cx).into_any_element(),
                            technical("staging", cx).into_any_element(),
                            1,
                        )
                        .item(
                            caption("Source", cx).into_any_element(),
                            Label::new("Local fixture").into_any_element(),
                            1,
                        ),
                )
                .when(!pod.ready, |panel| {
                    panel.child(
                        v_flex()
                            .gap_1()
                            .child(caption("Recorded event", cx))
                            .child(Label::new(snapshot.event))
                            .child(technical(snapshot.detail, cx)),
                    )
                });
        } else {
            let (ready, total) = snapshot.readiness();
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
                    snapshot.pods.iter().map(|pod| {
                        h_flex()
                            .id(pod.name)
                            .tooltip(move |w, cx| {
                                gpui_kit::component::tooltip::Tooltip::new(pod.name).build(w, cx)
                            })
                            .gap_2()
                            .justify_between()
                            .child(technical(pod.name, cx).min_w_0().truncate())
                            .child(ui::replica_status(pod.ready, cx))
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

    /// Shows the inspector on the resource or the event view.
    pub(super) fn inspect(&mut self, events: bool, cx: &mut Context<Self>) {
        self.show_evidence = true;
        self.events_tab = events;
        if let Some(session) = self.store.active_mut() {
            session.selected_replica = None;
        }
        crate::prefs::update(cx, |prefs| prefs.set_inspector_visible(true));
        cx.notify();
    }

    /// The inspector only opens on a readable snapshot, so the toggle is a
    /// no-op while a session has none.
    pub(crate) fn toggle_evidence(
        &mut self,
        _: &crate::actions::ToggleEvidence,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.store.active().map(|session| session.state) != Some(State::Ready) {
            return;
        }
        self.show_evidence = !self.show_evidence;
        let visible = self.show_evidence;
        crate::prefs::update(cx, |prefs| prefs.set_inspector_visible(visible));
        cx.notify();
    }
}
