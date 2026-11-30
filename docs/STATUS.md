# Development status

## Current checkpoint — Untagged Deployment count verified

The connected ChatGPT composer now offers a Deployment count even with an empty attachment list. After confirmation, the function reads only metadata in the approved namespace and returns an exact count or an explicit lower bound. The native test sends the reported question without a tag, rejects a namespace override, displays the count as evidence and excludes that turn from later prompt history. The Docker Desktop smoke ran the real adapter against the owner-selected local namespace and returned a complete count. The installed Codex CLI accepted the no-attachment function registration.

Workspace and desktop suites passed with 63 automated tests. The separate live metadata smoke and installed-Codex registration check passed. Formatting, warning-denying Clippy and desktop release build passed. The end-to-end model response was tested with the local protocol peer.

**Exact next action:** Retry the count in the updated app and confirm the namespace read to verify it with the signed-in ChatGPT account. Phase 05 remains local for owner review.

## Previous checkpoint — Namespace tool calling under verification

An owner screenshot showed a connected namespace and a Deployment-count question without an attachment. The earlier registration path required at least one tag, leaving the provider without a Kubernetes inventory function. A confirmed connected turn now exposes a no-argument Deployment count. The API reads metadata pages from the approved namespace. The count is marked partial when the page budget is reached. A Kubernetes test verified continuation escaping and the partial-count marker.

**Exact next action:** Verify the untagged native turn, run the local Docker Desktop smoke in the owner's selected namespace, then rerun the workspace checks.

## Previous checkpoint — Phase 05 ready for owner review

Phase 04 is published on `codex/phase-04-kubernetes` at `4dc59a3e3e81e77964d2f6e9693c84329daa3fa4`, verified against GitHub. Phase 05 is local in the working tree.

A confirmed ChatGPT send exposes read tools for the numbered Kubernetes attachments in that turn. The runtime verifies scope and identity and sends a bounded projection of the observation. The native transcript displays the source, time and compact rollout evidence separately from the model assessment. The deployment table supports a name and rollout-status filter. New sessions can connect automatically once the current default has been explicitly remembered. A different namespace or endpoint requires review. [Design and protocol decision](adr/0009-scoped-investigation-tools.md)

| Verification | Outcome |
| --- | --- |
| `cargo test --workspace --locked --offline` | 26 passed. Kubernetes tests covered attached object identity, scoped GETs, bounded logs, watch cancellation, and default-context fingerprints. The separate installed-binary tests are opt-in. |
| `cargo test --manifest-path desktop/Cargo.toml --locked --offline` | 36 passed. The native investigation exercised confirmation, refusal of unauthorized targets, the permitted rollout read, safe tool output, expanding the evidence and excluding the previous live turn from replay. |
| `cargo test -p klyro-codex --locked --offline installed_binary_accepts_scoped_tool_registration -- --ignored --nocapture` | Passed with Codex CLI 0.171.0 and a temporary thread. The check made no inference request. |
| Formatting, workspace and capture-enabled desktop Clippy, release builds, `git diff --check` | Passed. The headless dependency graph contains no GPUI. |
| `cargo run --manifest-path desktop/Cargo.toml --features capture --locked --offline -- --capture <temporary-directory>` | Reviewed two native frames with recorded data. The collapsed state keeps the response visible. The expanded capture shows ownership, readiness and the HTTP 503 event. [Conversation](reviews/phase-05/investigation-recorded.png) · [Evidence detail](reviews/phase-05/investigation-expanded.png) |

**Exact next action:** Review the recorded workflow or run the optional disposable-cluster walkthrough. Confirm the remembered default in a new session and compare an attached Deployment's diagnosis with its timestamped tool evidence. Real cluster and authenticated inference verification remains optional. Phase 06 awaits owner approval. [Review steps](reviews/phase-05/README.md)

## Previous checkpoint — Scoped Kubernetes tool calls verified end to end

The installed Codex CLI accepted the function registration on a temporary thread without running a model turn. A native test used the mock Codex peer and a mock Kubernetes API to deny an out-of-range resource and an unknown tool, read the selected Deployment, and compare the answer's observation with the retained native report. The approved-default fingerprint rejects a changed endpoint or namespace before API I/O.

**Exact next action:** Review the updated captures and final workspace checks, then stop for Phase 05 owner review.

## Previous checkpoint — Phase 04 published and Phase 05 tool path under verification

Phase 04 was pushed to `origin/codex/phase-04-kubernetes` at `4dc59a3`. The isolated checkout passed 24 workspace and 34 desktop tests. The checkout used for Phase 05 remains local. The owner approved scoped Kubernetes tool calls and automatic default-context connections in new sessions.

**Exact next action:** Verify read calls and returned evidence end to end using a protocol peer and a mock Kubernetes API, including invalid targets, cancellation and changes to the approved default.

## Previous checkpoint — Live Kubernetes picker and current-context default verified

The preview action sits in the evidence header and clears the connection form at 800 × 480. **Use current context** uses the machine's Kubernetes config and preselects its current context and namespace. The operator confirms a read-only connection. The same session's composer then shows Deployment and Pod names in the chosen namespace. Refresh replaces the available identities and disconnect removes the live rows. The ChatGPT composer asks before sharing the selected kinds, names and namespaces. Approved live-tag exchanges are omitted from automatic history replay. [Compact capture](reviews/phase-05/kubernetes-setup-compact.png) · [Scoped references](adr/0008-scoped-context-picker.md)

| Verification | Outcome |
| --- | --- |
| `cargo test --workspace --locked --offline` | 25 passed. The Kubernetes tests covered merge precedence and scoped resource identity projection. One opt-in Codex CLI test was skipped. |
| `cargo test --manifest-path desktop/Cargo.toml --locked --offline` | 35 passed. Native tests covered the compact preview layout, current-context preselection and ChatGPT confirmation, cancellation and bounded metadata through a local protocol peer. An existing sidebar test now uses fixed local dates and passes after midnight. |
| Workspace and capture-enabled desktop Clippy with warnings denied, both formatting checks and `git diff --check` | Passed. |
| Local kubeconfig structure | The configured current context uses an HTTPS API root and embedded authentication. Verified structure only. No real cluster was contacted. |

**Exact next action:** After review of this slice, bind bounded typed Kubernetes observations to agent turns and reuse the native rollout views for an evidence-backed diagnosis. The working tree contains the uncommitted ChatGPT, Phase 04 and Phase 05 changes.

## Previous checkpoint — Phase 05 approved, preview button fixed

The owner approved starting with the live Kubernetes context picker and requested the current machine kubeconfig as the default. The Phase 04 preview action moved into the header, clear of the connection form. A native test at 800 × 480 verified the controls do not overlap and the preview opens.

**Exact next action:** Verify that the current context and namespace are preselected and that the picker shows scoped live references, keeps them in the session and confirms sharing with the provider.

## Previous checkpoint — Phase 04 ready for owner review

Read-only Kubernetes evidence is scoped to an explicitly selected kubeconfig context and namespace. Select a Deployment for rollout counts, controller ownership, pod state and events. Pod logs require separate selection of a pod and container. The watch uses the observed resource version and may be stopped or disconnected. TopologyMap, DeploymentHealth, PodGrid and ResourceCard share the same validated native renderer for real data and the recorded preview. Live Kubernetes evidence stays local in Phase 04.

| Verification | Outcome |
| --- | --- |
| `cargo fmt --all -- --check` and `cargo fmt --manifest-path desktop/Cargo.toml --all -- --check` | Both passed, as did `git diff --check`. |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` and `cargo clippy --manifest-path desktop/Cargo.toml --all-targets --features capture --locked --offline -- -D warnings` | Both passed. |
| `cargo test --workspace --locked --offline` | 24 passed, including five Kubernetes tests and validation of the four catalog entries. One separate Codex CLI compatibility test was skipped in this run. |
| `cargo test --manifest-path desktop/Cargo.toml --locked --offline` | 33 passed, including pod selection, session isolation and return to the composer. |
| `cargo build --workspace --release --locked --offline` and `cargo build --manifest-path desktop/Cargo.toml --release --locked --offline` | Both passed. |
| `cargo tree --workspace --locked --offline --prefix none` and `cargo run -p klyro-cli --locked --offline` | No desktop dependencies in the headless graph. The CLI completed its synthetic investigation. |
| `cargo run --manifest-path desktop/Cargo.toml --features capture --locked --offline -- --capture <temporary-directory>` | Reviewed both native 2240 × 1442 images. [Dark](reviews/phase-04/rollout-dark.png) · [Light](reviews/phase-04/rollout-light.png) |

**Scope.** The adapter was exercised against a mock API. A disposable cluster and minimum namespace RBAC are documented for an optional smoke test. The current build uses built-in catalog layouts. Agent-driven selection and live evidence attachments belong to the unified MVP phase. Phase 04 and the earlier ChatGPT integration are local and uncommitted. [Implementation decision](adr/0007-scoped-kubernetes-evidence.md)

**Exact next action:** Open a session, choose **Kubernetes evidence** and **Preview recorded rollout**, then select `checkout-api-9db2` in the map or PodGrid. Optionally use the disposable-cluster steps before deciding whether to approve Phase 05. [Phase 04 review](reviews/phase-04/README.md)

## Previous checkpoint — Native Kubernetes evidence interaction verified

The native test opened the recorded rollout, selected a pod from the ownership map, switched sessions and verified the selection stayed in the original session. The first native capture put the pod grid below the composer. The evidence view now has its own scroll area, keeps the draft in the session and shows the four views together in both themes. The headless dependency graph contains no desktop dependencies.

**Exact next action:** Review the final captures, record the full test and build outcomes, and stop for owner review.

## Previous checkpoint — Scoped client verified against a mock API

Four headless tests passed against an in-process Kubernetes API. The client issues GET requests for the selected scope, resolves Deployment → ReplicaSet → Pod relationships using owner UIDs, bounds and filters event and log text, distinguishes permission and missing-resource errors, and supports cancelling a watch. The desktop panel and four catalog bindings are implemented. No live cluster was contacted.

**Exact next action:** Verify pod selection and session isolation in the native window, capture both themes, and run the workspace and desktop regression suites.

## Previous checkpoint — Phase 04 authorized

The owner approved read-only Kubernetes and requested four native components after the read path. The attached Klyro design export defines a branching topology map, segmented rollout health, compact pod cells and a workload summary card. The Phase 03 and ChatGPT changes are preserved on the current branch.

**Exact next action:** Pin and verify the isolated Kubernetes client. Implement explicit kubeconfig context and namespace selection and test GET-only reads with a local mock API before wiring the four components.

## Previous checkpoint — ChatGPT composer and sample context ready for owner review

On `codex/phase-03-generative-ui`, the signed-in composer uses the account's model catalog and reasoning choices. The paperclip and inline `@` picker now work for ChatGPT. Only explicitly selected sample records contribute observations to a new request. The provider never opens a local file or cluster. A turn replays up to six recent successful ChatGPT exchanges from its own session and starts a temporary Codex thread. Replies stream as Markdown. The Phase 03 interactive result renderer remains available in Offline demo.

| Check | Result |
| --- | --- |
| `cargo test --workspace --locked --offline` | 18 passed. One opt-in installed-binary check was run separately. |
| `cargo test --manifest-path desktop/Cargo.toml --locked --offline` | 32 passed. The native composer test checked the signed-out send guard, draft retention, browser handoff, search across two catalog pages, a non-default model and effort on the wire, streaming, follow-up history, attaching only checkout-api and logout against a local protocol peer. |
| `cargo test -p klyro-codex --locked --offline installed_binary_supports_isolated_browser_login -- --ignored --nocapture` | Installed Codex CLI 0.171.0 returned an official sign-in URL using an isolated profile. |
| Formatting, warning-denying Clippy and release builds | Workspace and desktop passed. Desktop Clippy included all targets and the capture feature. The headless dependency tree contains no GPUI. |
| `cargo check --manifest-path desktop/Cargo.toml --features hot-reload --locked --offline` | Passed. Owner manages the watcher. |
| `cargo run --manifest-path desktop/Cargo.toml --features capture --locked --offline -- --capture <temporary-directory>` | Reviewed a 2240 × 1442 native frame. The inline deployment tag, Context trigger, sign-in action, disabled Send and temporary-chat label are visible. [Captured composer](reviews/chatgpt-context.png) |

The provider changes, new headless crate, screenshot and docs are local and uncommitted. No live subscription inference or real infrastructure access was performed. Phase 04 awaits approval.

**Exact next action:** In the normal desktop launch, choose **Sign in with ChatGPT**, complete the browser sign-in, pick an available model, select **checkout-api** using `@`, and ask why the sample rollout is waiting. This verifies account-specific catalog access and one real streamed answer. [Adapter decision](adr/0006-chatgpt-subscription.md)

## Previous checkpoint — Temporary chats and account model selection

The native sign-in and streaming test passed against a local protocol peer. The shared account catalog supplies both the composer and Settings with discovered model names and supported reasoning choices. The owner chose temporary Codex threads. Klyro replays recent successful exchanges from the same open session. The previous composer hid attachments on the ChatGPT path.

**Exact next action:** Verify a selected sample and a non-default model and effort through the native composer, then capture the signed-out view and run the full checks.

## Previous checkpoint — ChatGPT transport and browser sign-in verified

The opt-in headless adapter now starts the official Codex app server over private stdio. Four offline tests passed for sign-in, logout, response streaming, isolation, limits, unexpected tool requests and Stop. An explicit compatibility test with the installed CLI 0.171.0 returned an official browser sign-in URL from a fresh profile. No account credential or model input was supplied in that check. The desktop composer and both provider paths compile.

**Exact next action:** Verify selection, browser handoff and replies through the native composer, capture the sign-in view, and run the full regression and release checks.

## Previous checkpoint — ChatGPT subscription integration authorized

The owner requested a separate desktop provider slice at the published Phase 03 checkpoint `826bf7c`. Codex CLI 0.171.0 is installed. Its generated app-server schema supports browser sign-in, ephemeral threads, isolated environments and streamed turn notifications. The implementation will add an opt-in ChatGPT choice to the existing model picker, isolate the local Codex process from workspaces, and verify sign-in and streaming with offline protocol and native interaction tests. Phase 04 remains pending.

**Exact next action:** Implement the headless stdio adapter and wire connection state into the session composer, then verify cancellation, limits, offline fallback and the installed binary handshake.

## Previous checkpoint — Phase 03 ready for owner review

2026-11-30 · `codex/phase-03-generative-ui` · Apple Silicon macOS. A fixture investigation now streams a readiness count and a selectable replica table into the conversation. The count, row states and inspector share the turn’s recorded snapshot. Selecting `checkout-api-9db2` shows its namespace, readiness and HTTP 503 event. The protocol comparison, decision and trust boundaries are recorded in [ADR 0005](adr/0005-native-result-surfaces.md).

| Verification | Outcome |
| --- | --- |
| `cargo fmt --all -- --check` and `cargo fmt --manifest-path desktop/Cargo.toml --all -- --check` | Both passed |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | Passed |
| `cargo clippy --manifest-path desktop/Cargo.toml --all-targets --features capture --locked --offline -- -D warnings` | Passed |
| `cargo test --workspace --locked --offline` | 14 passed, including invalid updates, retry, budget limits and credential markers in decoded labels |
| `cargo test --manifest-path desktop/Cargo.toml --locked --offline` | 31 passed, including opening the last replica by clicking, session and revision checks, resizing to 800 × 480 and stopping after the first revision |
| `cargo build --workspace --release --locked --offline` and `cargo build --manifest-path desktop/Cargo.toml --release --locked --offline` | Both passed |
| `cargo tree --workspace --locked --offline --prefix none` | Headless dependency graph contains no GPUI or desktop crate |
| `cargo run -p klyro-cli --locked --offline` | Printed the synthetic workload observation and successful terminal event |
| `cargo check --manifest-path desktop/Cargo.toml --features hot-reload --locked --offline` | Development feature compiled. The watcher was left to the owner. |
| `cargo run --manifest-path desktop/Cargo.toml --features capture --locked --offline -- --capture <temporary-directory>` | Reviewed both native 2240 × 1442 frames after the scroll fix. All three rows are visible, and the selected row matches the pod and event in the inspector. [Dark](reviews/phase-03/replica-inspector.png) · [Light](reviews/phase-03/replica-inspector-light.png) |

**Scope and blockers.** The offline provider emits two fixed example revisions. The catalog supports four component types and one local inspection action. Verification used synthetic fixtures throughout. There are no open implementation blockers for this review.

**Exact next action:** Owner opens **Checkout rollout**, asks **Which replica failed its readiness check?**, selects **checkout-api-9db2** and reviews the recorded event. Owner decides whether to authorize Phase 04.

## Previous checkpoint — Phase 03 native replica inspection

The desktop now displays both fixture revisions. A native interaction test clicked the unready replica, opened its pod evidence and verified that a stale revision or a selection from another session cannot change the inspector. The first native capture exposed duplicate replica names in the reply. Removed the duplicate list and fixed a transcript scroll issue that put the last replica below the viewport after layout settled. The targeted native click test passes after the fix.

**Exact next action:** Re-run the full desktop and headless suites, capture both appearances from the updated binary, review the images and publish the Phase 03 handoff.

## Previous checkpoint — Phase 03 protocol spike

The published approval checkpoint is `18fd930`. Compared the four pinned upstream implementations and selected a restricted json-render SpecStream catalog. Four offline tests in `klyro-genui` pass. They cover an actual two-revision investigation, rollback and retry, schema and action rejection, cycles, orphans, and cumulative byte, depth and node limits. [Adapter decision](adr/0005-native-result-surfaces.md)

**Exact next action:** Feed the two fixture frames through the agent runtime, render the resulting tree with native Kit controls, and verify row selection against the originating turn.

## Previous checkpoint — Phase 03 authorized

The owner approved advancing from Phase 02 at `923629f`. Work continues on `codex/phase-03-generative-ui`. The existing headless component model has four node types and per-field checks. It needs a bounded wire decoder, ordered updates and a native renderer. The first slice will let an engineer select a replica in an offline investigation reply and inspect its recorded evidence.

**Exact next action:** Compare the four upstream protocols, record the adapter decision, then test malformed input, budget exhaustion, update ordering and trusted row selection before rendering the fixture in the desktop.

## Previous checkpoint — Phase 02 ready for owner review

2026-11-30 · `codex/phase-02-agent-harness` · Apple Silicon macOS, Rust 1.100.1. The branch starts at the published Phase 01.1 checkpoint `292faa5`. The CLI and desktop run the same bounded read-only agent. The desktop streams fixture answers, displays the actual run activity and cancels a pending run on Stop. Session metadata survives restart. A free-form title, conversation or draft stays in memory. [Native activity frame](reviews/phase-02-run-activity.png) · [Provider and persistence decision](adr/0004-bounded-runs-and-local-provider.md)

| Verification | Outcome |
| --- | --- |
| `cargo fmt --all -- --check` and `cargo fmt --manifest-path desktop/Cargo.toml --all -- --check` | Passed |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | Passed |
| `cargo clippy --manifest-path desktop/Cargo.toml --all-targets --features capture --locked --offline -- -D warnings` | Passed |
| `cargo test --workspace --locked --offline` | Ten passed, including seven runtime tests and the HTTP adapter contract |
| `cargo test --manifest-path desktop/Cargo.toml --locked --offline` | 29 passed, including native streaming, scrolling, session switching, Stop and metadata recovery |
| `cargo run --locked --offline -p klyro-cli` | Printed the fixture read, synthetic readiness answer and successful terminal event |
| `cargo build --workspace --release --locked --offline` and `cargo build --release --manifest-path desktop/Cargo.toml --locked --offline` | Both passed |
| `cargo check --manifest-path desktop/Cargo.toml --features hot-reload --locked --offline` | Passed |
| `cargo tree --workspace --locked --offline` | Headless graph is independent of GPUI |
| `cargo run --manifest-path desktop/Cargo.toml --features capture --locked --offline -- --capture <temporary-directory>` | Rendered native frames. After fixing the clipped terminal row, a second capture shows the entire expanded activity list. |

**Live provider limit.** The CLI's opt-in Ollama adapter passed offline HTTP tests. A live model run requires an explicit operator opt-in and a running local model. This review used synthetic data throughout.

**Exact next action:** Owner reviews Phase 02. In **Checkout rollout**, send a prompt and expand **Run activity**. Send another and press Stop. Review ADR 0004 before deciding whether to authorize Phase 03.

## Previous checkpoint — Phase 02 provider transport and native review

The opt-in adapter sends a fixed synthetic question and fixture to a local Ollama endpoint. Its production HTTP connection and decoder passed an in-memory protocol test covering the request, token counts, 401 and redirect responses, malformed and incomplete JSON, and a response over the 32 KiB limit. Both formatting and headless strict Clippy passed. Ten headless tests and the default CLI smoke passed. Live inference has not been exercised.

The native activity disclosure exposed a scrolling regression when a run added its first row. The desktop now requests a bottom scroll when the runtime changes that row.

**Exact next action:** Re-run the native interaction suite, review the native activity frame and verify the optimized build before publishing.

## Previous checkpoint — Phase 02 desktop integration

Desktop Send now runs the shared provider and typed fixture tool. Paragraph events update the originating turn. Stop, session deletion and window teardown cancel in-flight work. Metadata writes run off the UI thread and use a locked, atomically replaced catalog. The native test suite passed all 28 cases, including the saved catalog round trip, privacy exclusions, unreadable-file preservation, simulated clock progression and cancellation after session switching.

**Exact next action:** Verify the opt-in local model HTTP contract and failure cases offline, check release builds and headless independence, then publish the phase review.

## Previous checkpoint — Phase 02 headless runtime

Phase 01.1 is published at `292faa5` on `origin/phase-01-1-session-management`. Phase 02 is on `codex/phase-02-agent-harness`. The CLI and agent crate now share an asynchronous run contract. Six offline runtime tests cover ordering and session/turn correlation, unknown and write tool denial, deadlines inside provider and tool waits, cancellation during a read, step and byte budgets, and credential-shaped output. All eight headless tests passed with `cargo test --workspace --offline`.

**Exact next action:** Route desktop Send and Stop through the runtime, persist only safe session metadata, and exercise the opt-in provider transport against a test server.

## Previous checkpoint — owner authorized Phase 02

On 2026-11-30 the owner accepted advancing from the Phase 01.1 checkpoint and requested publication of the session management branch. Re-ran the locked offline suites on that branch. All 26 desktop and four headless tests passed, including inline references and picker navigation. The review frames and earlier visual limitations remain in the review directory.

**Exact next action:** Publish this checkpoint, then implement the bounded asynchronous runtime in the headless agent crate. Verify cancellation, ordering, timeout and policy denial before connecting the CLI and desktop.

## Previous checkpoint — Phase 01.1 attachment picker keyboard navigation

On `phase-01-1-session-management`, the open picker binds bare Left and Right to its five attachment types. Navigation wraps in both directions and preserves the current query and checked items. Clicks and arrow keys use the same category change and return focus to search. The footer lists the shortcuts.

The focused desktop regression `horizontal_arrows_switch_picker_types_and_keep_the_query` passed. It covers paperclip and @ entry, empty results, type changes with a search in progress, row navigation, selection, Escape and ordinary caret movement after dismissal. Formatting and strict Clippy passed for both workspaces, including desktop lint with the capture feature. All 26 desktop tests and four headless tests passed with locked offline dependencies.

**Exact next action:** In the native preview, open **Context**, enter a search, and press ← or → to change type. Try ↑, ↓ and Enter to pick a result. Phase 01.1 awaits owner review. The changes are local and uncommitted.

## Previous checkpoint — Phase 01.1 inline context references

2026-11-30 · `phase-01-1-session-management` at `f1f279b` · local changes await owner review. Session management, the command palette and settings from the branch are present. The prior staged changes and review frames are preserved.

- Reproduced the reported one-versus-three failure. The test toggled the same filtered log three times. It now verifies those transitions and selects three distinct fixture rows to exercise multi-selection.
- The pinned GPUI Kit textarea inserts an atomic inline tag at the caret. A typed mention returns focus to the sentence on Enter. The paperclip stays open for multiple picks. The editor owns the references, including their exact UTF-8 ranges. Duplicating a draft and sending a prompt preserve the tags alongside any identical plain text. Backspace, undo and picker removal update the draft's attachments.
- Verified on Apple Silicon macOS. Both workspaces passed formatting and strict Clippy, including the desktop capture feature. All 25 desktop tests and four headless tests passed with locked offline dependencies. The optimized desktop build passed. The native capture harness rendered the tagged sentence in the editor and the submitted message beside the simulated deployment evidence. [Draft](reviews/phase-01-1/inline-mention-draft.png) · [Sent message](reviews/phase-01-1/inline-mention-sent.png)

**Exact next action:** In the native preview, type `@`, select `checkout-api`, press Enter and continue with `has a problem`. Send the prompt and review the reference in the conversation. The pending owner review also covers the application surfaces below. Phase 02 requires separate approval.

## Previous handoff — Phase 01.1 application surfaces await owner review

2026-11-30 · `main` · Apple Silicon macOS, Rust 1.100.1. This checkpoint adds session management and search, a command palette, a settings window, native menus, persistent preferences, reusable conversation components and a development component gallery, on top of a desktop architecture reorganized by capability. All work is local and uncommitted.

**Exact next action for the owner:** Run `cargo run --manifest-path desktop/Cargo.toml --locked --offline`. In the sidebar, hover a row for its `⋯` menu and try Rename…, Pin, Duplicate and Delete…; right-click a row for the same commands. Filter with ⌘F. Press ⌘K for the palette and ⌘, for settings. Open the Klyro, Session, Edit and View menus in the menu bar. Record the visual decision here. Phase 02 requires separate approval. [Ten review frames and what each shows](reviews/phase-01-1/README.md)

### What changed

- **Session management.** A session now has a stable `SessionId`, a pinned flag, created and last-active timestamps, and a record shape for Phase 02 persistence. The sidebar groups sessions as Pinned, Today, Yesterday and Older by local calendar day, filters by title, and offers rename in place, duplicate (conversation, evidence and unsent draft), pin and delete behind an alert dialog that names the session. Every command is on the row's `⋯` menu, its context menu, the palette, the Session menu and a key binding.
- **Application surfaces.** A keyboard-first command palette (⌘K), a settings window with eight sections, native Klyro/Session/Edit/View menus, and a development-only component gallery. Appearance, sidebar collapse, inspector visibility and the default agent mode persist to a `key = value` file in the platform's application-support directory.
- **Conversation.** Findings are Markdown with fenced code, rendered by the Kit text view. Recorded tool calls are fixture data with what each read returned and how long it took. A turn reports reading, answering and stopped states, and a reply carries copy and re-read actions; copying reports itself in a toast.
- **Architecture.** `desktop/src/main.rs` went from 1,253 lines to 48. The desktop is organized by capability with a GPUI-free `SessionStore` that owns ordering, grouping, filtering and the session transitions. No desktop file now exceeds about 475 lines. See [ADR 0003](adr/0003-desktop-feature-modules.md) and [docs/architecture.md](architecture.md).

### Verification on 2026-11-30

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed |
| `cargo test --workspace` | Passed, 4 headless tests |
| Desktop `cargo clippy --all-targets -- -D warnings`, with and without `--features capture` | Passed |
| `cargo test --manifest-path desktop/Cargo.toml --offline` | Passed, 22 tests: 13 UI integration tests and 9 unit tests |
| `cargo build --manifest-path desktop/Cargo.toml --offline --release` | Passed |
| Review frames | Ten Metal renders of the production windows, written by the committed capture harness |

New coverage: session pin/rename/duplicate/delete through the real views, the filter and its empty state, the record Phase 02 persists, the palette opening and running a command, the settings and gallery windows opening once each, and pure tests for grouping, ordering, delete hand-over, the rename rules and the preferences file.

### Limits

- macOS on Apple Silicon only. Linux, Windows and a full VoiceOver walkthrough remain unverified.
- The native menu bar cannot appear in a rendered frame; it was exercised by running the application.
- Sessions, drafts and evidence stay in memory. Only presentation preferences are written to disk.
- `chrono` is now a direct desktop dependency for local calendar days. It was already compiled in this graph through GPUI, so the dependency tree gains no new crate.

## Current handoff — Phase 01.1 awaits owner visual review

2026-11-30 · `main` · Apple Silicon macOS. This checkpoint includes the Phase 00 baseline, both Cargo lockfiles, the native Phase 01 shell, the composer and context picker, the development watcher, and the Phase 01.1 design revisions. The implementation, tests and review frames are in Git. Model execution and infrastructure evidence are local fixtures.

**Exact next action for the incoming agent:** Run `just dev`, click **New session**, send two short messages, then choose **Checkout rollout** inside that thread. Compare the expanded sidebar and collapsed rail, confirm both messages remain visible and check that the source opens in the evidence inspector. Record the owner's visual decision here. Phase 02 requires separate approval. [Two-message thread](reviews/design-excellence/revised-followup.png) · [Collapsed rail](reviews/design-excellence/revised-followup-rail.png) · [Selected sample](reviews/design-excellence/revised-followup-sample.png)

- The owner flagged a misaligned pencil and repeated missing-snapshot replies in fresh conversations. The revision uses the same Kit button for sidebar actions, aligns chat and composer, and keeps the sample choice in the active conversation. Moving the scrollbar overlay outside the content fixed a clipped first message. In the final Metal frames the pencil and message glyph centers are within 0.25 logical px in both sidebar modes.
- Both locked offline test suites passed again at handoff, with four headless tests and ten desktop tests. The revision also passed formatting, strict Clippy and the optimized desktop build. Coverage includes the two-message flow at 1120 × 720 and 800 × 480. Linux, Windows and a full VoiceOver walkthrough remain unverified. [Design review](reviews/phase-01-design-excellence.md) · [Engineering audit and verification commands](reviews/phase-01-final-audit.md)
- The shell and transcript live in `desktop/src/main.rs` and `desktop/src/session.rs`. Shared navigation and theme live in `desktop/src/ui.rs`. The regression is `new_chat_alignment_and_sample_selection` in `desktop/src/tests.rs`. On a fresh checkout, see the [skill setup](skills.md) and [desktop launch instructions](../README.md#desktop-development). The rebuild fallback restarts the process and clears its in-memory sessions.

## Prior checkpoint — Phase 01.1 first visual review

2026-11-30, main at b4ae923, local working tree uncommitted. Three design passes refined the native workspace, agent conversation and composer, context picker and evidence inspector. The final review includes fourteen final state captures and five intermediate frames.

The native shaping probe confirmed both bundled typefaces. After the final accessibility change, the release tree added two tool buttons and their labels on expansion and removed all six nodes on collapse. Four headless tests, eight desktop tests, both strict Clippy runs, formatting checks and the release build passed. The native desktop was launched with the development command. The Impeccable launcher could not write its home cache, so the installed design references and existing project context supplied the review guidance. Cross-platform rendering and a full VoiceOver walkthrough remain unverified.

**Exact next action:** Owner reviews Checkout rollout in the native app, opens its tool calls and Context picker, and compares the compact and light frames in the [design sprint review](reviews/phase-01-design-excellence.md). Record visual approval or request revisions here. Phase 02 awaits separate approval.

## Prior checkpoint — Phase 01 final audit awaiting owner review

2026-11-30, Apple Silicon macOS. Local main and fetched origin/main are at b4ae923. The existing Phase 00 and Phase 01 changes and the audit fixes remain uncommitted. Phase 02 awaits separate approval.

- Read all nine requested project skills and checked their source records. Compared production controls to Kit 0.12.0 and the native shell to the original Klyro design export.
- Fixed duplicate accessibility identities, field names and focus treatment. Verified the macOS tree, real picker search and tab roles, disabled Send, transcript text and inspector navigation. Migrated inspector tabs and properties to Kit controls.
- Reviewed the baseline and two design iterations. Final native frames cover normal and minimum window sizes, picker, tooltip and light/dark appearances.
- Verified an in-process 15 to 22 pt size patch with the same PID, editor, session and draft. A larger edit crashed its native child. The launcher detected the real crash and automatically opened the normal Klyro build under watchexec. The restart path loses volatile state.
- Strict Clippy, formatting, four headless tests, six desktop interaction tests, both debug builds and the optimized desktop build passed. The ordinary release dependency graph excludes the development patch client.
- Limits: Linux, Windows and a full VoiceOver walkthrough remain unverified. The transcript is in-memory and unvirtualized. The exact next action is owner review of the workspace, attachment picker and inspector in the running native preview.

[Final engineering and design audit](reviews/phase-01-final-audit.md) · [Workspace](reviews/screenshots/after-workspace.png) · [Picker](reviews/screenshots/after-picker.png)

## Prior checkpoint — contextual attachments ready for owner review

Phase 01 remains at the review boundary. The native macOS app is running under DX with the shared ContextPicker and local fixture data. Open **Context** or type **@** in Checkout rollout, search and attach several references, then dismiss the picker to review the chips. This is the owner's next action.

- Verified `just dev` on Apple Silicon and confirmed a live patch dylib in the original process after a render edit. The default Cargo dependency graph excludes Subsecond and DX client packages. Tested the watchexec fallback using the same launcher in an isolated Rust fixture: saving source rebuilt it and changed the child PID from 89947 to 89970.
- Core and desktop formatting and strict Clippy passed. Four core tests and five desktop interaction tests passed offline. Desktop checks cover anchored geometry, mention and slash handling, search by source, category filtering, multi-selection, chip removal, empty results, mock failure/retry, Escape dismissal and the submitted references.
- Reviewed [the native picker](screenshots/phase-01-context-picker.png) and [the 800 × 480 picker](screenshots/phase-01-context-picker-compact.png) after removing the duplicate selected marker and tightening row spacing. Each is an offscreen Metal frame of the production views.
- Workflow instructions are in README.md. The simulator stores only reference metadata and keeps recents per session. Linux and Windows launch paths remain unverified. Changes are local and uncommitted on `main` at `b4ae923`.

## Follow-up milestones

Existing session-local composers and all previous uncommitted changes are present on main at b4ae923. The attachment and mention routes currently stage plain strings. Replace them with one searchable, multi-select Kit popover and metadata-only references; keep slash skills separate. The pinned gpui-pre 0.3.15 source already starts Subsecond for debug assertions and the hot-reload feature on supported hosts. Kit 0.12.0 does not forward that feature. Next action: compile the opt-in development feature, exercise the picker and verify the native dev launch paths.

### Picker and development launch checkpoint

The shared popover compiles. Both entry points use the same multi-select command list and pass only typed references to the simulated turn. The three existing desktop interaction tests pass with the updated mention flow. The desktop lockfile resolves GPUI's Subsecond and DX protocol dependencies at 0.7.10. Installed the checksum-verified matching CLI, just and watchexec locally. The first native DX build is underway. Next action: verify multi-select, failure recovery and chip removal, capture native picker frames and exercise an in-process patch.

### Native preview checkpoint

DX launched the native macOS bundle. A render edit in context_picker.rs produced a Subsecond patch in 2.97 s. PID 89501 remained connected to 127.0.0.1 and loaded the generated patch dylib in-process. The first Metal screenshots exposed a duplicate checkmark and overly tall rows. Kept the Kit selection marker, removed redundant padding and increased the compact list height. Next action: verify final captures, restart fallback, release dependency graph and both workspaces.

## Prior checkpoint — Phase 01 ready for owner review

The refined desktop is running on Apple Silicon macOS. Local `main` and fetched `origin/main` point to `b4ae923`. Phase 00 and 01 changes remain uncommitted. The next action is the owner's visual review of Checkout rollout, the composer and the inspector. Phase 02 requires separate approval.

| Verified on 2026-11-30 | Evidence |
| --- | --- |
| Skill installation | The default project installer exited successfully. All seven installed core source records matched their pinned repository, commit and directory. All nine requested entry points and their Markdown-linked references exist locally. Emil also mentions an optional sibling `../choreograph/SKILL.md` in prose. The lockfile does not include it. This UI uses immediate state transitions. |
| Core workspace | `cargo fmt --all`, Clippy with all targets and warnings denied, and all four workspace tests passed. The CLI returned the synthetic nine-of-ten result offline. |
| Desktop package | `cargo fmt --manifest-path desktop/Cargo.toml`, locked offline Clippy with all targets and warnings denied, and all three desktop interaction tests passed. The final `cargo run --manifest-path desktop/Cargo.toml --locked --offline` launched the native app. |
| Interaction coverage | Search and select Swift, confirm unavailable reasoning effort, navigate filtered mentions, attach a skill, compose a multiline turn, stop and switch sessions while the timer is pending. The original session, focus, scroll, retry and splitter checks pass. |
| Visual review | Reviewed actual GPUI frames rendered offscreen with macOS Metal. The [workspace](screenshots/phase-01-workspace.png), [composer with attachment and suggestions](screenshots/phase-01-composer.png), [running state](screenshots/phase-01-running.png) and [800 × 480 layout](screenshots/phase-01-compact.png) use the production views. The [baseline](screenshots/klyro-phase-01-gpui-kit.png) remains available for comparison. |

The attachment picker offers synthetic sample files. Providers, progress and context estimates are local fixtures. Linux, Windows, screen readers and a light appearance remain unverified. An earlier preview window may still be open alongside the final build to preserve its in-memory session.

## Refinement milestones

Fetched origin/main at b4ae923. The local Kit migration and earlier work are preserved. Reviewed the original Klyro design export, its wordmark, investigation workspace, sidebar and PromptInput, plus the pinned design skills. The baseline capture shows a note field, equally prominent headings, no visible tool trace and a static evidence column.

Plan: keep the tested session and splitter behavior, bring the original brand into the sidebar, group the mock tool read with its finding, expose evidence details on demand and give each session a reusable Kit composer with its own draft, settings and staged context. Verify local execution, cancellation, menus, keyboard and narrow layout. Capture Metal frames, critique them and repeat before review. Next action: implement the composer and fixture-driven workspace.

### Skill and baseline review

Ran the default `python3 scripts/install-skills.py` successfully after inspecting its source and pinned upstream material. Verified the seven installed SOURCE.txt records against the lock file. Read the nine requested SKILL.md files from the project directory. The GPUI guides call for retained input state, native selectors and predictable keyboard dismissal. Impeccable and Taste favor a single reading order from question through evidence; the old shell gives its largest type to navigation. Unslop and Emil favor fewer boundaries, consistent icon size and immediate focus feedback; the old Send affordance competes with a full-width bright input ring. The Klyro skills require mock provenance, native rendering and interaction checks. Rust Best Practices favors a typed run state, borrowed fixtures and focused regression tests. Next action: implement and exercise those changes in the existing desktop package.

### Implementation checkpoint

The desktop shell now uses one retained AgentComposer per session. The Kit textarea, native searchable model select, capability-driven effort and mode selects, fixture pickers, removable context, send/stop and mock usage indicator are connected. The conversation renders local read, response and stopped states. The resource inspector has resource/event views; both trace rows open it. The first desktop interaction test passed with the new composer, including draft retention, retry, narrow-window scrolling and drag resizing. Next action: inspect native frames, refine geometry and add regression coverage for model capabilities, prompt completion and stop.

### Native review and correction

The first Metal frames exposed missing Lucide glyphs and a blank wordmark. Switched to Kit's full native asset catalog and waited for image decoding before capture. Removed the extra toolbar wrap, aligned suggestions to their labels, softened the focused editor outline and exposed individual replica states. The next frame showed the exported wordmark, attachment controls, resource menu and inspector at their intended sizes. A keyboard test caught Enter inserting a newline before mention confirmation and arrow keys moving the caret. The composer now handles GPUI input actions before the editor for an active completion, while Shift+Enter still inserts a newline. The model search and stop tests passed after the fix. Next action: capture the final build, verify both Cargo packages and leave the app available for owner review.

## Prior Kit migration checkpoint

**Phase 01 — Native desktop shell is ready for review.** The owner approved the GPUI Kit migration on 2026-11-30. Local `main` fast-forwarded from `a2c4542` to `b4ae923`. Both phases' uncommitted files and verification evidence were backed up before synchronization.

**Next action.** Review the migrated desktop with `cargo run --manifest-path desktop/Cargo.toml --locked --offline` and review [ADR 0002](adr/0002-adopt-gpui-kit.md). Phase 02 awaits separate approval.

The original shell already used gpui-component 0.5.1 for its composer, buttons and splitter. Now `gpui-kit` 0.12.0 is the desktop's direct dependency and owns bootstrap, the window root and icons. The shared UI layer maps the existing palette through `Theme::update`, including the primary button, focus ring and splitter. Views use Kit buttons, input, labels, alerts, scrollbars and resizable panels. Session rows use Kit buttons to preserve keyboard activation. The transcript and evidence still use GPUI layout. The ADR documents these choices and the resolved versions.

| Check on Apple Silicon, macOS 26.5, Rust 1.100.1 | Result |
| --- | --- |
| `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` | Passed. All four headless unit tests passed. |
| `cargo run --locked --offline -p klyro-cli` | Passed and reported nine of ten simulated workloads healthy. |
| Desktop `cargo fmt -- --check` and `cargo clippy --all-targets --locked --offline -- -D warnings` | Passed using `--manifest-path desktop/Cargo.toml`. |
| `cargo test --manifest-path desktop/Cargo.toml --locked --offline` | The GPUI interaction test passed. It verified Tab and Shift-Tab, shortcuts, note submission, splitter drag, wheel scrolling and scroll-to-bottom at the minimum window size, switching sessions, restoring a draft and loading/error recovery. |
| `cargo tree --manifest-path desktop/Cargo.toml --locked --offline -e normal --depth 2` | Confirmed GPUI Kit as the direct dependency, with Base and Component 0.12.0 and GPUI Pre 0.3.15 below it. The root tree contains four local crates. |
| `cargo run --manifest-path desktop/Cargo.toml --locked --offline` | Built and launched in a macOS graphical session. |

The macOS Metal offscreen renderer produced screenshots from the migrated production views and default Kit assets. The [checkout investigation](screenshots/klyro-phase-01-gpui-kit.png) shows the Volt primary button and focus ring. The [worker error](screenshots/klyro-phase-01-gpui-kit-error.png) shows Kit's Alert and icon. Before-migration capture timed out in native app inspection, so only the owner-observed baseline and the after screenshots are available. Linux, Windows and screen reader behavior await verification. App-specific menus and dialogs are outside the existing shell.

Phase 00 and 01 implementation, both lockfiles, documentation, ADRs and screenshots are local and uncommitted. The checked-out commit is `b4ae923`, tracking `origin/main`.

## Verified local baseline — 2026-11-30

| Command | Result on Apple Silicon, macOS 26.5, stable Rust/Cargo 1.100.1 |
| --- | --- |
| `cargo fmt --all` followed by `cargo fmt --all -- --check` | Passed after formatting agent, cli and genui. |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed without warnings. |
| `cargo test --workspace` | 4 passed, 0 failed. Covers the agent step budget, destructive tool denial, policy and malformed tables. |
| `cargo generate-lockfile --offline` | Generated a v4 lockfile containing the four local crates. The README's locked Clippy and test commands also passed. |
| `cargo run --locked --offline -p klyro-cli` | Exited 0. Requested `demo.cluster`, emitted `SIMULATED: 9/10 workloads healthy` and answered that one synthetic workload was unhealthy. |

The first pass exposed two Cargo manifest warnings. All four package manifests now inherit the existing Rust 1.85 minimum. The unused CLI dependency on genui and its workspace dependency entry were removed. Genui remains an independent workspace member. README documents the toolchain, linker and launch commands.

All changes are local and uncommitted: the lockfile, manifests, rustfmt changes and project documentation. Local verification covers Apple Silicon on the toolchain above. Rust 1.85 itself and Windows were untested. The Ubuntu run below covers the starting commit. Installer verification covers source inspection and list mode only.

## Foundation inspection — 2026-11-30

- On `main` at `a2c4542`, the initial `cargo fmt --all -- --check` exited 1 with formatting differences in agent, cli and genui. The checkout had no Cargo.lock.
- Reviewed `skills.lock.json` and `scripts/install-skills.py`. The installer checks the fetched revision, skips existing destinations and copies skill folders with provenance. `python3 scripts/install-skills.py --list` exited 0 and listed 14 pinned sources. No packs were selected for installation.
- `gh run list --repo yonigofman/klyro-harness --workflow ci.yml --limit 5` returned four successful runs, including the [Ubuntu run for the starting commit](https://github.com/yonigofman/klyro-harness/actions/runs/46457864070).

## Inspection checkpoint — 2026-11-30

- `git status --short --branch` showed a clean `main` at `a2c4542`, matching the local `origin/main` reference. Staged and unstaged diffs were empty before this checkpoint.
- Inspected all four crates. The CLI uses a synthetic read-only tool, and the workspace contains four unit tests covering the step budget, destructive tool denial, the read-only policy and malformed table rows.
- The Ubuntu CI workflow runs Clippy and workspace tests.

## Headless baseline at Phase 00

- Rust workspace contains agent, policy, genui and cli crates.
- Synchronous offline agent demo and basic validation/policy tests exist.
- At Phase 00, the implementation covered only the headless scaffold.
- Four custom Klyro skills and Emil design engineering are tracked. Other upstream skill directories are pinned for local installation; installation has not been verified.
- Design tokens are provisional. Original Claude export is not committed.

## Phase log

| Phase | State | Evidence |
| --- | --- | --- |
| 00 | Baseline and lockfile committed | See verified local baseline above. |
| 01 | Final audit submitted for owner review | Kit component inventory, seven native review frames, six desktop tests, accessibility inspection, state-preserving patch and restart fallback. |
| 01.1 | Awaiting owner visual review | See the current handoff and revised native frames above. |
| 02 | Planned | Pending |
| 03 | Planned | Pending |
| 04 | Planned | Pending |
| 05 | Planned | Pending |
| 06 | Deferred | Pending |
| 07 | Deferred | Pending |

## Checkpoint template (update during work, not just at phase end)

- Phase / date / branch / commit or PR:
- Active task and approval scope:
- Working tree / uncommitted changes:
- Remaining checklist items:
- Implemented:
- Commands and results:
- Screenshots or demo evidence:
- Decisions / ADRs:
- Blockers and remaining work:
- Exact next action / files to inspect:
- Next proposed phase (if complete):

### Phase 01 final audit in progress — 2026-11-30

Audited the installed project skills and pinned sources, located the original design export, and captured native baseline frames in docs/reviews/screenshots. macOS accessibility inspection of a temporary instrumented desktop process exposed a duplicate node panic. The first hot-patch attempt lost that process before its edit and does not count as a successful patch. Next action: isolate the accessibility failure, repeat the live edit with retained draft, and revise and verify the inspector, typography and theme before owner review. Local implementation remains uncommitted.

### Final audit milestone — native fixes and live patch evidence

Moved inspector tabs and metadata to Kit TabBar and DescriptionList. Applied both original brand palettes, restored selector focus outlines, bounded the conversation measure and scoped the shared Kit Label identities. Repeating the macOS accessibility inspection on Worker restarts now exposes the active session, textarea with draft, and three selectors without a panic. The five pre-existing desktop tests passed after the migration.

DX produced two distinct results. Patching copy in a large render path terminated the child with SIGSEGV and left the server running. A leaf RenderOnce edit from 15 to 22 pt painted the new heading in the same PID 20745, with editor EntityId(22v1), active Worker restarts session and identical draft. Next action: finish regression tests and screenshot review, verify the crash fallback and release build, then publish the component inventory.

## Phase 01.1 — iteration log

Pass 1 aligned the shell headers, added manual rail collapse, bundled the licensed brand fonts and moved the answer before its per-session tool disclosure. All six desktop interaction tests passed. Metal snapshots under reviews/design-excellence/pass1-* show both disclosure states. A native shape probe for “Rollout 503” resolved Instrument Sans (73.388 pt) and JetBrains Mono (92.4 pt) at size 14. Next action: integrate prompt controls and strengthen the resource inspection hierarchy, then review selected and narrow states.

Phase 01.1 pass 2: the composer now owns both settings and actions inside one boundary. The inspector pairs readiness counts with discrete segments and a textual degraded state. All six desktop tests passed. The picker and two-chip frames showed the lower toolbar anchor covering the draft. Next action: re-anchor at the attachment row, handle zero sessions, distinguish running and completed turns, and verify all requested states in the final pass.


Phase 01.1 pass 3: the upper picker anchor keeps the draft visible. Empty workspace creation and per-session disclosure retention now have regression tests. The light selected-tab rule uses the darker Volt ink. The release accessibility tree was checked before, during and after expanding the tool rows. Final verification and the exact next action are recorded in the current checkpoint above.
