//! Native projections of completed tool reads retained with the originating turn.
use super::{Workspace, investigation::Report};
use crate::{
    sessions::Turn,
    ui::{self, caption, technical},
};
use gpui_kit::{
    assets::IconName as Glyph,
    component::{
        ActiveTheme, Selectable, Sizable,
        button::{Button, ButtonVariants},
        h_flex, v_flex,
    },
    prelude::*,
    *,
};
use klyro_genui::{Rejection, Surface};
use std::sync::OnceLock;

impl Workspace {
    pub(super) fn observation(
        &self,
        turn_index: usize,
        report_index: usize,
        turn: &Turn,
        report: &Report,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let (scope, time) = report.source();
        let source = if turn.prompt.model.provider.is_demo() {
            format!(
                "Recorded Kubernetes evidence · {} / {}",
                scope.context, scope.namespace
            )
        } else {
            let local = chrono::DateTime::<chrono::Local>::from(time);
            format!(
                "Kubernetes evidence · {} / {} · {}",
                scope.context,
                scope.namespace,
                local.format("%H:%M:%S %Z")
            )
        };
        let expanded = turn.expanded_report == Some(report_index);
        let session = self.active_session().id;
        let heading = match report {
            Report::Deployment(evidence) => format!(
                "{} · {} / {} ready",
                evidence.deployment.name,
                evidence
                    .deployment
                    .ready
                    .map_or("—".into(), |n| n.to_string()),
                evidence.deployment.desired
            ),
            Report::Pod(evidence) => format!(
                "{} · {}",
                evidence.pod.name,
                ui::infrastructure::pod_status(&evidence.pod)
            ),
            Report::DeploymentCount {
                count, complete, ..
            } => {
                format!(
                    "{}{count} Deployments",
                    if *complete { "" } else { "At least " }
                )
            }
            Report::Logs { name, .. } => format!("{name} · Log signals"),
            Report::Unavailable { name, .. } => format!("{name} · Evidence unavailable"),
        };
        let row = v_flex()
            .id(("tool-observation", report_index))
            .debug_selector(move || format!("live-report-{turn_index}-{report_index}"))
            .max_w(px(ui::READING_WIDTH))
            .gap_2()
            .pt_2()
            .border_t_1()
            .border_color(cx.theme().border)
            .child(caption(source, cx))
            .child(
                h_flex().child(
                    Button::new("show-tool-observation")
                        .ghost()
                        .small()
                        .debug_selector(move || {
                            format!("expand-live-report-{turn_index}-{report_index}")
                        })
                        .icon(if expanded {
                            Glyph::ChevronDown
                        } else {
                            Glyph::ChevronRight
                        })
                        .label(heading)
                        .selected(expanded)
                        .tooltip(if expanded {
                            "Hide read details"
                        } else {
                            "Show read details"
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let Some(entry) = this.store.active_mut().filter(|s| s.id == session)
                            else {
                                return;
                            };
                            let Some(turn) = entry.turns.get_mut(turn_index) else {
                                return;
                            };
                            if turn.reports.get(report_index).is_some() {
                                turn.expanded_report = if turn.expanded_report == Some(report_index)
                                {
                                    None
                                } else {
                                    Some(report_index)
                                };
                                cx.notify();
                            }
                        })),
                ),
            );
        if !expanded {
            return row;
        }
        let body = match report {
            Report::Deployment(evidence) => {
                static LAYOUT: OnceLock<Result<Surface, Rejection>> = OnceLock::new();
                let mut content = v_flex().gap_2();
                if let Ok(layout) = LAYOUT.get_or_init(Surface::deployment_overview) {
                    let session = self.active_session().id;
                    let current = turn
                        .selected_live_pod
                        .as_ref()
                        .filter(|(index, _)| *index == report_index)
                        .map(|(_, uid)| uid.as_str());
                    content = content.child(
                        ui::infrastructure::DeploymentView {
                            evidence,
                            selected_pod: current,
                            select_pod: &|pod| {
                                let uid = pod.uid.clone();
                                Button::new(SharedString::from(uid.clone()))
                                    .accessibility_label(format!("Inspect {}", pod.name))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let Some(active) = this
                                            .store
                                            .active_mut()
                                            .filter(|entry| entry.id == session)
                                        else {
                                            return;
                                        };
                                        let Some(turn) = active.turns.get_mut(turn_index) else {
                                            return;
                                        };
                                        let Some(Report::Deployment(evidence)) =
                                            turn.reports.get(report_index).map(AsRef::as_ref)
                                        else {
                                            return;
                                        };
                                        if evidence.pods.items.iter().any(|pod| pod.uid == uid) {
                                            turn.selected_live_pod =
                                                Some((report_index, uid.clone()));
                                            cx.notify();
                                        }
                                    }))
                            },
                        }
                        .render(layout, cx),
                    );
                    if let Some(pod) = evidence
                        .pods
                        .items
                        .iter()
                        .find(|pod| Some(pod.uid.as_str()) == current)
                    {
                        content = content.child(technical(
                            format!(
                                "{} · {} · {} restarts",
                                pod.name,
                                ui::infrastructure::pod_status(pod),
                                pod.restarts
                            ),
                            cx,
                        ));
                    }
                }
                content = content.child(caption("Events", cx));
                match &evidence.events {
                    Ok(page) => {
                        content = content
                            .when(page.partial, |view| {
                                view.child(caption("Showing a partial event page.", cx))
                            })
                            .when(page.items.is_empty(), |view| {
                                view.child(caption("No matching events in this read.", cx))
                            })
                            .children(page.items.iter().map(|event| {
                                v_flex()
                                    .gap_1()
                                    .child(technical(
                                        format!("{} · {}", event.object, event.reason),
                                        cx,
                                    ))
                                    .child(caption(event.message.clone(), cx))
                            }));
                    }
                    Err(error) => content = content.child(caption(error.to_string(), cx)),
                }
                content.into_any_element()
            }
            Report::Pod(evidence) => v_flex()
                .gap_1()
                .child(technical(evidence.pod.name.clone(), cx))
                .child(caption(
                    format!(
                        "{} · {} restarts",
                        ui::infrastructure::pod_status(&evidence.pod),
                        evidence.pod.restarts
                    ),
                    cx,
                ))
                .into_any_element(),
            Report::DeploymentCount { complete, .. } => caption(
                if *complete {
                    "Counted all Deployments in this namespace."
                } else {
                    "The list exceeded the read limit. The count is a lower bound."
                },
                cx,
            )
            .into_any_element(),
            Report::Logs {
                name,
                sample_lines,
                signals,
                ..
            } => v_flex()
                .gap_1()
                .child(technical(name.clone(), cx))
                .child(caption(
                    format!("Log signals from {sample_lines} recent lines"),
                    cx,
                ))
                .when(signals.is_empty(), |view| {
                    view.child(caption("No recognized patterns in this sample.", cx))
                })
                .children(signals.iter().map(|(name, count)| {
                    h_flex()
                        .gap_2()
                        .child(caption(name.replace('_', " "), cx))
                        .child(technical(count.to_string(), cx))
                }))
                .into_any_element(),
            Report::Unavailable { name, error, .. } => v_flex()
                .gap_1()
                .child(technical(name.clone(), cx))
                .child(caption(error.to_string(), cx))
                .into_any_element(),
        };
        row.child(body)
    }
}
