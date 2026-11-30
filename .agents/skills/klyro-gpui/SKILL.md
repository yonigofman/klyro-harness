---
name: klyro-gpui
description: Implement native Klyro desktop UI, GPUI components, state and keyboard interactions.
---
Read DESIGN.md and docs/architecture.md. Inspect upstream GPUI and gpui-component APIs at the chosen revision. Keep business logic outside views. Implement focus, keyboard shortcuts, loading/error/empty states, virtualization and cancellation where relevant. Never introduce browser-specific APIs or unverified GPUI methods.

GPUI Kit (Longbridge) is the primary component ecosystem. Inspect its pinned coding and design skills and actual APIs. Use gpui-component for standard widgets, gpui-base where supported for custom primitives, and raw GPUI only where appropriate. Use shared Klyro theme tokens and wrappers rather than duplicating widget behavior. When migrating an existing view, inventory controls, preserve interaction and visual direction, replace in small slices, and verify keyboard focus, resizing, scrolling and native rendering. Record justified exceptions and actual build/test results. Follow the Phase 01 completion gate in docs/ROADMAP.md.
