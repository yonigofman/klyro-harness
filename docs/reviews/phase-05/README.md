# Phase 05 review

## Recorded investigation

Open Klyro with the offline demo and select **Checkout rollout**. Ask why the rollout is stalled and open the recorded replica evidence. The review capture uses the same native result layout with the recorded checkout observation. The evidence disclosure keeps the assessment visible. Expand it to inspect ownership, pod readiness and the HTTP 503 event. [Conversation](investigation-recorded.png) · [Expanded evidence](investigation-expanded.png)

## Optional live test

Use the disposable cluster and namespace role from the [Phase 04 review](../phase-04/README.md). Complete ChatGPT sign-in in Klyro. Open **Kubernetes evidence**, select **Use current context**, review the scope and choose **Connect and use for new sessions**. Create a new session and confirm that its header shows the same scope. The automatic connection only succeeds while the default matches the stored fingerprint.

Return to the composer and ask how many Deployments are in the connected namespace. Confirm the namespace read and check the count evidence. Then attach a Deployment with `@`, then ask why the rollout is stalled. After the sharing confirmation, verify the tool appears under run activity. Open the resulting observation and compare the assessment with its readiness counts, source and timestamp. Attach a single-container Pod to try log pattern counts. Kubernetes evidence also provides local viewing for raw snippets.

To verify revocation, disconnect during a read or remove the automatic connection under **Settings → Connections** before creating another session.

The automated test uses a local Codex protocol peer and mock Kubernetes API. It confirms rejection of an out-of-range resource and an unregistered tool before the legitimate GET. The native app renders the resulting observation and excludes the exchange from automatic prompt history. The installed CLI accepted the real function registration in a temporary thread without a model turn.

For a local Docker Desktop check of the adapter, set `KLYRO_SMOKE_NAMESPACE` and run `cargo test -p klyro-kubernetes --locked --offline local_docker_desktop_deployment_count -- --ignored --nocapture`. The check verifies the local API endpoint, makes read-only metadata requests, and prints the count.
