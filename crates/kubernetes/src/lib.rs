//! Explicitly scoped Kubernetes evidence. The public API exposes read operations only.
#![forbid(unsafe_code)]

mod client;
mod evidence;

pub use client::{Cluster, ContextChoice, Profile, Scope, background};
pub use evidence::{
    DeploymentRecord, EventRecord, Evidence, Page, PodEvidence, PodIdentity, PodRecord,
    ReplicaSetRecord,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("Could not load the selected kubeconfig.")]
    Config,
    #[error("Choose a context and enter a valid Kubernetes namespace.")]
    Scope,
    #[error(
        "The selected kubeconfig needs HTTPS with certificate verification and local credentials."
    )]
    Authentication,
    #[error("The default context has changed. Review the scope before connecting again.")]
    DefaultChanged,
    #[error("Log signals require a pod with one regular container.")]
    ContainerChoice,
    #[error("The credentials are missing or expired.")]
    Unauthorized,
    #[error("Kubernetes denied this read. Check the namespace role.")]
    Forbidden,
    #[error("This resource is no longer available.")]
    Missing,
    #[error("The Kubernetes API is unavailable. Retry the read.")]
    Unavailable,
    #[error("The Kubernetes read timed out.")]
    Timeout,
    #[error("The API response exceeded the evidence size limit.")]
    Limit,
    #[error("Kubernetes returned an invalid response.")]
    Response,
}
