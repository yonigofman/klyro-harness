---
name: klyro-gpui
description: Implement native Klyro desktop UI, GPUI components, state and keyboard interactions.
---
Read DESIGN.md and docs/architecture.md. Inspect upstream GPUI and gpui-component APIs at the chosen revision. Keep business logic outside views. Implement focus, keyboard shortcuts, loading/error/empty states, virtualization and cancellation where relevant. Never introduce browser-specific APIs or unverified GPUI methods.
