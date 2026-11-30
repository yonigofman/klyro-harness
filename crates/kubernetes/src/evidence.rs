use crate::Scope;
use std::time::SystemTime;

#[derive(Debug)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub partial: bool,
}

#[derive(Clone, Debug)]
pub struct DeploymentRecord {
    pub name: String,
    pub uid: String,
    pub revision: Option<String>,
    pub resource_version: Option<String>,
    pub issue: Option<String>,
    pub desired: u32,
    pub ready: Option<u32>,
    pub updated: Option<u32>,
    pub available: Option<u32>,
}

#[derive(Clone, Debug)]
pub struct ReplicaSetRecord {
    pub name: String,
    pub uid: String,
    pub revision: Option<String>,
}

#[derive(Clone, Debug)]
pub struct PodIdentity {
    pub name: String,
    pub uid: String,
}

#[derive(Clone, Debug)]
pub struct PodRecord {
    pub name: String,
    pub uid: String,
    pub owner_uid: String,
    pub ready: Option<bool>,
    pub phase: String,
    pub reason: Option<String>,
    pub restarts: u32,
    pub containers: Vec<String>,
}

#[derive(Debug)]
pub struct PodEvidence {
    pub scope: Scope,
    pub observed: SystemTime,
    pub pod: PodRecord,
}

#[derive(Debug)]
pub struct EventRecord {
    pub reason: String,
    pub message: String,
    pub object: String,
}

#[derive(Debug)]
pub struct Evidence {
    pub scope: Scope,
    pub observed: SystemTime,
    pub deployment: DeploymentRecord,
    pub sets: Page<ReplicaSetRecord>,
    pub pods: Page<PodRecord>,
    pub events: Result<Page<EventRecord>, crate::Error>,
}

impl DeploymentRecord {
    pub fn rollout_state(&self) -> &str {
        if let Some(issue) = &self.issue {
            return issue;
        }
        match (self.ready, self.updated, self.available) {
            (_, _, _) if self.desired == 0 => "Scaled to zero",
            (Some(ready), Some(updated), Some(available))
                if ready >= self.desired
                    && updated >= self.desired
                    && available >= self.desired =>
            {
                "Ready"
            }
            (None, _, _) => "Readiness unknown",
            _ => "Rollout in progress",
        }
    }
}
