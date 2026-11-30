//! Native, session-local Kubernetes connection and evidence review.
use crate::context::{ContextRef, LiveCatalog, LiveKind};
use crate::ui::{self, caption, technical};
use gpui_kit::{
    assets::IconName as Glyph,
    component::{
        ActiveTheme, Disableable, IndexPath, Selectable, Sizable,
        button::{Button, ButtonVariants},
        h_flex,
        input::{Input, InputEvent, InputState},
        label::Label,
        scroll::ScrollableElement,
        select::{Select, SelectEvent, SelectState},
        spinner::Spinner,
        table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow},
        v_flex,
    },
    prelude::*,
    *,
};
use klyro_kubernetes::{
    Cluster, ContextChoice, DeploymentRecord, Error, Evidence, Page, Profile, Scope, background,
};
use std::{future::Future, path::PathBuf, sync::Arc};

pub(super) struct KubernetesPanel {
    config_path: Entity<InputState>,
    context: Entity<SelectState<Vec<SharedString>>>,
    namespace: Entity<InputState>,
    workload_filter: Entity<InputState>,
    contexts: Vec<ContextChoice>,
    profile: Option<Arc<Profile>>,
    connection: Option<Cluster>,
    live_catalog: Option<Arc<LiveCatalog>>,
    workloads: Option<Page<DeploymentRecord>>,
    evidence: Option<Evidence>,
    namespaces: Option<Page<String>>,
    pod: Option<String>,
    log: Option<(String, String)>,
    task: Option<Task<()>>,
    status: Option<SharedString>,
    scroll: ScrollHandle,
    focus: FocusHandle,
}

impl KubernetesPanel {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let config_path = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Default kubeconfig · enter a path to override")
        });
        let context = cx.new(|cx| SelectState::new(Vec::<SharedString>::new(), None, window, cx));
        let namespace = cx.new(|cx| InputState::new(window, cx).placeholder("Namespace"));
        let workload_filter =
            cx.new(|cx| InputState::new(window, cx).placeholder("Filter deployments…"));
        cx.subscribe_in(&workload_filter, window, |_, _, _: &InputEvent, _, cx| {
            cx.notify()
        })
        .detach();
        cx.subscribe_in(&config_path, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::Change) && this.connection.is_none() {
                this.profile = None;
                this.contexts.clear();
                this.status = None;
                this.context
                    .update(cx, |select, cx| select.set_items(Vec::new(), window, cx));
                cx.notify();
            }
        })
        .detach();
        cx.subscribe_in(&context, window, |this, _, event, window, cx| {
            if let SelectEvent::Confirm(Some(name)) = event
                && let Some(choice) = this
                    .contexts
                    .iter()
                    .find(|choice| choice.name == name.as_ref())
            {
                this.namespace.update(cx, |input, cx| {
                    input.set_value(choice.namespace.clone(), window, cx)
                });
            }
        })
        .detach();
        Self {
            config_path,
            context,
            namespace,
            workload_filter,
            contexts: Vec::new(),
            profile: None,
            connection: None,
            live_catalog: None,
            workloads: None,
            evidence: None,
            namespaces: None,
            pod: None,
            log: None,
            task: None,
            status: None,
            scroll: ScrollHandle::new(),
            focus: cx.focus_handle(),
        }
    }

    pub(super) fn focus(&self, window: &mut Window, cx: &mut App) {
        self.focus.focus(window, cx);
    }

    fn read<T: Send + 'static>(
        &mut self,
        label: &'static str,
        job: impl Future<Output = Result<T, Error>> + Send + 'static,
        apply: impl FnOnce(&mut Self, T, &mut Window, &mut Context<Self>) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.status = Some(label.into());
        self.task = Some(cx.spawn_in(window, async move |this, cx| {
            let result = background(job).await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.task = None;
                this.status = None;
                match result {
                    Ok(value) => apply(this, value, window, cx),
                    Err(error) => this.status = Some(error.to_string().into()),
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn load_profile(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let path = PathBuf::from(self.config_path.read(cx).value().trim());
        self.read(
            "Loading contexts…",
            async move {
                let profile = if path.as_os_str().is_empty() {
                    Profile::read_default()?
                } else {
                    Profile::read(&path)?
                };
                let contexts = profile.contexts();
                if contexts.is_empty() {
                    return Err(Error::Scope);
                }
                Ok((Arc::new(profile), contexts))
            },
            |this, (profile, contexts), window, cx| {
                let current = profile
                    .current_context()
                    .and_then(|name| contexts.iter().position(|choice| choice.name == name));
                this.context.update(cx, |select, cx| {
                    select.set_items(
                        contexts
                            .iter()
                            .map(|choice| choice.name.clone().into())
                            .collect(),
                        window,
                        cx,
                    );
                    select.set_selected_index(
                        current.map(|row| IndexPath::default().row(row)),
                        window,
                        cx,
                    );
                });
                let namespace = current.map_or("", |index| contexts[index].namespace.as_str());
                this.namespace.update(cx, |input, cx| {
                    input.set_value(namespace.to_owned(), window, cx)
                });
                this.profile = Some(profile);
                this.contexts = contexts;
            },
            window,
            cx,
        );
    }

    pub(super) fn selected_scope(&self, cx: &App) -> Option<Scope> {
        let context = self.context.read(cx).selected_value()?;
        Some(Scope {
            context: context.to_string(),
            namespace: self.namespace.read(cx).value().trim().to_owned(),
        })
    }

    fn connect(&mut self, remember: bool, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(profile), Some(scope)) = (self.profile.clone(), self.selected_scope(cx)) else {
            self.status = Some("Choose a kubeconfig context first.".into());
            cx.notify();
            return;
        };
        let fingerprint = remember
            .then(|| profile.default_fingerprint(&scope))
            .flatten();
        self.read(
            "Reading deployments…",
            async move {
                let connection = profile.connect(scope).await?;
                let (deployments, catalog) = Self::read_catalog(&connection).await?;
                Ok((connection, deployments, catalog, fingerprint))
            },
            |this, (connection, deployments, catalog, fingerprint), _, cx| {
                if let Some(fingerprint) = fingerprint {
                    crate::prefs::update(cx, |prefs| {
                        prefs.approve_default_context(Some(fingerprint))
                    });
                }
                this.install_connection(connection, deployments, catalog);
            },
            window,
            cx,
        );
    }

    pub(super) fn connect_default(
        &mut self,
        approved: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.read(
            "Connecting to the approved default context…",
            async move {
                let profile = Profile::read_default()?;
                let connection = profile.connect_approved_default(&approved).await?;
                let (deployments, catalog) = Self::read_catalog(&connection).await?;
                Ok((connection, deployments, catalog))
            },
            |this, (connection, deployments, catalog), _, _| {
                this.install_connection(connection, deployments, catalog);
            },
            window,
            cx,
        );
    }

    fn install_connection(
        &mut self,
        connection: Cluster,
        deployments: Page<DeploymentRecord>,
        catalog: Arc<LiveCatalog>,
    ) {
        self.connection = Some(connection);
        self.workloads = Some(deployments);
        self.live_catalog = Some(catalog);
        self.evidence = None;
        self.pod = None;
        self.log = None;
    }

    pub(super) fn connection_status(&self) -> Option<&str> {
        self.status.as_deref()
    }

    pub(super) fn investigation(
        &self,
        prompt: &crate::composer::Prompt,
    ) -> Option<super::investigation::Investigation> {
        let cluster = self.connection.clone()?;
        let catalog = self.live_catalog.as_ref()?;
        let targets = super::investigation::targets(prompt);
        if prompt.kubernetes_scope.as_ref() != Some(cluster.scope())
            || targets.iter().any(|item| !catalog.entries.contains(item))
        {
            return None;
        }
        Some(super::investigation::Investigation::new(
            cluster,
            targets.into_iter().cloned().collect(),
        ))
    }

    pub(super) fn live_catalog(&self) -> Option<Arc<LiveCatalog>> {
        self.live_catalog.clone()
    }

    #[cfg(test)]
    pub(super) fn use_test_live_catalog(
        &mut self,
        catalog: Option<LiveCatalog>,
        cx: &mut Context<Self>,
    ) {
        self.connection = catalog.as_ref().map(|catalog| {
            klyro_kubernetes::Cluster::mock(catalog.scope.clone(), |path| {
                let body = match path {
                    "/apis/apps/v1/namespaces/testing/deployments" => serde_json::json!({
                        "metadata": {}, "items": [
                            {"metadata":{"name":"test-api", "namespace":"testing", "uid":"private-uid"}},
                            {"metadata":{"name":"test-worker", "namespace":"testing", "uid":"worker-uid"}},
                        ]
                    }),
                    "/apis/apps/v1/namespaces/testing/deployments/test-api" => serde_json::json!({
                        "metadata": {"name":"test-api","namespace":"testing","uid":"private-uid","generation":1},
                        "spec": {"replicas":3},
                        "status":{"observedGeneration":1,"readyReplicas":2,"updatedReplicas":3,"availableReplicas":2}
                    }),
                    "/apis/apps/v1/namespaces/testing/replicasets" | "/api/v1/namespaces/testing/pods" =>
                        serde_json::json!({"metadata":{}, "items":[]}),
                    "/api/v1/namespaces/testing/events" => serde_json::json!({"metadata":{}, "items":[{
                        "involvedObject":{"name":"test-api","namespace":"testing","uid":"private-uid"},
                        "reason":"Unhealthy","message":"internal-only test line",
                    }]}),
                    path => panic!("unexpected Kubernetes test path {path}"),
                };
                body.to_string()
            })
        });
        self.live_catalog = catalog.map(Arc::new);
        cx.notify();
    }

    async fn read_catalog(
        cluster: &Cluster,
    ) -> Result<(Page<DeploymentRecord>, Arc<LiveCatalog>), Error> {
        let deployments = cluster.deployments().await?;
        let scope = cluster.scope();
        let mut entries: Vec<_> = deployments
            .items
            .iter()
            .map(|row| ContextRef::kubernetes(scope, &row.uid, &row.name, LiveKind::Deployment))
            .collect();
        let pods = cluster.pod_identities().await;
        let pods_unavailable = pods.is_err();
        let mut partial = deployments.partial;
        if let Ok(pods) = pods {
            partial |= pods.partial;
            entries.extend(
                pods.items
                    .iter()
                    .map(|row| ContextRef::kubernetes(scope, &row.uid, &row.name, LiveKind::Pod)),
            );
        }
        let catalog = Arc::new(LiveCatalog {
            scope: scope.clone(),
            entries,
            partial,
            pods_unavailable,
        });
        Ok((deployments, catalog))
    }

    pub(super) fn scope(&self) -> Option<&Scope> {
        self.connection.as_ref().map(Cluster::scope)
    }

    fn disconnect(&mut self, cx: &mut Context<Self>) {
        self.task = None;
        self.connection = None;
        self.live_catalog = None;
        self.workloads = None;
        self.evidence = None;
        self.namespaces = None;
        self.pod = None;
        self.log = None;
        self.status = None;
        cx.notify();
    }

    fn inspect(&mut self, name: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(connection) = self.connection.clone() else {
            return;
        };
        let previous_uid = self.evidence.as_ref().map(|e| e.deployment.uid.clone());
        self.log = None;
        self.read(
            "Reading rollout evidence…",
            async move { connection.inspect(&name).await },
            move |this, value, _, _| {
                if previous_uid.as_ref() != Some(&value.deployment.uid)
                    || !value
                        .pods
                        .items
                        .iter()
                        .any(|pod| Some(pod.uid.as_str()) == this.pod.as_deref())
                {
                    this.pod = None;
                }
                this.evidence = Some(value);
            },
            window,
            cx,
        );
    }

    fn watch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(connection), Some(evidence)) = (self.connection.clone(), &self.evidence) else {
            return;
        };
        let deployment = evidence.deployment.clone();
        self.read(
            "Watching this rollout for 12 seconds…",
            async move {
                let changed = connection.wait_for_change(&deployment).await?;
                if changed {
                    Ok(Some(connection.inspect(&deployment.name).await?))
                } else {
                    Ok(None)
                }
            },
            |this, evidence, _, _| {
                if let Some(evidence) = evidence {
                    this.evidence = Some(evidence);
                    this.pod = None;
                    this.log = None;
                } else {
                    this.status = Some("No rollout change during the watch.".into());
                }
            },
            window,
            cx,
        );
    }

    fn read_log(&mut self, container: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(connection) = self.connection.clone() else {
            return;
        };
        let Some(pod) = self.selected_pod().cloned() else {
            return;
        };
        let label = format!("{} / {container}", pod.name);
        let selected = pod.uid.clone();
        self.log = None;
        self.read(
            "Reading recent pod logs…",
            async move { connection.pod_log(&pod, &container).await },
            move |this, text, _, _| {
                if this.pod.as_deref() == Some(&selected) {
                    this.log = Some((label, text));
                }
            },
            window,
            cx,
        );
    }

    fn selected_pod(&self) -> Option<&klyro_kubernetes::PodRecord> {
        let uid = self.pod.as_deref()?;
        self.evidence
            .as_ref()?
            .pods
            .items
            .iter()
            .find(|pod| pod.uid == uid)
    }

    fn setup(&self, cx: &Context<Self>) -> impl IntoElement {
        let busy = self.task.is_some();
        let default_selected = self.config_path.read(cx).value().trim().is_empty()
            && self
                .selected_scope(cx)
                .as_ref()
                .zip(self.profile.as_ref())
                .is_some_and(|(scope, profile)| profile.default_scope().as_ref() == Some(scope));

        v_flex()
            .gap_2()
            .child(caption(
                "Load your current Kubernetes context, or enter a different kubeconfig path.",
                cx,
            ))
            .child(
                h_flex()
                    .gap_2()
                    .debug_selector(|| "kubernetes-config-row".into())
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .debug_selector(|| "kubeconfig-path".into())
                            .child(
                                Input::new(&self.config_path)
                                    .small()
                                    .disabled(busy)
                                    .aria_label("Kubeconfig path"),
                            ),
                    )
                    .child(
                        Button::new("load-kubernetes-contexts")
                            .small()
                            .debug_selector(|| "load-kubernetes-contexts".into())
                            .label(if self.config_path.read(cx).value().trim().is_empty() {
                                "Use current context"
                            } else {
                                "Load contexts"
                            })
                            .disabled(busy)
                            .on_click(
                                cx.listener(|this, _, window, cx| this.load_profile(window, cx)),
                            ),
                    ),
            )
            .when(self.profile.is_some(), |form| {
                form.child(
                    h_flex()
                        .gap_2()
                        .flex_wrap()
                        .child(
                            Select::new(&self.context)
                                .small()
                                .w(px(185.))
                                .disabled(busy)
                                .placeholder("Choose a context")
                                .accessibility_label("Kubernetes context"),
                        )
                        .child(
                            div().w(px(150.)).child(
                                Input::new(&self.namespace)
                                    .small()
                                    .disabled(busy)
                                    .aria_label("Kubernetes namespace"),
                            ),
                        )
                        .child(
                            Button::new("connect-kubernetes")
                                .small()
                                .primary()
                                .label("Connect read-only")
                                .disabled(busy)
                                .on_click(
                                    cx.listener(|this, _, window, cx| this.connect(false, window, cx)),
                                ),
                        )
                        .when(default_selected, |row| {
                            row.child(Button::new("remember-kubernetes-current-context")
                                .small().label("Connect and use for new sessions").disabled(busy)
                                .tooltip("Automatically connect to this default context and namespace in new sessions")
                                .on_click(cx.listener(|this, _, window, cx| this.connect(true, window, cx))))
                        }),
                )
            })
    }

    fn cluster_view(&self, cluster: &Cluster, cx: &Context<Self>) -> impl IntoElement {
        let busy = self.task.is_some();
        let scope = cluster.scope();
        let mut content = v_flex()
            .gap_3()
            .child(
                h_flex()
                    .gap_2()
                    .flex_wrap()
                    .child(technical(
                        format!("{} / {}", scope.context, scope.namespace),
                        cx,
                    ))
                    .child(caption("Live · Read-only · Local evidence", cx)),
            )
            .child(
                h_flex()
                    .gap_1()
                    .flex_wrap()
                    .child(
                        Button::new("disconnect-kubernetes")
                            .small()
                            .label("Disconnect")
                            .on_click(cx.listener(|this, _, _, cx| this.disconnect(cx))),
                    )
                    .child(
                        Button::new("list-kubernetes-namespaces")
                            .small()
                            .ghost()
                            .label("List namespaces")
                            .disabled(busy)
                            .on_click(cx.listener(|this, _, window, cx| {
                                if let Some(connection) = this.connection.clone() {
                                    this.read(
                                        "Reading namespaces…",
                                        async move { connection.namespaces().await },
                                        |this, namespaces, _, _| this.namespaces = Some(namespaces),
                                        window,
                                        cx,
                                    );
                                }
                            })),
                    )
                    .child(
                        Button::new("refresh-kubernetes-deployments")
                            .small()
                            .ghost()
                            .label("Refresh resources")
                            .disabled(busy)
                            .on_click(cx.listener(|this, _, window, cx| {
                                if let Some(connection) = this.connection.clone() {
                                    this.read(
                                        "Reading deployments…",
                                        async move { Self::read_catalog(&connection).await },
                                        |this, (workloads, catalog), _, _| {
                                            this.workloads = Some(workloads);
                                            this.live_catalog = Some(catalog);
                                        },
                                        window,
                                        cx,
                                    );
                                }
                            })),
                    ),
            );
        if let Some(namespaces) = &self.namespaces {
            let names = if namespaces.items.is_empty() {
                "No namespaces returned".to_owned()
            } else {
                namespaces.items.join(", ")
            };
            content = content.child(caption(names, cx));
            if namespaces.partial {
                content = content.child(caption("Showing the first page of namespaces.", cx));
            }
        }
        if let Some(workloads) = &self.workloads {
            let query = self
                .workload_filter
                .read(cx)
                .value()
                .trim()
                .to_ascii_lowercase();
            let matches: Vec<_> = workloads
                .items
                .iter()
                .filter(|item| {
                    item.name.contains(&query)
                        || item.rollout_state().to_ascii_lowercase().contains(&query)
                })
                .collect();
            content = content
                .child(caption("Deployments", cx))
                .child(
                    Input::new(&self.workload_filter)
                        .small()
                        .aria_label("Filter deployments"),
                )
                .when(workloads.partial, |view| {
                    view.child(caption("Showing the first page of deployments.", cx))
                })
                .when(matches.is_empty(), |view| {
                    view.child(caption(
                        if workloads.items.is_empty() {
                            format!("No deployments returned in {}.", scope.namespace)
                        } else {
                            format!("No deployments match “{query}”.")
                        },
                        cx,
                    ))
                });
            if !matches.is_empty() {
                let rows = matches.into_iter().map(|item| {
                    let name = item.name.clone();
                    TableRow::new()
                        .id(SharedString::from(item.uid.clone()))
                        .child(
                            TableCell::new().col_span(2).child(
                                Button::new(SharedString::from(name.clone()))
                                    .small()
                                    .ghost()
                                    .disabled(busy)
                                    .selected(
                                        self.evidence
                                            .as_ref()
                                            .is_some_and(|e| e.deployment.uid == item.uid),
                                    )
                                    .accessibility_label(format!("Inspect {}", item.name))
                                    .child(technical(item.name.clone(), cx).truncate())
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.inspect(name.clone(), window, cx)
                                    })),
                            ),
                        )
                        .child(TableCell::new().text_right().child(caption(
                            item.ready.map_or("—".into(), |n| n.to_string())
                                + " / "
                                + &item.desired.to_string(),
                            cx,
                        )))
                        .child(TableCell::new().child(caption(item.rollout_state().to_owned(), cx)))
                });
                content = content.child(
                    div()
                        .id("cluster-workloads")
                        .max_h(px(186.))
                        .overflow_y_scroll()
                        .child(
                            Table::new()
                                .small()
                                .w_full()
                                .accessibility_label("Deployments in the selected namespace")
                                .child(
                                    TableHeader::new().child(
                                        TableRow::new()
                                            .child(
                                                TableHead::new()
                                                    .col_span(2)
                                                    .child(caption("Deployment", cx)),
                                            )
                                            .child(
                                                TableHead::new()
                                                    .text_right()
                                                    .child(caption("Ready", cx)),
                                            )
                                            .child(TableHead::new().child(caption("Rollout", cx))),
                                    ),
                                )
                                .child(TableBody::new().children(rows)),
                        ),
                );
            }
        }
        if let Some(evidence) = &self.evidence {
            content = content.child(self.evidence_view(evidence, cx));
        }
        content
    }

    pub(super) fn preview(&mut self, cx: &mut Context<Self>) {
        self.evidence = Some(crate::fixtures::kubernetes_rollout());
        self.pod = None;
        self.log = None;
        cx.notify();
    }

    fn evidence_view(&self, evidence: &Evidence, cx: &Context<Self>) -> impl IntoElement {
        let live = self.connection.is_some();
        let source = if live {
            let time =
                chrono::DateTime::<chrono::Local>::from(evidence.observed).format("%H:%M:%S %Z");
            format!("Read at {time}")
        } else {
            format!(
                "Recorded sample · {} / {}",
                evidence.scope.context, evidence.scope.namespace
            )
        };
        let mut details = v_flex()
            .gap_2()
            .pt_3()
            .border_t_1()
            .border_color(cx.theme().border)
            .child(
                h_flex()
                    .justify_between()
                    .gap_2()
                    .flex_wrap()
                    .child(caption(source, cx))
                    .when(live, |row| {
                        row.child(
                            Button::new("watch-rollout")
                                .small()
                                .label("Watch rollout")
                                .disabled(self.task.is_some())
                                .on_click(
                                    cx.listener(|this, _, window, cx| this.watch(window, cx)),
                                ),
                        )
                    }),
            )
            .child(self.infrastructure(evidence, cx));
        if let Some(pod) = self.selected_pod() {
            details = details.child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .debug_selector(|| "cluster-selected-pod".into())
                            .child(technical(pod.name.clone(), cx)),
                    )
                    .child(caption(
                        format!(
                            "{} · {} restarts",
                            pod.reason.as_deref().unwrap_or(&pod.phase),
                            pod.restarts
                        ),
                        cx,
                    ))
                    .child(h_flex().gap_1().flex_wrap().children(
                        pod.containers.iter().filter(|_| live).map(|container| {
                            let name = container.clone();
                            Button::new(SharedString::from(format!("logs-{container}")))
                                .small()
                                .ghost()
                                .label(format!("Logs · {container}"))
                                .disabled(self.task.is_some())
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.read_log(name.clone(), window, cx)
                                }))
                        }),
                    )),
            );
        }
        if let Some((name, body)) = &self.log {
            details = details
                .child(caption(format!("Recent logs · {name}"), cx))
                .child(technical(
                    if body.is_empty() {
                        "No log lines returned".to_owned()
                    } else {
                        body.clone()
                    },
                    cx,
                ));
        }
        details = details.child(caption("Events", cx));
        match &evidence.events {
            Ok(events) => {
                details = details
                    .when(events.partial, |view| {
                        view.child(caption("Events are limited to the first page.", cx))
                    })
                    .when(events.items.is_empty(), |view| {
                        view.child(caption("No matching events in this read.", cx))
                    })
                    .children(events.items.iter().map(|event| {
                        v_flex()
                            .gap_1()
                            .child(technical(
                                format!("{} · {}", event.reason, event.object),
                                cx,
                            ))
                            .child(caption(event.message.clone(), cx))
                    }));
            }
            Err(error) => details = details.child(caption(error.to_string(), cx)),
        }
        details
    }

    fn infrastructure(&self, evidence: &Evidence, cx: &Context<Self>) -> AnyElement {
        static LAYOUT: std::sync::OnceLock<Result<klyro_genui::Surface, klyro_genui::Rejection>> =
            std::sync::OnceLock::new();
        let Ok(surface) = LAYOUT.get_or_init(klyro_genui::Surface::deployment_overview) else {
            return caption("Deployment views could not be loaded.", cx).into_any_element();
        };
        ui::infrastructure::DeploymentView {
            evidence,
            selected_pod: self.pod.as_deref(),
            select_pod: &|pod| {
                let uid = pod.uid.clone();
                let deployment = evidence.deployment.uid.clone();
                let observed = evidence.observed;
                Button::new(SharedString::from(uid.clone()))
                    .accessibility_label(format!(
                        "Inspect {} · {}",
                        pod.name,
                        ui::infrastructure::pod_status(pod)
                    ))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.evidence.as_ref().is_some_and(|e| {
                            e.deployment.uid == deployment
                                && e.observed == observed
                                && e.pods.items.iter().any(|pod| pod.uid == uid)
                        }) {
                            this.pod = Some(uid.clone());
                            this.log = None;
                            cx.notify();
                        }
                    }))
            },
        }
        .render(surface, cx)
    }
}

impl Render for KubernetesPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = v_flex()
            .id("kubernetes-panel")
            .gap_3()
            .w_full()
            .max_w(px(ui::CONVERSATION_WIDTH))
            .child(
                h_flex()
                    .justify_between()
                    .gap_2()
                    .flex_wrap()
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                Label::new("Kubernetes evidence")
                                    .text_size(px(ui::RESULT_SIZE))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .when(self.task.is_some(), |row| {
                                row.child(Spinner::new().small()).child(
                                    Button::new("cancel-kubernetes-read")
                                        .small()
                                        .ghost()
                                        .icon(Glyph::Square)
                                        .accessibility_label("Stop Kubernetes read")
                                        .tooltip("Stop Kubernetes read")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.task = None;
                                            this.status = Some("Read cancelled.".into());
                                            cx.notify();
                                        })),
                                )
                            }),
                    )
                    .when(self.connection.is_none(), |row| {
                        row.child(if self.evidence.is_some() {
                            Button::new("leave-rollout-preview")
                                .small()
                                .ghost()
                                .icon(Glyph::ArrowLeft)
                                .label("Back to connection")
                                .on_click(cx.listener(|this, _, _, cx| this.disconnect(cx)))
                        } else {
                            Button::new("preview-kubernetes-sample")
                                .small()
                                .ghost()
                                .label("Preview recorded rollout")
                                .debug_selector(|| "preview-kubernetes-sample".into())
                                .disabled(self.task.is_some())
                                .on_click(cx.listener(|this, _, _, cx| this.preview(cx)))
                        })
                    }),
            )
            .children(
                self.status
                    .iter()
                    .map(|message| caption(message.clone(), cx)),
            )
            .child(match (&self.connection, &self.evidence) {
                (Some(cluster), _) => self.cluster_view(cluster, cx).into_any_element(),
                (None, Some(evidence)) => self.evidence_view(evidence, cx).into_any_element(),
                (None, None) => self.setup(cx).into_any_element(),
            });
        div()
            .size_full()
            .relative()
            .child(
                div()
                    .id("kubernetes-evidence-scroll")
                    .track_focus(&self.focus)
                    .size_full()
                    .track_scroll(&self.scroll)
                    .overflow_y_scroll()
                    .child(
                        v_flex()
                            .w_full()
                            .items_center()
                            .px_6()
                            .py_6()
                            .child(content),
                    ),
            )
            .vertical_scrollbar(&self.scroll)
    }
}
