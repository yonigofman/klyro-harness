# Klyro implementation roadmap

Status: owner reports Phase 01 near completion locally; remote implementation and check results remain unverified. Phase 01 GPUI Kit adoption is the current completion gate. See docs/STATUS.md. Only phases 00–05 are the MVP. Later phases require explicit review. This document supersedes the older milestone ordering in docs/architecture.md.

## Phase 00 — Foundation validation

**Goal:** Establish a reproducible baseline before feature work.

### Deliverables
- [ ] Inspect workspace, current source, Git status and CI. Run formatting, Clippy and tests; fix baseline issues without unrelated refactors.
- [ ] Commit Cargo.lock for the executable workspace; document toolchain and platform prerequisites.
- [ ] Inspect skills.lock.json and installer. Review selected upstream skill contents before optional installation; no upstream script execution.
- [ ] Check existing CI runs if available; record actual commands and results.

### Acceptance criteria
- [ ] cargo fmt --all -- --check passes
- [ ] cargo clippy --workspace --all-targets -- -D warnings passes
- [ ] cargo test --workspace passes; offline CLI runs
- [ ] Known blockers and platform limitations recorded

**Out of scope:** Do not add GPUI, live providers or cluster access yet.

## Phase 01 — Native desktop shell

**Goal:** Build a convincing offline native Klyro application.

### Deliverables
- [ ] Inspect current GPUI Kit (Longbridge gpui-kit) and GPUI upstream APIs; select compatible pinned revisions and document the dependency decision. gpui-component is the required default, not merely an option.
- [ ] Add desktop and shared klyro-ui/theme modules (or equivalent existing shared module); map Klyro tokens to GPUI Kit's actual theme APIs, preserve core workspace portability and document platform build dependencies.
- [ ] Implement compact workspace shell: session sidebar, conversation area, context/connection indicator, composer, resizable optional surface panel; keyboard focus and shortcuts.
- [ ] Use DESIGN.md provisional tokens. Include synthetic session/event fixtures, loading/empty/error states and native screenshots when available.

### Acceptance criteria
- [ ] Documented desktop launch command works on at least one supported platform or exact blocker recorded
- [ ] Headless core tests remain independent of GUI system dependencies
- [ ] Keyboard navigation and resizing verified; mock data clearly labeled
- [ ] Static components share semantic tokens; no webview or arbitrary model styling

### Phase 01 completion gate — GPUI Kit adoption

Owner-approved follow-up to the existing unpushed desktop implementation. Do not restart the shell from scratch.

- [ ] Reconcile local work and latest main documentation; inspect existing Cargo manifests, lockfile, theme and views. Inventory custom standard controls and existing working behavior.
- [ ] Read the pinned GPUI Kit coding/design skills and current upstream component examples. Choose compatible GPUI/GPUI Kit dependencies and record exact resolved revisions and platform constraints.
- [ ] Initialize the component library using its actual APIs and map existing Klyro semantic tokens to its theme; centralize wrappers and theme in the shared UI layer.
- [ ] Replace hand-built standard widgets incrementally with actual gpui-component controls where equivalents exist (composer inputs, buttons, menus/dropdowns, dialogs, lists/tables, scroll areas, resizable panels as applicable). Preserve layout, session behavior, keyboard focus, shortcuts, accessibility and loading/error/empty states.
- [ ] Keep custom domain-specific views and raw GPUI only where justified; document exceptions and why gpui-component or gpui-base cannot meet the requirement.
- [ ] Verify formatting, lint, headless tests and desktop build/launch; compare before/after native screenshots where possible and test resizing, focus, input, menus and scrolling. Record exact blockers if GUI checks cannot run.
- [ ] Confirm actual library usage in source, not just a Cargo dependency or theme declaration. Update STATUS.md with migrated components, remaining exceptions and evidence. Obtain review before Phase 02.

**Out of scope:** No real model, Kubernetes, terminal execution or final protocol commitment. If original design export is absent, do not invent exact brand assets.

## Phase 02 — Agent harness

**Goal:** Create a provider-neutral asynchronous runtime.

### Deliverables
- [ ] Introduce async provider and tool contracts, typed input/output, correlated events and session lifecycle.
- [ ] Bound execution by steps, duration, output size and cancellation; surface provider/tool errors without leaking credentials.
- [ ] Implement deterministic mock provider plus one real opt-in provider selected through an ADR; local credential handling, redaction and documented data transmission.
- [ ] Connect the desktop conversation to streamed mock events and optionally real provider; persist sanitized session metadata locally.

### Acceptance criteria
- [ ] Offline tests cover ordering, timeout, cancellation, unknown tools and blocked writes
- [ ] Provider errors visible without leaking secrets; no API key required for tests
- [ ] No blocking network calls on UI thread
- [ ] Real provider smoke test only with explicit credentials/consent; otherwise documented as untested

**Out of scope:** No arbitrary shell tool or destructive operations. Do not claim real provider support if only mocked.

## Phase 03 — Generative UI

**Goal:** Validate a portable component protocol and render it natively.

### Deliverables
- [ ] Compare current A2UI, OpenUI, json-render and OpenGenerativeUI source/specs: incremental updates, state, actions, native portability, licensing and complexity. Record ADR with spike evidence.
- [ ] Retain internal renderer-neutral typed model; implement chosen adapter only after decision. Support text, metric, table, column and safe selection/action intents.
- [ ] Enforce aggregate byte/node/depth limits, schema validation, stable IDs and trusted action routing; reject invalid updates without losing last valid state.
- [ ] Implement native component rendering through the same klyro-ui and GPUI Kit primitives/theme used by static views, with fixture-driven examples; add source handles for future live data, not invented metrics. Avoid a parallel widget library.

### Acceptance criteria
- [ ] Malformed, oversized and unknown component payloads rejected
- [ ] Streaming and update ordering tested; controls send typed intents only
- [ ] Offline mock investigation renders interactive native surface
- [ ] No generated scripts, shell commands or arbitrary styling

**Out of scope:** No broad component catalog or production mutation controls yet.

## Phase 04 — Read-only Kubernetes

**Goal:** Connect to real cluster state with explicit scope.

### Deliverables
- [ ] Evaluate kube-rs and pinned compatible versions; implement kubeconfig context/namespace selection and explicit connection.
- [ ] Read namespaces, workloads, pods, events and bounded logs through typed tools; redact sensitive fields and exclude Secret bodies.
- [ ] Use scoped permissions, watch cancellation, rate/output limits, and clear source/time metadata. Never implicitly connect to production.
- [ ] Test with mock API or disposable local kind cluster; document minimum RBAC and fixture setup.

### Acceptance criteria
- [ ] No Kubernetes write API exposed; tests verify policy denial
- [ ] Context and namespace visible in every investigation
- [ ] Unavailable/forbidden resources and disconnect handled
- [ ] Fixture tests offline; optional local cluster smoke test documented

**Out of scope:** No cloud credentials, exec, port-forward, write APIs or real production testing.

## Phase 05 — Unified MVP

**Goal:** Deliver an end-to-end native investigation workflow.

### Deliverables
- [ ] Wire context attachments and typed tool results into agent sessions.
- [ ] Render a workload table, event/log evidence and generated diagnostic summary with source references and freshness.
- [ ] Allow safe filters, selection, refresh and session history; live data comes from trusted adapters, not model-generated values.
- [ ] Add deterministic demo scenario and optional real read-only cluster walkthrough.

### Acceptance criteria
- [ ] User can investigate a simulated unhealthy workload end to end from desktop
- [ ] Read-only cluster path demonstrated where environment permits
- [ ] Evidence and inference clearly distinguished; missing data explicit
- [ ] Regression tests and native screenshots or documented platform blocker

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
