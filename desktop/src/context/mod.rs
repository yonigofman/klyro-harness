//! Provider-independent references to infrastructure context. The local
//! catalog resolves explicitly selected references to bounded sample observations.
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextMention {
    pub range: std::ops::Range<usize>,
    pub item: ContextRef,
}
