//! Recorded examples for the offline workspace and explicitly attached sample context.
use crate::context::{ContextKind, ContextMention, ContextRef};
use crate::conversation::ToolCall;
use crate::sessions::{Replica, Session, SessionIds, Snapshot, State};
use std::time::Duration;

/// The sessions a local workspace opens with: one readable snapshot from today
/// and one failed read from yesterday, so the sidebar shows real grouping.
pub fn sessions(ids: &mut SessionIds) -> Vec<Session> {
    SAMPLES
        .iter()
        .zip([State::Ready, State::Failed])
        .zip([Duration::ZERO, Duration::from_secs(26 * 60 * 60)])
        .map(|((snapshot, state), age)| {
            Session::from_snapshot(ids.allocate(), snapshot, state, age)
        })
        .collect()
}

/// Skills the composer can attach with `/`, and what each one does.
pub const SKILLS: &[(&str, &str)] = &[
    (
        "rollout-review",
        "Compare a rollout against its recorded events",
    ),
    (
        "probe-analysis",
        "Explain a failing readiness or liveness probe",
    ),
    (
        "summarize",
        "Insert a short summary request into the prompt",
    ),
];

/// Recorded investigations the local shell can open.
pub const SAMPLES: &[Snapshot] = &[
    Snapshot {
        title: "Checkout rollout",
        resource_id: "sample:deploy:staging:checkout-api",
        workload: "checkout-api",
        question: "Why is the checkout rollout stalled?",
        answer: "Two of three replicas are ready. The new replica, `checkout-api-9db2`, is running, but its readiness probe returns **HTTP 503**, so the endpoint controller keeps it out of the service.\n\n```\nGET /ready\n503 Service Unavailable\nx-dependency: payments (timeout after 2s)\n```\n\nThe rollout waits for the third replica, so it will stay at two of three until the probe passes.",
        event: "Readiness probe failed",
        detail: "GET /ready returned HTTP 503.",
        pods: &[
            Replica {
                name: "checkout-api-7cf8",
                ready: true,
            },
            Replica {
                name: "checkout-api-86a1",
                ready: true,
            },
            Replica {
                name: "checkout-api-9db2",
                ready: false,
            },
        ],
        tools: &[
            ToolCall {
                name: "deployment.get",
                target: "checkout-api",
                summary: "2 of 3 replicas ready",
                events: false,
                millis: 18,
            },
            ToolCall {
                name: "events.list",
                target: "checkout-api",
                summary: "1 readiness event",
                events: true,
                millis: 24,
            },
        ],
    },
    Snapshot {
        title: "Worker restarts",
        resource_id: "sample:deploy:staging:queue-worker",
        workload: "queue-worker",
        question: "Why is the queue worker restarting?",
        answer: "The worker exits when it reaches its memory limit. The last termination reason in this snapshot is **OOMKilled**, and the replica has not become ready since.\n\n```\nlastState.terminated.reason: OOMKilled\nresources.limits.memory: 256Mi\nworking_set_bytes: 255.6Mi\n```\n\nThe working set sits at the limit before each restart, so the limit is the binding constraint in this snapshot.",
        event: "Container restarted",
        detail: "Previous termination: OOMKilled.",
        pods: &[Replica {
            name: "queue-worker-b15a",
            ready: false,
        }],
        tools: &[
            ToolCall {
                name: "deployment.get",
                target: "queue-worker",
                summary: "0 of 1 replicas ready",
                events: false,
                millis: 21,
            },
            ToolCall {
                name: "pod.describe",
                target: "queue-worker-b15a",
                summary: "Last termination: OOMKilled",
                events: true,
                millis: 33,
            },
        ],
    },
];

/// Attachable references: synthetic resources, files, logs and metrics.
pub static FIXTURES: &[ContextRef] = &[
    ContextRef {
        id: std::borrow::Cow::Borrowed("sample:deploy:staging:checkout-api"),
        name: std::borrow::Cow::Borrowed("checkout-api"),
        kind: ContextKind::Resource,
        resource_type: std::borrow::Cow::Borrowed("Deployment"),
        namespace: std::borrow::Cow::Borrowed("staging"),
        source: std::borrow::Cow::Borrowed("demo-cluster"),
        live: None,
    },
    ContextRef {
        id: std::borrow::Cow::Borrowed("sample:file:rollout"),
        name: std::borrow::Cow::Borrowed("rollout.yaml"),
        kind: ContextKind::File,
        resource_type: std::borrow::Cow::Borrowed("Manifest"),
        namespace: std::borrow::Cow::Borrowed("staging"),
        source: std::borrow::Cow::Borrowed("workspace"),
        live: None,
    },
    ContextRef {
        id: std::borrow::Cow::Borrowed("sample:log:checkout-probes"),
        name: std::borrow::Cow::Borrowed("probe-events.log"),
        kind: ContextKind::Log,
        resource_type: std::borrow::Cow::Borrowed("Event log"),
        namespace: std::borrow::Cow::Borrowed("staging"),
        source: std::borrow::Cow::Borrowed("checkout-api"),
        live: None,
    },
    ContextRef {
        id: std::borrow::Cow::Borrowed("sample:metric:ready-replicas"),
        name: std::borrow::Cow::Borrowed("ready_replicas"),
        kind: ContextKind::Metric,
        resource_type: std::borrow::Cow::Borrowed("Gauge"),
        namespace: std::borrow::Cow::Borrowed("staging"),
        source: std::borrow::Cow::Borrowed("checkout-api"),
        live: None,
    },
    ContextRef {
        id: std::borrow::Cow::Borrowed("sample:deploy:staging:queue-worker"),
        name: std::borrow::Cow::Borrowed("queue-worker"),
        kind: ContextKind::Resource,
        resource_type: std::borrow::Cow::Borrowed("Deployment"),
        namespace: std::borrow::Cow::Borrowed("staging"),
        source: std::borrow::Cow::Borrowed("demo-cluster"),
        live: None,
    },
    ContextRef {
        id: std::borrow::Cow::Borrowed("sample:file:worker-limits"),
        name: std::borrow::Cow::Borrowed("worker-limits.yaml"),
        kind: ContextKind::File,
        resource_type: std::borrow::Cow::Borrowed("Manifest"),
        namespace: std::borrow::Cow::Borrowed("staging"),
        source: std::borrow::Cow::Borrowed("workspace"),
        live: None,
    },
    ContextRef {
        id: std::borrow::Cow::Borrowed("sample:log:previous-worker"),
        name: std::borrow::Cow::Borrowed("previous-container.log"),
        kind: ContextKind::Log,
        resource_type: std::borrow::Cow::Borrowed("Container log"),
        namespace: std::borrow::Cow::Borrowed("staging"),
        source: std::borrow::Cow::Borrowed("queue-worker"),
        live: None,
    },
    ContextRef {
        id: std::borrow::Cow::Borrowed("sample:metric:worker-memory"),
        name: std::borrow::Cow::Borrowed("working_set_bytes"),
        kind: ContextKind::Metric,
        resource_type: std::borrow::Cow::Borrowed("Gauge"),
        namespace: std::borrow::Cow::Borrowed("staging"),
        source: std::borrow::Cow::Borrowed("queue-worker"),
        live: None,
    },
    ContextRef {
        id: std::borrow::Cow::Borrowed("sample:namespace:staging"),
        name: std::borrow::Cow::Borrowed("staging"),
        kind: ContextKind::Resource,
        resource_type: std::borrow::Cow::Borrowed("Namespace"),
        namespace: std::borrow::Cow::Borrowed("cluster-wide"),
        source: std::borrow::Cow::Borrowed("demo-cluster"),
        live: None,
    },
];

/// Resolve only selected catalog entries. Looking up canonical records also
/// bounds the payload and prevents a repeated mention from duplicating evidence.
pub(crate) fn selected_context(mentions: &[ContextMention]) -> Vec<serde_json::Value> {
    FIXTURES
        .iter()
        .filter(|item| mentions.iter().any(|mention| mention.item.id == item.id))
        .map(|item| {
            serde_json::json!({
                "id": item.id,
                "name": item.name,
                "type": item.resource_type,
                "namespace": item.namespace,
                "source": item.source,
                "synthetic": true,
                "observation": sample_observation(item),
            })
        })
        .collect()
}

fn sample_observation(item: &ContextRef) -> Option<serde_json::Value> {
    use serde_json::json;
    let snapshot = SAMPLES
        .iter()
        .find(|s| s.resource_id == item.id || s.workload == item.source)?;
    match item.kind {
        ContextKind::Resource => {
            let (ready, total) = snapshot.readiness();
            let replicas: Vec<_> = snapshot
                .pods
                .iter()
                .map(|pod| json!({"name": pod.name, "ready": pod.ready}))
                .collect();
            Some(
                json!({"ready": ready, "total": total, "replicas": replicas, "event": snapshot.detail}),
            )
        }
        ContextKind::Log => Some(json!({"event": snapshot.event, "detail": snapshot.detail})),
        ContextKind::Metric if item.name == "ready_replicas" => {
            Some(json!({"value": snapshot.readiness().0, "unit": "replicas"}))
        }
        ContextKind::Metric if item.name == "working_set_bytes" => {
            Some(json!({"value": 255.6, "unit": "MiB"}))
        }
        _ => None,
    }
}

/// Offline demo catalog. Production model names and capabilities come from the selected provider.
pub(crate) static DEMO_MODELS: std::sync::LazyLock<Vec<crate::providers::Model>> =
    std::sync::LazyLock::new(|| {
        [
            (
                "Atlas",
                32000,
                &["Low", "Medium", "High"][..],
                Some("Medium"),
            ),
            ("Swift", 8000, &[][..], None),
            ("Meridian", 64000, &["Low", "High"][..], Some("Low")),
        ]
        .into_iter()
        .enumerate()
        .map(
            |(i, (name, capacity, efforts, default))| crate::providers::Model {
                provider: crate::providers::Provider::Demo,
                info: std::sync::Arc::new(klyro_agent::ModelInfo {
                    id: name.into(),
                    model: name.into(),
                    display_name: name.into(),
                    context_window: Some(capacity),
                    efforts: efforts.iter().map(|s| s.to_string()).collect(),
                    default_effort: default.map(str::to_owned),
                    is_default: i == 0,
                }),
            },
        )
        .collect()
    });

/// The recorded checkout example projected into the same evidence contract as Kubernetes.
pub(crate) fn kubernetes_rollout() -> klyro_kubernetes::Evidence {
    use klyro_kubernetes::{
        DeploymentRecord, EventRecord, Evidence, Page, PodRecord, ReplicaSetRecord, Scope,
    };
    let sample = &SAMPLES[0];
    Evidence {
        scope: Scope {
            context: "demo-cluster".into(),
            namespace: "staging".into(),
        },
        observed: std::time::SystemTime::UNIX_EPOCH,
        deployment: DeploymentRecord {
            name: sample.workload.into(),
            uid: "sample-deployment".into(),
            revision: Some("2".into()),
            resource_version: None,
            issue: None,
            desired: 3,
            ready: Some(2),
            available: Some(2),
            updated: Some(1),
        },
        sets: Page {
            partial: false,
            items: vec![
                ReplicaSetRecord {
                    name: "checkout-api-6fc".into(),
                    uid: "sample-previous".into(),
                    revision: Some("1".into()),
                },
                ReplicaSetRecord {
                    name: "checkout-api-7df".into(),
                    uid: "sample-current".into(),
                    revision: Some("2".into()),
                },
            ],
        },
        pods: Page {
            partial: false,
            items: sample
                .pods
                .iter()
                .map(|pod| PodRecord {
                    name: pod.name.into(),
                    uid: pod.name.into(),
                    owner_uid: if pod.ready {
                        "sample-previous"
                    } else {
                        "sample-current"
                    }
                    .into(),
                    ready: Some(pod.ready),
                    phase: "Running".into(),
                    reason: (!pod.ready).then(|| "Readiness probe failed".into()),
                    restarts: 0,
                    containers: vec![],
                })
                .collect(),
        },
        events: Ok(Page {
            partial: false,
            items: vec![EventRecord {
                reason: sample.event.into(),
                message: sample.detail.into(),
                object: sample.pods[2].name.into(),
            }],
        }),
    }
}
