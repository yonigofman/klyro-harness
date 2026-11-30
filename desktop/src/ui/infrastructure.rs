//! Kubernetes result views. The catalog chooses a view; the snapshot supplies every value.
use super::{RESOURCE_SIZE, caption, technical};
use gpui_kit::{
    assets::IconName as Glyph,
    component::{
        ActiveTheme, Selectable, Sizable,
        button::{Button, ButtonVariants},
        h_flex,
        label::Label,
        v_flex,
    },
    prelude::*,
    *,
};
use klyro_genui::{Component, Infrastructure, Surface};
use klyro_kubernetes::{Evidence, PodRecord};

const SEGMENTS: usize = 40;
const TOPOLOGY_NODES: usize = 40;

pub(crate) struct DeploymentView<'a> {
    pub evidence: &'a Evidence,
    pub selected_pod: Option<&'a str>,
    pub select_pod: &'a dyn Fn(&'a PodRecord) -> Button,
}

impl DeploymentView<'_> {
    pub fn render(&self, surface: &Surface, cx: &App) -> AnyElement {
        self.node(surface, surface.root(), cx)
    }

    fn node(&self, surface: &Surface, id: &str, cx: &App) -> AnyElement {
        let content = match surface.get(id) {
            Some(Component::Column(children)) => v_flex()
                .w_full()
                .gap_3()
                .children(children.iter().map(|child| self.node(surface, child, cx)))
                .into_any_element(),
            Some(Component::Infrastructure(Infrastructure::ResourceCard)) => {
                self.resource(cx).into_any_element()
            }
            Some(Component::Infrastructure(Infrastructure::DeploymentHealth)) => {
                self.rollout(cx).into_any_element()
            }
            Some(Component::Infrastructure(Infrastructure::TopologyMap)) => {
                self.topology(cx).into_any_element()
            }
            Some(Component::Infrastructure(Infrastructure::PodGrid)) => {
                self.pod_grid(cx).into_any_element()
            }
            _ => caption("No deployment view available.", cx).into_any_element(),
        };
        div()
            .id(SharedString::from(id.to_owned()))
            .debug_selector({
                let id = id.to_owned();
                move || format!("infrastructure-{id}")
            })
            .w_full()
            .min_w_0()
            .child(content)
            .into_any_element()
    }

    fn resource(&self, cx: &App) -> impl IntoElement {
        let workload = &self.evidence.deployment;
        v_flex()
            .gap_2()
            .p_3()
            .rounded(cx.theme().radius)
            .bg(cx.theme().secondary)
            .child(
                h_flex()
                    .justify_between()
                    .gap_2()
                    .flex_wrap()
                    .child(caption(
                        format!("Deployment / {}", self.evidence.scope.namespace),
                        cx,
                    ))
                    .child(caption(workload.rollout_state().to_owned(), cx)),
            )
            .child(
                Label::new(workload.name.clone())
                    .text_size(px(RESOURCE_SIZE))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(
                h_flex()
                    .gap_4()
                    .flex_wrap()
                    .child(caption(format!("{} desired", workload.desired), cx))
                    .child(caption(
                        workload
                            .revision
                            .as_ref()
                            .map_or("Revision unknown".to_owned(), |r| format!("Revision {r}")),
                        cx,
                    )),
            )
    }

    fn rollout(&self, cx: &App) -> impl IntoElement {
        let workload = &self.evidence.deployment;
        let pods = &self.evidence.pods;
        let missing = (workload.desired as usize).saturating_sub(pods.items.len());
        let placeholders = if pods.partial {
            0
        } else {
            missing.min(SEGMENTS.saturating_sub(pods.items.len()))
        };
        let segments = pods.items.iter().take(SEGMENTS).map(|pod| {
            let latest =
                workload.revision.as_ref().is_some_and(|current| {
                    self.evidence.sets.items.iter().any(|set| {
                        set.uid == pod.owner_uid && set.revision.as_ref() == Some(current)
                    })
                });
            let color = pod_color(pod, cx);
            let fill = if pod.ready == Some(true) && !latest {
                cx.theme().background
            } else {
                color.opacity(0.55)
            };
            div()
                .flex_1()
                .min_w(px(4.))
                .max_w(px(36.))
                .h(px(10.))
                .border_1()
                .border_color(color)
                .rounded(px(2.))
                .bg(fill)
        });
        let pending = (0..placeholders).map(|_| {
            div()
                .flex_1()
                .min_w(px(4.))
                .max_w(px(36.))
                .h(px(10.))
                .border_1()
                .border_color(cx.theme().border)
                .rounded(px(2.))
        });
        v_flex()
            .gap_2()
            .child(caption("Rollout health", cx))
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .flex_wrap()
                    .child(
                        technical(
                            format!("{} / {}", count(workload.ready), workload.desired),
                            cx,
                        )
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(22.)),
                    )
                    .child(caption("ready", cx))
                    .child(caption(
                        format!(
                            "{} updated · {} available",
                            count(workload.updated),
                            count(workload.available)
                        ),
                        cx,
                    )),
            )
            .child(
                h_flex()
                    .gap_1()
                    .flex_wrap()
                    .children(segments.chain(pending)),
            )
            .when(
                pods.partial || pods.items.len().saturating_add(missing) > SEGMENTS,
                |view| view.child(caption("Replica segments show a limited sample.", cx)),
            )
    }

    fn topology(&self, cx: &App) -> impl IntoElement {
        let sets = &self.evidence.sets;
        let pods = &self.evidence.pods;
        let mut remaining = TOPOLOGY_NODES - 1;
        let mut branches = Vec::new();
        let line = cx.theme().border;
        for set in &sets.items {
            if remaining == 0 {
                break;
            }
            remaining -= 1;
            let mut children = Vec::new();
            for pod in pods
                .items
                .iter()
                .filter(|p| p.owner_uid == set.uid)
                .take(remaining)
            {
                remaining -= 1;
                children.push(
                    h_flex()
                        .gap_1()
                        .items_center()
                        .child(div().w(px(12.)).h(px(1.)).bg(line))
                        .child(
                            (self.select_pod)(pod)
                                .debug_selector({
                                    let name = pod.name.clone();
                                    move || format!("topology-pod-{name}")
                                })
                                .small()
                                .ghost()
                                .selected(self.selected_pod == Some(&pod.uid))
                                .child(
                                    h_flex()
                                        .gap_1()
                                        .child(pod_pip(pod, cx))
                                        .child(technical(pod.name.clone(), cx).truncate())
                                        .child(caption(pod_status(pod), cx)),
                                ),
                        ),
                );
            }
            branches.push(
                v_flex()
                    .gap_1()
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .min_w_0()
                            .child(div().w(px(12.)).h(px(1.)).bg(line))
                            .child(caption("ReplicaSet", cx))
                            .child(technical(set.name.clone(), cx).truncate()),
                    )
                    .when(!children.is_empty(), |branch| {
                        branch.child(
                            v_flex()
                                .ml_4()
                                .gap_1()
                                .border_l_1()
                                .border_color(line)
                                .children(children),
                        )
                    }),
            );
        }
        let shortened = sets.partial
            || pods.partial
            || 1 + sets.items.len() + pods.items.len() > TOPOLOGY_NODES;
        v_flex()
            .gap_2()
            .child(caption("Topology · controller ownership", cx))
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(gpui_kit::component::Icon::new(Glyph::Network).small())
                    .child(technical(self.evidence.deployment.name.clone(), cx).truncate()),
            )
            .when(branches.is_empty(), |view| {
                view.child(caption("No owned ReplicaSets in this read.", cx))
            })
            .child(
                v_flex()
                    .ml_2()
                    .gap_2()
                    .border_l_1()
                    .border_color(line)
                    .children(branches),
            )
            .when(shortened, |view| {
                view.child(caption("Showing a limited set of ownership links.", cx))
            })
    }

    fn pod_grid(&self, cx: &App) -> impl IntoElement {
        let pods = &self.evidence.pods;
        let ready = pods
            .items
            .iter()
            .filter(|pod| pod.ready == Some(true))
            .count();
        let not_ready = pods
            .items
            .iter()
            .filter(|pod| pod.ready == Some(false))
            .count();
        let unknown = pods.items.len() - ready - not_ready;
        v_flex()
            .gap_2()
            .child(
                h_flex()
                    .justify_between()
                    .gap_2()
                    .flex_wrap()
                    .child(caption("Pods", cx))
                    .child(caption(
                        format!("{ready} ready · {not_ready} not ready · {unknown} unknown"),
                        cx,
                    )),
            )
            .when(pods.items.is_empty(), |view| {
                view.child(caption("No owned pods in this read.", cx))
            })
            .child(
                h_flex()
                    .gap_1()
                    .flex_wrap()
                    .children(pods.items.iter().map(|pod| {
                        (self.select_pod)(pod)
                            .debug_selector({
                                let name = pod.name.clone();
                                move || format!("grid-pod-{name}")
                            })
                            .xsmall()
                            .ghost()
                            .compact()
                            .selected(self.selected_pod == Some(&pod.uid))
                            .tooltip(format!(
                                "{} · {} · {} restarts",
                                pod.name,
                                pod_status(pod),
                                pod.restarts
                            ))
                            .child(pod_pip(pod, cx))
                    })),
            )
    }
}

fn count(value: Option<u32>) -> String {
    value.map_or_else(|| "—".into(), |n| n.to_string())
}

pub(crate) fn pod_status(pod: &PodRecord) -> &str {
    match (pod.ready, pod.reason.as_deref(), pod.phase.as_str()) {
        (Some(true), _, _) => "Ready",
        (_, Some(reason), _) => reason,
        (_, _, phase @ ("Failed" | "Pending" | "Succeeded")) => phase,
        (Some(false), _, _) => "Not ready",
        (_, _, phase) => phase,
    }
}

fn pod_color(pod: &PodRecord, cx: &App) -> Hsla {
    match (pod.ready, pod_status(pod)) {
        (Some(true), _) => cx.theme().success,
        (_, "Failed" | "CrashLoopBackOff" | "OOMKilled") => cx.theme().danger,
        (Some(false), _) => cx.theme().warning,
        (None, _) => cx.theme().muted_foreground,
    }
}

fn pod_pip(pod: &PodRecord, cx: &App) -> Div {
    let color = pod_color(pod, cx);
    div()
        .size(px(12.))
        .border_1()
        .border_color(color)
        .rounded(px(
            if pod.phase == "Failed" || pod.reason.as_deref() == Some("CrashLoopBackOff") {
                6.
            } else {
                2.
            },
        ))
        .when(pod.ready.is_some(), |cell| cell.bg(color))
}
