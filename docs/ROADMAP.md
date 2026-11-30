# Klyro implementation roadmap

Phase 03 is ready for owner review on `codex/phase-03-generative-ui`. Phase 01.1 evidence is in the [review frames](reviews/phase-01-1/README.md), [design sprint review](reviews/phase-01-design-excellence.md) and [engineering audit](reviews/phase-01-final-audit.md). See [development status](STATUS.md). Only phases 00–05 are the MVP. Later phases require explicit review. This document supersedes the older milestone ordering in docs/architecture.md.

## Phase 00 — Foundation validation

**Goal:** Establish a reproducible baseline before feature work.

### Deliverables
- [x] Inspect workspace, current source, Git status and CI. Run formatting, Clippy and tests and fix baseline issues.
- [x] Generate Cargo.lock for the executable workspace and document toolchain and platform prerequisites.
- [x] Commit Cargo.lock with the reviewed Phase 00 changes.
- [x] Inspect skills.lock.json and installer. Verified list mode. Optional installation and associated upstream review were deferred.
- [x] Check existing CI runs and record actual commands and results.

### Acceptance criteria
- [x] cargo fmt --all -- --check passes
- [x] cargo clippy --workspace --all-targets -- -D warnings passes
- [x] cargo test --workspace passes and offline CLI runs
- [x] Known blockers and platform limitations recorded

**Out of scope:** Do not add GPUI, live providers or cluster access yet.

## Phase 01 — Native desktop shell

**Goal:** Build a convincing offline native Klyro application.

### Deliverables
- [x] Inspect current GPUI Kit (Longbridge gpui-kit) and GPUI upstream APIs; select compatible pinned revisions and document the dependency decision. gpui-component is the required default, not merely an option.
- [x] Add desktop and shared klyro-ui/theme modules (or equivalent existing shared module); map Klyro tokens to GPUI Kit's actual theme APIs, preserve core workspace portability and document platform build dependencies.
- [x] Implement compact workspace shell: session sidebar, conversation area, context/connection indicator, composer, resizable optional surface panel; keyboard focus and shortcuts.
- [x] Use DESIGN.md provisional tokens. Include synthetic session/event fixtures, loading/empty/error states and native screenshots when available.

### Acceptance criteria
- [x] Documented desktop launch command works on at least one supported platform or exact blocker recorded
- [x] Headless core tests remain independent of GUI system dependencies
- [x] Keyboard navigation and resizing verified; mock data clearly labeled
- [x] Static components share semantic tokens; no webview or arbitrary model styling

### Phase 01 completion gate — GPUI Kit adoption

Owner-approved follow-up to the existing unpushed desktop implementation. Do not restart the shell from scratch.

- [x] Reconcile local work and latest main documentation; inspect existing Cargo manifests, lockfile, theme and views. Inventory custom standard controls and existing working behavior.
- [x] Read the pinned GPUI Kit coding/design skills and current upstream component examples. Choose compatible GPUI/GPUI Kit dependencies and record exact resolved revisions and platform constraints.
- [x] Initialize the component library using its actual APIs and map existing Klyro semantic tokens to its theme; centralize wrappers and theme in the shared UI layer.
- [x] Replace hand-built standard widgets incrementally with actual gpui-component controls where equivalents exist (composer inputs, buttons, menus/dropdowns, dialogs, lists/tables, scroll areas, resizable panels as applicable). Preserve layout, session behavior, keyboard focus, shortcuts, accessibility and loading/error/empty states.
- [x] Keep custom domain-specific views and raw GPUI only where justified; document exceptions and why gpui-component or gpui-base cannot meet the requirement.
- [x] Verify formatting, lint, headless tests and desktop build/launch; compare before/after native screenshots where possible and test resizing, focus, input, menus and scrolling. Record exact blockers if GUI checks cannot run.
- [x] Confirm library usage in source and record migrated components, exceptions and evidence in STATUS.md.
- [x] Refine Phase 01 against the original design reference and installed core skills. Verify the reusable multiline composer, local model capabilities, context pickers, simulated send/stop, trace and interactive inspector. Review native workspace, composer and compact screenshots after iteration.
- [x] Verify the shared mock context picker, typed attachments, keyboard multi-selection and native review screenshots. Validate the opt-in GPUI hot-reload workflow and restart fallback.
- [x] Complete the final Apple Silicon engineering and design audit, migrate inspector controls, verify native accessibility identities and keyboard flows, and compare both appearances and minimum size. Document development-only patch limits and restart evidence.
- [x] Owner accepted the shell checkpoint for progression to Phase 02.

**Out of scope:** No real model, Kubernetes, terminal execution or final protocol commitment. If original design export is absent, do not invent exact brand assets.

## Phase 01.1 — Design excellence and application completeness

- [x] Research native workspace, command picker, agent and infrastructure inspection references. Reconcile the original Klyro export with the shared theme.
- [x] Ship the two licensed brand fonts, verify native shaping, refine the shell, transcript, composer, picker and inspector, and retain the offline Kit architecture.
- [x] Review three visual passes, both appearances, the minimum window and the complete fixture-state gallery. Verify the desktop interactions, native disclosure accessibility, release build and headless boundary.
- [x] Session management: stable identities, pinning with its own band, recency grouping, rename in place, duplicate, delete behind confirmation, row and context menus, filtering, and independent state when switching.
- [x] Application surfaces: a keyboard-first command palette, a settings window with Appearance, Models, Connections, Agent, Permissions, Skills, MCP Servers and Keybindings, native application menus, consistent toasts, dialogs, tooltips and context menus, and persistent appearance and layout preferences.
- [x] Reusable conversation components: prompt, reply, Markdown and code rendering, collapsible tool calls with execution states and message actions.
- [x] A development-only component gallery for the themed components, variants and interaction states.
- [x] Reorganize the desktop into feature modules with a GPUI-free session store, keeping behaviour, visuals, keyboard interactions and hot reload. Record the architecture in docs/architecture.md and [ADR 0003](adr/0003-desktop-feature-modules.md).
- [x] Keep selected infrastructure references inline through editing, draft duplication and submission. Verified with native interaction tests and draft and sent-message frames.
- [x] Owner accepted the Phase 01.1 checkpoint and authorized Phase 02 on 2026-11-30.

## Phase 02 — Agent harness

**Goal:** Create a provider-neutral asynchronous runtime.

### Deliverables
- [x] Introduce async provider and tool contracts, typed input/output, correlated events and session lifecycle.
- [x] Bound execution by steps, duration, output size and cancellation; surface provider/tool errors without leaking credentials.
- [x] Implement deterministic mock provider plus one real opt-in provider selected through an ADR; local credential handling, redaction and documented data transmission.
- [x] Connect the desktop conversation to streamed mock events and optionally real provider; persist sanitized session metadata locally.

### Acceptance criteria
- [x] Offline tests cover ordering, timeout, cancellation, unknown tools and blocked writes
- [x] Provider errors visible without leaking secrets; no API key required for tests
- [x] No blocking network calls on UI thread
- [x] Real provider smoke test only with explicit credentials/consent; otherwise documented as untested

The desktop streams deterministic fixture runs. The CLI’s opt-in Ollama transport passed offline protocol tests. Live inference awaits operator opt-in. [ADR 0004](adr/0004-bounded-runs-and-local-provider.md) · [Native run activity](reviews/phase-02-run-activity.png)

**Out of scope:** No arbitrary shell tool or destructive operations. Do not claim real provider support if only mocked.

## Phase 03 — Generative UI

**Goal:** Validate a portable component protocol and render it natively.

### Deliverables
- [x] Compare current A2UI, OpenUI, json-render and OpenGenerativeUI source/specs: incremental updates, state, actions, native portability, licensing and complexity. Record ADR with spike evidence.
- [x] Retain internal renderer-neutral typed model; implement chosen adapter only after decision. Support text, metric, table, column and safe selection/action intents.
- [x] Enforce aggregate byte/node/depth limits, schema validation, stable IDs and trusted action routing; reject invalid updates without losing last valid state.
- [x] Implement native component rendering through the same klyro-ui and GPUI Kit primitives/theme used by static views, with fixture-driven examples; add source handles for future live data, not invented metrics. Avoid a parallel widget library.

### Acceptance criteria
- [x] Malformed, oversized and unknown component payloads rejected
- [x] Streaming and update ordering tested; controls send typed intents only
- [x] Offline mock investigation renders interactive native surface
- [x] No generated scripts, shell commands or arbitrary styling

**Owner review** · In Checkout rollout, send a prompt and select the unready replica to inspect its recorded pod evidence. The four-node catalog and both appearances are documented in the [adapter decision](adr/0005-native-result-surfaces.md), [dark capture](reviews/phase-03/replica-inspector.png) and [light capture](reviews/phase-03/replica-inspector-light.png). The owner subsequently approved Phase 04.

**Out of scope:** No broad component catalog or production mutation controls yet.

### Owner-authorized follow-up — ChatGPT subscription

The native composer supports browser sign-in, account-discovered models and reasoning options, and temporary ChatGPT threads. The owner can attach selected synthetic context using the existing picker. Review the account-backed run separately from the offline Phase 03 interactive results. [Subscription decision and verification](adr/0006-chatgpt-subscription.md)

## Phase 04 — Read-only Kubernetes

**Goal:** Connect to real cluster state with explicit scope.

### Deliverables
- [x] Evaluate kube-rs and pinned compatible versions; implement kubeconfig context/namespace selection and explicit connection.
- [x] Read namespaces, workloads, pods, events and bounded logs through typed tools; redact sensitive fields and exclude Secret bodies.
- [x] Use scoped permissions, watch cancellation, rate/output limits, and clear source/time metadata. Never implicitly connect to production.
- [x] Test with mock API or disposable local kind cluster; document minimum RBAC and fixture setup.
- [x] Add the owner-requested TopologyMap, DeploymentHealth, PodGrid and ResourceCard from the Klyro design reference. Bind all four to scoped observations and support an offline preview.

### Acceptance criteria
- [x] No Kubernetes write API exposed; tests verify policy denial
- [x] Context and namespace visible in every investigation
- [x] Unavailable/forbidden resources and disconnect handled
- [x] Fixture tests offline; optional local cluster smoke test documented

**Owner review** · Open **Kubernetes evidence** in a session and choose **Preview recorded rollout**. Compare the four views in the [Phase 04 review](reviews/phase-04/README.md). The optional kind smoke test is documented there. Phase 04 is published on its own branch. The owner approved moving to Phase 05.

**Out of scope:** No cloud credentials, exec, port-forward, write APIs or real production testing.

## Phase 05 — Unified MVP

**Goal:** Deliver an end-to-end native investigation workflow.

### Deliverables
- [x] Wire context attachments and typed tool results into agent sessions.
- [x] Render a workload table, event/log evidence and generated diagnostic summary with source references and freshness.
- [x] Allow safe filters, selection, refresh and session history; live data comes from trusted adapters, not model-generated values.
- [x] Add deterministic demo scenario and optional real read-only cluster walkthrough.

**Owner review.** Try the recorded Checkout rollout, or attach a Deployment from a read-only scope and ask why its rollout is stalled. Confirm the send and compare the returned assessment with the timestamped **Kubernetes evidence**. Auto connection is available from the default-context form. [Phase 05 status](STATUS.md) · [Scope and evidence policy](adr/0009-scoped-investigation-tools.md)

### Acceptance criteria
- [x] User can investigate a simulated unhealthy workload end to end from desktop
- [x] Read-only cluster path exercised end to end against a mock API. The optional live-cluster walkthrough is documented.
- [x] Evidence and inference clearly distinguished; missing data explicit
- [x] Regression tests and native screenshots or documented platform blocker

**Out of scope:** MVP stops here. No automatic remediation.

## Phase 06 — Extensibility

**Goal:** Add integrations deliberately after MVP acceptance.

### Deliverables
- [ ] Implement MCP client with explicit server trust, capability discovery, scoped permissions, timeouts and cancellation.
- [ ] Implement Agent Skills discovery with metadata, opt-in loading and no implicit script execution.
- [ ] Add Prometheus read-only metrics, then GitOps/CI adapters one at a time; bind native surfaces to trusted queries.

### Acceptance criteria
- [ ] Untrusted server and skill content cannot override policy
- [ ] Integration failures isolated; offline fixtures available
- [ ] Each adapter has scoped permissions and documented setup

**Out of scope:** Require user review of new external access. No unrestricted shell execution.

## Phase 07 — Security and distribution

**Goal:** Prepare a safe usable release.

### Deliverables
- [ ] Threat model tool execution, prompt injection, credentials, data egress and generated UI.
- [ ] Implement trusted approval design bound to exact target, arguments, actor and expiry; mutation support requires separate user approval and tests.
- [ ] Document platform support, package binaries, dependency/license inventory, accessibility and performance checks.

### Acceptance criteria
- [ ] Release checklist and threat model reviewed
- [ ] No secrets in logs or repository; policy cannot be bypassed through generated UI
- [ ] Platform artifacts built and smoke-tested where supported; limitations documented

**Out of scope:** No production writes until separately authorized; no assumed license for the project.
