//! Mock data for the local workspace. Nothing here reaches a cluster or a
//! model provider: every value is authored in this file so the native shell
//! can be exercised offline, and every surface that shows it labels it as
//! simulated.
use crate::context::{ContextKind, ContextRef};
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
pub const FIXTURES: &[ContextRef] = &[
    ContextRef {
        id: "sample:deploy:staging:checkout-api",
        name: "checkout-api",
        kind: ContextKind::Resource,
        resource_type: "Deployment",
        namespace: "staging",
        source: "demo-cluster",
    },
    ContextRef {
        id: "sample:file:rollout",
        name: "rollout.yaml",
        kind: ContextKind::File,
        resource_type: "Manifest",
        namespace: "staging",
        source: "workspace",
    },
    ContextRef {
        id: "sample:log:checkout-probes",
        name: "probe-events.log",
        kind: ContextKind::Log,
        resource_type: "Event log",
        namespace: "staging",
        source: "checkout-api",
    },
    ContextRef {
        id: "sample:metric:ready-replicas",
        name: "ready_replicas",
        kind: ContextKind::Metric,
        resource_type: "Gauge",
        namespace: "staging",
        source: "checkout-api",
    },
    ContextRef {
        id: "sample:deploy:staging:queue-worker",
        name: "queue-worker",
        kind: ContextKind::Resource,
        resource_type: "Deployment",
        namespace: "staging",
        source: "demo-cluster",
    },
    ContextRef {
        id: "sample:file:worker-limits",
        name: "worker-limits.yaml",
        kind: ContextKind::File,
        resource_type: "Manifest",
        namespace: "staging",
        source: "workspace",
    },
    ContextRef {
        id: "sample:log:previous-worker",
        name: "previous-container.log",
        kind: ContextKind::Log,
        resource_type: "Container log",
        namespace: "staging",
        source: "queue-worker",
    },
    ContextRef {
        id: "sample:metric:worker-memory",
        name: "working_set_bytes",
        kind: ContextKind::Metric,
        resource_type: "Gauge",
        namespace: "staging",
        source: "queue-worker",
    },
    ContextRef {
        id: "sample:namespace:staging",
        name: "staging",
        kind: ContextKind::Resource,
        resource_type: "Namespace",
        namespace: "cluster-wide",
        source: "demo-cluster",
    },
];
