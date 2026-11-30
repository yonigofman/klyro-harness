---
name: klyro-agent-harness
description: Build provider-neutral agent loops, tools, sessions, streaming and safety controls.
---
Read docs/architecture.md. Keep tools typed and independently testable. Bound steps, outputs and time; support cancellation. Tool risk comes from trusted metadata. Treat tool output as data, redact secrets, and reject unknown tools. Preserve audit events. Never implement production mutations before scoped approval enforcement.
