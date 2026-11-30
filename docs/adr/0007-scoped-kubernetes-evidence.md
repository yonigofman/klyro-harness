# 0007. Scoped Kubernetes evidence and native binding

Status held for owner review.

The owner approved Phase 04 and four named native result nodes. The headless Kubernetes crate owns kubeconfig validation, authentication, reads and typed evidence. The desktop owns connection state and initiating each read. Agent tool integration with live observations is the Phase 05 boundary.

## Client choice

We considered shelling out to kubectl and using kube-rs. kube-rs gives the adapter typed API records, a client with explicit configuration and a service seam for offline tests. Pin kube 1.1.0 with k8s-openapi 0.25.0 and stable Kubernetes v1.32 API types. kube 2.0.1 also declares a compatible Rust minimum and uses k8s-openapi 0.26. The selected pair was verified against the workspace and desktop dependency graphs. Lockfiles keep the compatible `home` and `pest` revisions selected for the headless Rust minimum. [Pinned client source](https://docs.rs/crate/kube/1.1.0/source/Cargo.toml)

A connection uses an explicitly loaded kubeconfig, context and namespace. The selected profile must use an HTTPS API root endpoint, verify certificates and provide embedded token or client certificate credentials. The transport accepts no auth plugins, proxy URL, external credential files or impersonation. It issues GET requests to the registered stable API paths. No provider runs these requests. Kubernetes RBAC supplies the server-side boundary. [Kubernetes RBAC](https://kubernetes.io/docs/reference/access-authn-authz/rbac/)

## Evidence and presentation

A deployment observation joins a bounded list of ReplicaSets and pods by controller UID. Events are tied to the namespace and relevant UIDs. The UI reports partial first pages and distinguishes unavailable or forbidden reads. Logs require a chosen pod and container, revalidate pod identity, request at most 40 lines and apply a 12 KiB body cap. Event messages and logs mask recognizable credential markers and remain local. The watch starts from the observed resource version and ends at the first matching change, timeout or cancellation.

The catalog adds ResourceCard, DeploymentHealth, TopologyMap and PodGrid with a typed deployment binding. A layout can choose and arrange these nodes. Resource names, counts, relationships and timestamps come from the observation. Payloads cannot supply their own node data or action handlers. The host verifies pod selection against the session's current observation. The shipped layout uses the same renderer in the recorded preview and live session.
