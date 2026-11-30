# Architecture

## Boundaries

CLI / future GPUI desktop -> agent runtime -> model provider and tool registry -> policy -> infrastructure adapters.
Agent events -> presentation contract -> native renderer.

The current runtime is synchronous and dependency-free for an offline smoke test. Next introduce Tokio, cancellation, bounded streaming events, timeouts and provider adapters. Do not couple the domain to a model SDK.

## Milestones

See docs/ROADMAP.md for the authoritative phased implementation plan and docs/STATUS.md for verified progress. Phase 00 is next.

## Safety

Unknown tools deny by default. Tool risk is assigned by trusted registry metadata, not the model. Mutating and destructive actions are blocked in this scaffold. Real authorization, sandboxing, credential storage and audit persistence are future work.
