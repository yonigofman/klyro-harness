//! Read tools for one approved namespace and its immutable turn attachments.
use crate::{
    composer::Prompt,
    context::{ContextRef, LiveKind},
};
use klyro_agent::{Failure, ReadInput, Reading, Risk, Tool, async_trait};
use klyro_kubernetes::{Cluster, Error, Evidence, PodEvidence, Scope, background};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashSet},
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

pub(super) fn targets(prompt: &Prompt) -> Vec<&ContextRef> {
    let mut seen = HashSet::new();
    prompt
        .context
        .iter()
        .map(|mention| &mention.item)
        .filter(|item| item.live.is_some() && seen.insert(item.id.as_ref()))
        .collect()
}

#[derive(Clone)]
pub(super) struct Investigation {
    cluster: Cluster,
    targets: Vec<ContextRef>,
    logs_enabled: bool,
    reports: Arc<Mutex<Vec<Arc<Report>>>>,
}

pub(crate) enum Report {
    Deployment(Evidence),
    Pod(PodEvidence),
    DeploymentCount {
        scope: Scope,
        observed: SystemTime,
        count: usize,
        complete: bool,
    },
    Logs {
        scope: Scope,
        name: String,
        observed: SystemTime,
        sample_lines: usize,
        signals: BTreeMap<&'static str, usize>,
    },
    Unavailable {
        scope: Scope,
        name: String,
        observed: SystemTime,
        error: Error,
    },
}

impl Investigation {
    pub(super) fn new(cluster: Cluster, targets: Vec<ContextRef>) -> Self {
        let logs_enabled = targets
            .iter()
            .any(|item| item.live.as_ref().is_some_and(|r| r.kind == LiveKind::Pod));
        Self {
            cluster,
            targets,
            logs_enabled,
            reports: Arc::default(),
        }
    }

    pub(super) fn specifications(&self) -> Vec<klyro_codex::ScopedRead> {
        use klyro_codex::{ReadTarget, ScopedRead};
        let mut reads = vec![ScopedRead {
            name: Read::DeploymentCount.name(),
            description: "Count Deployments in the connected Kubernetes namespace. Takes no arguments.",
            target: ReadTarget::CurrentNamespace,
        }];
        if !self.targets.is_empty() {
            reads.push(ScopedRead {
                name: Read::Status.name(),
                description: "Read current rollout, readiness, restart and event signals for a numbered attached Deployment or Pod.",
                target: ReadTarget::Attachment,
            });
        }
        if self.logs_enabled {
            reads.push(ScopedRead {
                name: Read::LogSignals.name(),
                description: "Read counts of common error patterns in recent logs of a numbered attached Pod.",
                target: ReadTarget::Attachment,
            });
        }
        reads
    }

    pub(super) fn count(&self) -> usize {
        self.targets.len()
    }

    pub(super) fn tools(&self) -> Vec<InvestigationTool<'_>> {
        let mut tools = vec![InvestigationTool {
            source: self,
            read: Read::DeploymentCount,
        }];
        if !self.targets.is_empty() {
            tools.push(InvestigationTool {
                source: self,
                read: Read::Status,
            });
        }
        if self.logs_enabled {
            tools.push(InvestigationTool {
                source: self,
                read: Read::LogSignals,
            });
        }
        tools
    }

    pub(super) fn reports(&self) -> Vec<Arc<Report>> {
        self.reports
            .lock()
            .map(|reports| reports.clone())
            .unwrap_or_default()
    }
}

#[derive(Clone, Copy)]
enum Read {
    DeploymentCount,
    Status,
    LogSignals,
}

impl Read {
    fn name(self) -> &'static str {
        match self {
            Self::DeploymentCount => "kubernetes_deployment_count",
            Self::Status => "kubernetes_status",
            Self::LogSignals => "kubernetes_log_signals",
        }
    }
}

pub(super) struct InvestigationTool<'a> {
    source: &'a Investigation,
    read: Read,
}

#[async_trait]
impl Tool for InvestigationTool<'_> {
    fn name(&self) -> &'static str {
        self.read.name()
    }

    fn risk(&self) -> Risk {
        Risk::ReadOnly
    }

    async fn read(&self, input: ReadInput) -> Result<Reading, Failure> {
        if matches!(self.read, Read::DeploymentCount) {
            if input != ReadInput::CurrentNamespace {
                return Err(Failure::Tool);
            }
            let cluster = self.source.cluster.clone();
            let scope = cluster.scope().clone();
            let result = background(async move { cluster.count_deployments().await }).await;
            let observed = SystemTime::now();
            let report = match result {
                Ok((count, complete)) => Report::DeploymentCount {
                    scope,
                    observed,
                    count,
                    complete,
                },
                Err(error) => Report::Unavailable {
                    scope,
                    name: "Deployments".into(),
                    observed,
                    error,
                },
            };
            return self.record(report, None);
        }
        let ReadInput::AttachedResource(index) = input else {
            return Err(Failure::Tool);
        };
        let item = self
            .source
            .targets
            .get(index)
            .cloned()
            .ok_or(Failure::Tool)?;
        let cluster = self.source.cluster.clone();
        let scope = cluster.scope().clone();
        let read = self.read;
        let unavailable_name = item.name.to_string();
        let result = background(async move {
            let identity = item.live.ok_or(Error::Scope)?;
            if item.namespace != cluster.scope().namespace || item.source != cluster.scope().context
            {
                return Err(Error::Scope);
            }
            match (read, identity.kind) {
                (Read::Status, LiveKind::Deployment) => cluster
                    .inspect_attached_deployment(&item.name, &identity.uid)
                    .await
                    .map(Report::Deployment),
                (Read::Status, LiveKind::Pod) => cluster
                    .inspect_attached_pod(&item.name, &identity.uid)
                    .await
                    .map(Report::Pod),
                (Read::LogSignals, LiveKind::Pod) => {
                    log_signals(&cluster, &item.name, &identity.uid).await
                }
                (Read::LogSignals, LiveKind::Deployment) | (Read::DeploymentCount, _) => {
                    Err(Error::Scope)
                }
            }
        })
        .await;
        let report = result.unwrap_or_else(|error| Report::Unavailable {
            scope,
            name: unavailable_name,
            observed: SystemTime::now(),
            error,
        });
        self.record(report, Some(index + 1))
    }
}

impl InvestigationTool<'_> {
    fn record(&self, report: Report, resource: Option<usize>) -> Result<Reading, Failure> {
        let text = report.for_provider(resource).to_string();
        self.source
            .reports
            .lock()
            .map_err(|_| Failure::Tool)?
            .push(Arc::new(report));
        Ok(Reading(text))
    }
}

async fn log_signals(cluster: &Cluster, name: &str, uid: &str) -> Result<Report, Error> {
    let PodEvidence { pod, scope, .. } = cluster.inspect_attached_pod(name, uid).await?;
    // A single regular container gives one unambiguous bounded sample.
    let [container] = pod.containers.as_slice() else {
        return Err(Error::ContainerChoice);
    };
    let sample = cluster.pod_log(&pod, container).await?;
    Ok(Report::Logs {
        scope,
        name: name.to_owned(),
        observed: SystemTime::now(),
        sample_lines: sample.lines().count(),
        signals: classify_log_signals(&sample),
    })
}

fn classify_log_signals(sample: &str) -> BTreeMap<&'static str, usize> {
    let mut signals = BTreeMap::new();
    for line in sample.lines() {
        let lower = line.to_ascii_lowercase();
        for (needle, label) in [
            ("oomkilled", "out_of_memory"),
            ("timeout", "timeout"),
            ("connection refused", "connection_refused"),
            ("http 503", "http_503"),
            ("permission denied", "permission_denied"),
        ] {
            if lower.contains(needle) {
                *signals.entry(label).or_insert(0) += 1;
            }
        }
    }
    signals
}

impl Report {
    pub(crate) fn source(&self) -> (&Scope, SystemTime) {
        match self {
            Self::Deployment(evidence) => (&evidence.scope, evidence.observed),
            Self::Pod(evidence) => (&evidence.scope, evidence.observed),
            Self::DeploymentCount {
                scope, observed, ..
            }
            | Self::Logs {
                scope, observed, ..
            }
            | Self::Unavailable {
                scope, observed, ..
            } => (scope, *observed),
        }
    }

    fn for_provider(&self, resource: Option<usize>) -> Value {
        let (_, observed) = self.source();
        let observed_at = observed
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        // Arbitrary cluster text stays local. The provider sees only numbers and enumerated signals.
        let data = match self {
            Self::Deployment(e) => json!({
                "kind": "Deployment",
                "desired": e.deployment.desired, "ready": e.deployment.ready,
                "updated": e.deployment.updated, "available": e.deployment.available,
                "rollout_failed": e.deployment.issue.is_some(),
                "pods_observed": e.pods.items.len(),
                "pods_not_ready": e.pods.items.iter().filter(|p| p.ready == Some(false)).count(),
                "pod_restarts": e.pods.items.iter().map(|p| u64::from(p.restarts)).sum::<u64>(),
                "partial": e.pods.partial,
                "events": e.events.as_ref().ok().map(|page| {
                    let mut signals = BTreeMap::new();
                    for event in &page.items {
                        let reason = known_reason(&event.reason).unwrap_or("Other");
                        *signals.entry(reason).or_insert(0) += 1;
                    }
                    json!({"signals": signals, "partial": page.partial})
                })
            }),
            Self::Pod(e) => json!({
                "kind": "Pod", "ready": e.pod.ready, "restarts": e.pod.restarts,
                "phase": match e.pod.phase.as_str() {
                    "Pending" => "Pending", "Running" => "Running", "Succeeded" => "Succeeded",
                    "Failed" => "Failed", _ => "Unknown",
                },
                "reason": e.pod.reason.as_deref().and_then(known_reason),
            }),
            Self::DeploymentCount {
                count, complete, ..
            } => json!({
                "kind": "DeploymentCount", "count": count, "complete": complete,
            }),
            Self::Logs {
                sample_lines,
                signals,
                ..
            } => json!({
                "kind": "LogSignals", "lines_sampled": sample_lines, "signals": signals,
            }),
            Self::Unavailable { error, .. } => json!({"unavailable": error.to_string()}),
        };
        json!({"resource": resource, "observed_unix_seconds": observed_at, "observation": data})
    }
}

fn known_reason(reason: &str) -> Option<&'static str> {
    match reason {
        "BackOff" => Some("BackOff"),
        "CrashLoopBackOff" => Some("CrashLoopBackOff"),
        "Failed" => Some("Failed"),
        "FailedScheduling" => Some("FailedScheduling"),
        "FailedMount" => Some("FailedMount"),
        "OOMKilled" => Some("OOMKilled"),
        "Unhealthy" => Some("Unhealthy"),
        "ProgressDeadlineExceeded" => Some("ProgressDeadlineExceeded"),
        "ErrImagePull" => Some("ErrImagePull"),
        "ImagePullBackOff" => Some("ImagePullBackOff"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_projection_shares_counts_and_omits_verbatim_content() {
        let sample =
            "private-customer-name timed out once with a timeout\nHTTP 503\nHTTP 503\nnot a signal";
        let report = Report::Logs {
            scope: Scope {
                context: "private-context".into(),
                namespace: "private-scope".into(),
            },
            name: "private-pod-name".into(),
            observed: UNIX_EPOCH,
            sample_lines: 4,
            signals: classify_log_signals(sample),
        };
        let output = report.for_provider(Some(1));
        assert_eq!(
            output["observation"]["signals"],
            json!({"http_503":2, "timeout":1})
        );
        assert!(!output.to_string().contains("private"));
    }
}
