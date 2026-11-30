//! Provider-independent references to sample and scoped Kubernetes resources.
use std::borrow::Cow;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextKind {
    File,
    Resource,
    Log,
    Metric,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveKind {
    Deployment,
    Pod,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveResource {
    pub uid: String,
    pub kind: LiveKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextRef {
    pub id: Cow<'static, str>,
    pub name: Cow<'static, str>,
    pub kind: ContextKind,
    pub resource_type: Cow<'static, str>,
    pub namespace: Cow<'static, str>,
    pub source: Cow<'static, str>,
    pub live: Option<LiveResource>,
}

impl ContextRef {
    pub fn kubernetes(
        scope: &klyro_kubernetes::Scope,
        uid: &str,
        name: &str,
        kind: LiveKind,
    ) -> Self {
        let klyro_kubernetes::Scope { context, namespace } = scope;
        let resource_type = match kind {
            LiveKind::Deployment => "Deployment",
            LiveKind::Pod => "Pod",
        };
        Self {
            id: format!(
                "k8s:{}:{context}/{namespace}/{resource_type}/{uid}",
                context.len()
            )
            .into(),
            name: name.to_owned().into(),
            kind: ContextKind::Resource,
            resource_type: resource_type.into(),
            namespace: namespace.clone().into(),
            source: context.clone().into(),
            live: Some(LiveResource {
                kind,
                uid: uid.to_owned(),
            }),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveCatalog {
    pub scope: klyro_kubernetes::Scope,
    pub entries: Vec<ContextRef>,
    pub partial: bool,
    pub pods_unavailable: bool,
}

/// One selected occurrence in the prompt, in UTF-8 source bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextMention {
    pub range: std::ops::Range<usize>,
    pub item: ContextRef,
}
