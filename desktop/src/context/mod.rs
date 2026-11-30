//! Provider-independent references to infrastructure context. A prompt only
//! ever carries this metadata: no manifest body, log text or credential
//! crosses into a turn. The local catalogue lives in [`crate::fixtures`].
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

/// One selected occurrence in the prompt, in UTF-8 source bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextMention {
    pub range: std::ops::Range<usize>,
    pub item: ContextRef,
}
