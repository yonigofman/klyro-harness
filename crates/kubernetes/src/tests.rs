use super::*;
use http::Response;
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, Ordering};

fn deployment() -> Value {
    json!({"metadata":{"name":"checkout", "uid":"dep", "namespace":"staging",
                       "generation":2, "resourceVersion":"123"},
           "spec":{"replicas":3},
           "status":{"observedGeneration":2, "readyReplicas":2, "updatedReplicas":3,"availableReplicas":2}})
}

fn meta(name: &str, uid: &str, kind: &str, owner: &str) -> Value {
    json!({"name":name,"uid":uid,"namespace":"staging", "ownerReferences":[
        {"apiVersion":"apps/v1","kind":kind,"name":"owner","uid":owner,"controller":true}
    ]})
}

fn pod(name: &str, owner: &str) -> Value {
    json!({"metadata":meta(name, name, "ReplicaSet", owner),
           "spec":{"containers":[{"name":"api"}]},
           "status":{"phase":"Running","conditions":[{"type":"Ready","status":"False"}],
                     "containerStatuses":[{"name":"api","ready":false,"restartCount":1,
                          "image":"example","imageID":"sha256:demo",
                          "state":{"waiting":{"reason":"CrashLoopBackOff"}}}]}})
}

fn list(items: Vec<Value>, partial: bool) -> Value {
    json!({"metadata":{"continue":partial.then_some("more")},"items":items})
}

fn scope() -> Scope {
    Scope {
        context: "mock".into(),
        namespace: "staging".into(),
    }
}

fn mock(handler: impl Fn(&str) -> (StatusCode, String) + Send + Sync + 'static) -> Cluster {
    let handler = Arc::new(handler);
    let service = tower::service_fn(move |request: http::Request<Body>| {
        assert_eq!(request.method(), http::Method::GET);
        let handler = handler.clone();
        async move {
            let (status, body) = handler(request.uri().path_and_query().unwrap().as_str());
            Ok::<_, std::io::Error>(
                Response::builder()
                    .status(status)
                    .body(Body::from(body.into_bytes()))
                    .unwrap(),
            )
        }
    });
    Cluster {
        scope: scope(),
        client: Client::new(service, "default"),
        rate: Arc::default(),
    }
}

#[test]
fn namespace_reads_project_owner_uid_edges_and_bound_logs() {
    futures_for_test(async {
        let cluster = mock(|path| {
            let value = match path {
                "/api/v1/namespaces?limit=60" => {
                    list(vec![json!({"metadata":{"name":"staging"}})], false)
                }
                "/apis/apps/v1/namespaces/staging/deployments?limit=60" => {
                    list(vec![deployment()], false)
                }
                "/apis/apps/v1/namespaces/staging/deployments/checkout" => deployment(),
                "/apis/apps/v1/namespaces/staging/replicasets?limit=60" => list(
                    vec![
                        json!({"metadata":meta("checkout-a", "set", "Deployment", "dep")}),
                        json!({"metadata":meta("lookalike", "other", "Deployment", "foreign")}),
                    ],
                    true,
                ),
                "/api/v1/namespaces/staging/pods?limit=60" => list(
                    vec![pod("checkout-a-1", "set"), pod("checkout-a-2", "other")],
                    false,
                ),
                "/api/v1/namespaces/staging/events?limit=60" => list(
                    vec![json!({
                        "involvedObject":{"uid":"checkout-a-1", "namespace":"staging", "name":"checkout-a-1"},
                        "reason":"BackOff","message":"password=mock-test-marker"
                    })],
                    false,
                ),
                "/api/v1/namespaces/staging/pods/checkout-a-1" => pod("checkout-a-1", "set"),
                "/api/v1/namespaces/staging/pods/checkout-a-1/log?container=api&tailLines=40&limitBytes=12288&timestamps=true" =>
                {
                    return (
                        StatusCode::OK,
                        "Retrying\nauthorization: bearer mock-test-marker\n".into(),
                    );
                }
                _ => panic!("unexpected API request {path}"),
            };
            (StatusCode::OK, value.to_string())
        });
        assert_eq!(cluster.namespaces().await.unwrap().items, ["staging"]);
        assert_eq!(cluster.deployments().await.unwrap().items.len(), 1);
        let pods = cluster.pod_identities().await.unwrap();
        assert_eq!(
            pods.items
                .iter()
                .map(|row| row.name.as_str())
                .collect::<Vec<_>>(),
            ["checkout-a-1", "checkout-a-2"]
        );
        assert_eq!(
            cluster
                .inspect_attached_deployment("checkout", "replaced")
                .await
                .unwrap_err(),
            Error::Missing
        );
        assert_eq!(
            cluster
                .inspect_attached_pod("checkout-a-1", "replaced")
                .await
                .unwrap_err(),
            Error::Missing
        );
        let evidence = cluster
            .inspect_attached_deployment("checkout", "dep")
            .await
            .unwrap();
        assert_eq!(evidence.scope, scope());
        assert_eq!(evidence.deployment.ready, Some(2));
        assert_eq!(evidence.sets.items.len(), 1);
        assert!(evidence.pods.partial);
        assert_eq!(evidence.pods.items.len(), 1);
        let pod = &evidence.pods.items[0];
        assert_eq!(pod.reason.as_deref(), Some("CrashLoopBackOff"));
        assert_eq!(evidence.events.unwrap().items[0].message, "[redacted]");
        assert_eq!(
            cluster.pod_log(pod, "api").await.unwrap(),
            "Retrying\n[redacted]"
        );
        assert_eq!(
            cluster.pod_log(pod, "../api").await.unwrap_err(),
            Error::Scope
        );
        assert_eq!(
            cluster.inspect("../checkout").await.unwrap_err(),
            Error::Scope
        );
    });
}

#[test]
fn oversized_denied_and_missing_reads_are_distinct() {
    futures_for_test(async {
        for (status, size, expected) in [
            (StatusCode::FORBIDDEN, 1, Error::Forbidden),
            (StatusCode::NOT_FOUND, 1, Error::Missing),
            (StatusCode::OK, BODY_LIMIT + 1, Error::Limit),
        ] {
            let cluster = mock(move |_| (status, "x".repeat(size)));
            assert_eq!(cluster.deployments().await.unwrap_err(), expected);
        }
    });
}

#[test]
fn watch_is_scoped_and_can_be_cancelled_in_flight() {
    futures_for_test(async {
        let observed = Arc::new(AtomicBool::new(false));
        let seen = observed.clone();
        let service = tower::service_fn(move |request: http::Request<Body>| {
            let seen = seen.clone();
            async move {
                let path = request.uri().path_and_query().unwrap().as_str();
                assert_eq!(request.method(), http::Method::GET);
                if path.contains('?') {
                    assert_eq!(
                        path,
                        "/apis/apps/v1/namespaces/staging/deployments?watch=true&fieldSelector=metadata.name%3Dcheckout&resourceVersion=123&timeoutSeconds=12"
                    );
                    seen.store(true, Ordering::Release);
                    std::future::pending::<()>().await;
                }
                assert_eq!(
                    path,
                    "/apis/apps/v1/namespaces/staging/deployments/checkout"
                );
                Ok::<_, std::io::Error>(Response::new(Body::from(
                    deployment().to_string().into_bytes(),
                )))
            }
        });
        let cluster = Cluster {
            scope: scope(),
            client: Client::new(service, "default"),
            rate: Arc::default(),
        };
        let record = cluster
            .deployment(serde_json::from_value(deployment()).unwrap())
            .unwrap();
        assert!(
            tokio::time::timeout(Duration::from_millis(450), cluster.wait_for_change(&record))
                .await
                .is_err()
        );
        assert!(observed.load(Ordering::Acquire));
    });
}

#[test]
fn watch_reports_a_matching_change_after_a_bookmark() {
    futures_for_test(async {
        let cluster = mock(|path| {
            assert!(path.contains("resourceVersion=123"));
            let bookmark =
                json!({"type":"BOOKMARK", "object":{"metadata":{"resourceVersion":"124"}}});
            let change = json!({"type":"MODIFIED", "object":deployment()});
            (StatusCode::OK, format!("{bookmark}\n{change}\n"))
        });
        let record = cluster
            .deployment(serde_json::from_value(deployment()).unwrap())
            .unwrap();
        assert!(cluster.wait_for_change(&record).await.unwrap());
    });
}

#[test]
fn config_load_lists_contexts_and_blocks_exec_credentials() {
    futures_for_test(async {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config");
        std::fs::write(
            &path,
            r#"
apiVersion: v1
kind: Config
current-context: local
clusters:
- name: test
  cluster:
    server: https://localhost:6443
contexts:
- name: local
  context:
    cluster: test
    namespace: staging
    user: plugin
users:
- name: plugin
  user:
    exec:
      apiVersion: client.authentication.k8s.io/v1
      command: must-not-run
      interactiveMode: Never
"#,
        )
        .unwrap();
        let profile = Profile::read(&path).unwrap();
        assert_eq!(profile.contexts()[0].namespace, "staging");
        let error = profile
            .connect(Scope {
                context: "local".into(),
                namespace: "staging".into(),
            })
            .await
            .err();
        assert_eq!(error, Some(Error::Authentication));
    });
}

#[test]
fn kubeconfig_list_keeps_first_current_context_and_duplicate_names() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("first.yml");
    let second = dir.path().join("second.yml");
    let config = |current, namespace| {
        format!(
            "apiVersion: v1\nkind: Config\ncurrent-context: {current}\ncontexts:\n- name: shared\n  context: {{cluster: example, namespace: {namespace}}}\n- name: {current}\n  context: {{cluster: example, namespace: {namespace}}}\n"
        )
    };
    std::fs::write(&first, config("first-context", "first-zone")).unwrap();
    std::fs::write(&second, config("second-context", "second-zone")).unwrap();
    let profile = Profile::read_config_paths(&[dir.path().join("missing"), first, second]).unwrap();
    assert_eq!(profile.current_context(), Some("first-context"));
    let contexts = profile.contexts();
    assert_eq!(contexts.len(), 3);
    assert_eq!(
        contexts
            .iter()
            .find(|c| c.name == "shared")
            .unwrap()
            .namespace,
        "first-zone"
    );
}

#[test]
fn automatic_connection_pins_the_current_endpoint_and_namespace() {
    let config = |host, namespace| {
        Profile(Kubeconfig::from_yaml(&format!(
        "current-context: current\nclusters:\n- name: cluster\n  cluster: {{server: https://{host}}}\ncontexts:\n- name: current\n  context: {{cluster: cluster, namespace: {namespace}, user: local}}\nusers:\n- name: local\n  user: {{token: test-credential}}\n"
    )).unwrap())
    };
    let intended = config("chosen.invalid", "staging");
    let scope = intended.default_scope().unwrap();
    let approved = intended.default_fingerprint(&scope).unwrap();
    assert_eq!(approved.len(), 64);
    assert_eq!(intended.approved_scope(&approved), Ok(scope));
    for changed in [
        config("different.invalid", "staging"),
        config("chosen.invalid", "other"),
    ] {
        assert_eq!(
            changed.approved_scope(&approved),
            Err(Error::DefaultChanged)
        );
    }
}

#[test]
fn deployment_inventory_counts_across_continuations_and_marks_a_bounded_total() {
    futures_for_test(async {
        let cluster =
            mock(|path| {
                assert!(path.starts_with("/apis/apps/v1/namespaces/staging/deployments?"));
                assert!(path.contains("limit=60"));
                if path.contains("continue=next%2B%2F%3D") {
                    (StatusCode::OK, list(vec![
                    json!({"metadata":{"name":"two","namespace":"staging","uid":"second"}}),
                ], false).to_string())
                } else {
                    (
                        StatusCode::OK,
                        json!({"metadata":{"continue":"next+/="},"items":[
                            {"metadata":{"name":"one","namespace":"staging","uid":"first"}}
                        ]})
                        .to_string(),
                    )
                }
            });
        assert_eq!(cluster.count_deployments().await.unwrap(), (2, true));

        let requests = std::sync::atomic::AtomicUsize::new(0);
        let cluster = mock(move |_| {
            let page = requests.fetch_add(1, Ordering::Relaxed);
            (StatusCode::OK, json!({"metadata":{"continue":format!("page-{page}")},"items":[
                {"metadata":{"name":format!("item-{page}"),"namespace":"staging","uid":format!("id-{page}")}}
            ]}).to_string())
        });
        assert_eq!(
            cluster.count_deployments().await.unwrap(),
            (COUNT_PAGES, false)
        );
    });
}

fn futures_for_test(test: impl Future<Output = ()>) {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(test);
}

#[test]
#[ignore = "explicit local Docker Desktop read-only smoke test"]
fn local_docker_desktop_deployment_count() {
    futures_for_test(async {
        let namespace = std::env::var("KLYRO_SMOKE_NAMESPACE").expect("set KLYRO_SMOKE_NAMESPACE");
        let profile = Profile::read_default().expect("read the default kubeconfig");
        let context = profile
            .0
            .contexts
            .iter()
            .find(|entry| entry.name == "docker-desktop")
            .and_then(|entry| entry.context.as_ref())
            .expect("Docker Desktop context");
        let server = profile
            .0
            .clusters
            .iter()
            .find(|entry| entry.name == context.cluster)
            .and_then(|entry| entry.cluster.as_ref())
            .and_then(|cluster| cluster.server.as_ref())
            .and_then(|server| server.parse::<Uri>().ok())
            .expect("Docker Desktop endpoint");
        assert!(matches!(
            server.host(),
            Some("kubernetes.docker.internal" | "localhost" | "127.0.0.1" | "[::1]")
        ));
        let scope = Scope {
            context: "docker-desktop".into(),
            namespace,
        };
        let client = profile
            .connect(scope)
            .await
            .expect("construct the scoped client");
        let (count, complete) = client
            .count_deployments()
            .await
            .expect("count Deployment metadata");
        assert!(complete, "the live smoke should return a complete count");
        println!("Live Deployment count: {count}");
    });
}
