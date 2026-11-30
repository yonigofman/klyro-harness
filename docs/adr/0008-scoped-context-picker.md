# 0008. Scoped Kubernetes references in the composer

Status implemented for the first Phase 05 slice.

**Use current context** follows the process's `KUBECONFIG` file list, with first-file merge precedence, and falls back to `~/.kube/config` when that setting is absent or empty. It preselects the merged current context and its namespace. An explicit Connect action starts the scoped API reads. A custom kubeconfig path remains available.

The existing read-only client supplies a bounded first page of Deployment and Pod identities. This projection belongs to the originating session and replaces sample entries while connected. A refresh replaces its eligible references. Disconnect removes the live rows. Previously inserted tags remain editable in the draft and require a matching reference in the active catalog before sending. Live tags carry a resource kind and a scope-bound identity. They are neither persisted nor serialized as Kubernetes payloads.

The composer asks for approval when sending live tags to ChatGPT. Structured references contain kind, name and namespace. The connection label, UIDs, kubeconfig and resource contents stay local. Exchanges with live tags are excluded from automatic history replay. Offline demo still uses the sample observations.
