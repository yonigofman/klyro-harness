# Architecture

## Boundaries

CLI / future GPUI desktop -> agent runtime -> model provider and tool registry -> policy -> infrastructure adapters.
Agent events -> presentation contract -> native renderer.

The current runtime is synchronous and dependency-free for an offline smoke test. Next introduce Tokio, cancellation, bounded streaming events, timeouts and provider adapters. Do not couple the domain to a model SDK.

## Milestones

1. Offline agent loop and policy tests (this scaffold).
2. GPUI shell, shared design tokens, session navigation and mock event stream.
3. Read-only kube-rs integration using explicit context/namespace selection; scoped RBAC and redaction.
4. Real model adapters, bounded streaming, cancellation, audit trail.
5. Evaluate A2UI, OpenUI and json-render against native GPUI rendering. Keep the internal component model protocol-neutral.
6. MCP and Agent Skills discovery with explicit trust and permission controls.
7. GitOps change plans and trusted approvals bound to exact action, target, arguments and expiry.

## Safety

Unknown tools deny by default. Tool risk is assigned by trusted registry metadata, not the model. Mutating and destructive actions are blocked in this scaffold. Real authorization, sandboxing, credential storage and audit persistence are future work.
