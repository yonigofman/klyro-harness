# 0006. Temporary ChatGPT sessions in the desktop

Status: implemented for owner review.

The owner authorized subscription-backed ChatGPT as a separate follow-up to Phase 03 and chose temporary threads. The headless runtime continues to accept providers through its Rust trait. The Codex adapter has no GPUI dependency.

## Account and model discovery

Klyro launches the official Codex app server over private child-process stdio. Codex manages browser sign-in, account credentials and logout in a dedicated profile beside Klyro preferences. The desktop reads account state and a paginated model catalog. The provider supplies model display names, invocation identifiers, default selection and supported reasoning levels. The same catalog populates Settings and the composer. Only Offline demo uses a built-in model list.

## What crosses the boundary

A send starts an ephemeral thread in an empty temporary directory with the selected model, no model fallback, no execution environment, no approval, and a filesystem-deny and network-disabled tool profile. Klyro checks the effective thread settings before sending content. Provider authentication and inference require an internet connection. The adapter rejects server requests to execute tools or supply credentials. Stop drops the local connection and terminates its child process. It provides no guarantee about provider-side billing or data retention.

The request includes the current prompt and explicitly selected records from the fixed synthetic catalog. Deployments carry recorded readiness, logs carry a bounded event summary and metrics carry a recorded reading. File and namespace references supply metadata. Repeated mentions share a single record. The app does not open local files, upload images or read clusters on this path. Recent history is limited to six successful ChatGPT exchanges from the same in-memory session and 12 KiB of previous text. The runtime applies its content filter and a 32 KiB cumulative budget. The local run has a 120-second deadline.

The adapter emits answer deltas as Markdown. Klyro renders a local placeholder for remote images. Interactive replica tables belong to the recorded demo investigation. Existing Codex chats are never listed or resumed. Klyro persists only its allowlisted session metadata and preferences.

## Verification

Local protocol tests cover authentication, limits, interruption, denied server requests and message correlation. The native composer test exercises the provider picker, searches a paginated catalog, changes reasoning effort, attaches a deployment and checks the exact outbound request. The installed Codex CLI 0.171.0 browser-start handshake was verified with an isolated profile. An authenticated, account-specific inference check requires the owner's sign-in. [Codex App Server protocol](https://developers.openai.com/codex/app-server)
