# Phase 04 review

Open a session, select **Kubernetes evidence** in its header and choose **Preview recorded rollout**. The native result shows the deployment summary, rollout segments, the Deployment → ReplicaSet → Pod graph and a keyboard-accessible pod grid. Select `checkout-api-9db2` from either view to see its state and recorded event.

## Native review

The first capture placed the pod grid below the fold because the composer shared its viewport. The dedicated evidence view gives the rollout space and restores the composer when closed. The final 2240 × 1442 captures show all four views, the recorded source and the same failing replica in the ownership map and events. [Dark](rollout-dark.png) · [Light](rollout-light.png)

The native test selects the recorded pod, creates a second session, returns to the original session and verifies the selected pod is still there. Headless checks assert the exact GET paths, scope, owner bindings, bounded bodies, redaction, forbidden and missing responses, and watch delivery and cancellation. The catalog test rejects injected resources and mutation actions.

## Optional disposable cluster smoke test

Use a disposable kind cluster whose TLS verification is enabled and a namespace with a test deployment. Set up a separate test identity with a RoleBinding to the following Role in that namespace. This Role has no Secret access or write permissions.

```yaml
apiVersion: rbac.authorization.k8s.io/v1
kind: Role
metadata:
  name: klyro-evidence
  namespace: staging
rules:
  - apiGroups: ["apps"]
    resources: ["deployments"]
    verbs: ["get", "list", "watch"]
  - apiGroups: ["apps"]
    resources: ["replicasets"]
    verbs: ["list"]
  - apiGroups: [""]
    resources: ["pods"]
    verbs: ["get", "list"]
  - apiGroups: [""]
    resources: ["pods/log"]
    verbs: ["get"]
  - apiGroups: [""]
    resources: ["events"]
    verbs: ["list"]
```

**List namespaces** is an optional cluster-level read that requires a separate grant to list `namespaces`. A namespace-only role still supports deployment investigation with a namespace entered manually. [Kubernetes RBAC](https://kubernetes.io/docs/reference/access-authn-authz/rbac/)

For a kubeconfig already using the test identity, flatten its certificate files into a temporary local file with restrictive permissions. Substitute the explicitly chosen test context. Keep the output off the clipboard and out of Git.

```sh
umask 077
kubectl --kubeconfig /path/to/test-identity-config --context kind-klyro-review config view --minify --flatten --raw > /path/to/private-klyro-review-config
```

Open that file from Klyro, select the test context and namespace, and choose **Connect read-only**. Select a deployment, inspect a pod and its recent logs, then start and stop **Watch rollout**. Finally disconnect and verify that the session's live evidence disappears. Live test access is optional. Automated tests use a local mock service.
