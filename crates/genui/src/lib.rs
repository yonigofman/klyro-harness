//! Renderer-neutral result surfaces. Only a validated revision can reach a client.
#![forbid(unsafe_code)]

mod wire;

/// The two provider frames used by the offline investigation and protocol tests.
pub mod fixtures {
    pub const SUMMARY: &str = include_str!("../fixtures/replicas-summary.jsonl");
    pub const TABLE: &str = include_str!("../fixtures/replicas-table.jsonl");
}

use std::collections::{BTreeMap, BTreeSet};

const MAX_BYTES: usize = 16 * 1024;
const MAX_NODES: usize = 32;
const MAX_DEPTH: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Component {
    Text(String),
    Metric(MetricSource),
    Table {
        source: TableSource,
        select: Selection,
    },
    Column(Vec<String>),
    Infrastructure(Infrastructure),
}

/// Semantic nodes backed by the host's scoped deployment observation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Infrastructure {
    TopologyMap,
    DeploymentHealth,
    PodGrid,
    ResourceCard,
}

/// All bindings resolve against the trusted observation for the originating turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetricSource {
    ReadyReplicas,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableSource {
    Replicas,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selection {
    InspectReplica,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rejection {
    Order,
    Budget,
    Schema,
    Tree,
    MissingSource,
}

/// One compact tree per run. No public mutable access to the component registry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Surface {
    revision: u32,
    bytes: usize,
    root: String,
    elements: BTreeMap<String, Component>,
}

impl Surface {
    /// The standard initial selection of views for a deployment observation.
    pub fn deployment_overview() -> Result<Self, Rejection> {
        let mut surface = Self::default();
        surface.apply(1, include_str!("../fixtures/deployment-overview.jsonl"))?;
        Ok(surface)
    }

    pub fn revision(&self) -> u32 {
        self.revision
    }
    pub fn root(&self) -> &str {
        &self.root
    }
    pub fn get(&self, id: &str) -> Option<&Component> {
        self.elements.get(id)
    }

    /// A frame contains complete SpecStream lines. Check bounds before parsing or cloning.
    /// Invalid frames do not advance the revision or change the visible surface.
    pub fn apply(&mut self, revision: u32, frame: &str) -> Result<(), Rejection> {
        self.apply_with_text_policy(revision, frame, |_| true)
    }

    /// The host can withhold a revision based on its decoded, visible text.
    pub fn apply_with_text_policy(
        &mut self,
        revision: u32,
        frame: &str,
        permit: impl Fn(&str) -> bool,
    ) -> Result<(), Rejection> {
        if self.revision.checked_add(1) != Some(revision) {
            return Err(Rejection::Order);
        }
        let size = self
            .bytes
            .checked_add(frame.len())
            .filter(|n| *n <= MAX_BYTES)
            .ok_or(Rejection::Budget)?;
        if frame.trim().is_empty() {
            return Err(Rejection::Schema);
        }
        let mut candidate = self.clone();
        let mut paths = BTreeSet::new();
        for line in frame.lines() {
            let patch = wire::patch(line)?;
            if !paths.insert(patch.path.clone()) {
                return Err(Rejection::Schema);
            }
            candidate.patch(patch)?;
        }
        let mut visited = BTreeSet::new();
        candidate.visit(&candidate.root, 1, &mut visited)?;
        if visited.len() != candidate.elements.len() {
            return Err(Rejection::Tree);
        }
        if candidate
            .elements
            .values()
            .any(|node| matches!(node, Component::Text(text) if !permit(text)))
        {
            return Err(Rejection::Schema);
        }
        candidate.bytes = size;
        candidate.revision = revision;
        *self = candidate;
        Ok(())
    }

    fn patch(&mut self, patch: wire::Patch<'_>) -> Result<(), Rejection> {
        if patch.path == "/root" {
            if patch.op != wire::Op::Add || !self.root.is_empty() {
                return Err(Rejection::Schema);
            }
            self.root = serde_json::from_str(patch.value.get()).map_err(|_| Rejection::Schema)?;
            return wire::id(&self.root);
        }
        let key = patch
            .path
            .strip_prefix("/elements/")
            .ok_or(Rejection::Schema)?;
        wire::id(key)?;
        match (patch.op, self.elements.contains_key(key)) {
            (wire::Op::Add, false) if self.elements.len() == MAX_NODES => {
                return Err(Rejection::Budget);
            }
            (wire::Op::Add, false) | (wire::Op::Replace, true) => {}
            _ => return Err(Rejection::Schema),
        }
        self.elements
            .insert(key.to_owned(), wire::component(patch.value)?);
        Ok(())
    }

    fn visit<'a>(
        &'a self,
        key: &'a str,
        depth: usize,
        visited: &mut BTreeSet<&'a str>,
    ) -> Result<(), Rejection> {
        if depth > MAX_DEPTH {
            return Err(Rejection::Budget);
        }
        if !visited.insert(key) {
            return Err(Rejection::Tree);
        }
        if let Component::Column(children) = self.get(key).ok_or(Rejection::Tree)? {
            for child in children {
                self.visit(child, depth + 1, visited)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
