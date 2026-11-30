# 0009. Read tools for a connected Kubernetes namespace

Status implemented for Phase 05 owner review.

## Per-turn authorization

A confirmed ChatGPT send binds the active namespace and any numbered attachments to one session's scoped Kubernetes client. The namespace count takes an empty argument object. A specific-object read takes an attachment number. The host verifies the object's Kubernetes UID before reading related evidence. Disconnect or Stop cancels an in-flight turn.

The Codex adapter registers functions on its temporary thread and correlates callbacks to the thread, turn and request. Invalid arguments and unknown tool names receive a denial before API I/O. The provider-neutral runtime enforces read-only tool metadata, a deadline and a cumulative payload budget.

## Data shared with the model

`kubernetes_deployment_count` reads up to eight metadata pages in the active namespace. A completed list returns an exact count. Reaching the page limit yields a lower bound. Deployment identifiers and bodies stay out of the count result.

`kubernetes_status` supplies rollout counts, Pod readiness, restarts and recognized Event reasons for tagged resources. `kubernetes_log_signals` samples a directly attached single-container Pod and returns counts from a fixed vocabulary. Live event messages, verbatim logs, UIDs, connection labels, credentials and resource bodies stay on the desktop. The native transcript shows each observation with its scope and timestamp. Turns approved for Kubernetes reads stay out of automatic history replay.

## Automatic connection

After selecting **Use current context**, choose **Connect and use for new sessions** to remember that specific default. Klyro stores a fingerprint of the context, namespace, cluster name, HTTPS endpoint, CA, TLS server name and user alias. New sessions connect automatically while the current kubeconfig matches. **Settings → Connections** clears the saved approval.
