//! Provider-independent fixture references. A prompt only carries this metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextKind {
    File,
    Resource,
    Log,
    Metric,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContextRef {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: ContextKind,
    pub resource_type: &'static str,
    pub namespace: &'static str,
    pub source: &'static str,
}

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
