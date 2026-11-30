# 4. Share a bounded async runtime and keep the first model adapter local

Date: 2026-11-30

Status: Implemented, proposed for owner review

## Context

The CLI previously ran a synchronous demo. The desktop used separate timers to imitate progress. Phase 02 needs the same cancellation, ordering and read policy at both entry points, with an offline default.

## Decision

`klyro-agent` owns asynchronous provider and tool traits, a typed fixture read and correlated events. Each event carries a session ID, turn number, sequence and step. A run emits one terminal outcome. The desktop supplies a GPUI timer to pace the deterministic fixture provider. This also allows native interaction tests to advance virtual time. The shared deadline uses monotonic time and covers pending provider and tool operations. Providers and tools must yield during I/O.

A run permits 12 steps, 30 seconds and 32 KiB of cumulative question, tool-name, observation and answer data by default. Tool risk belongs to the registered tool. Unknown and write operations produce a denial. A parameterized provider cannot assign its own risk. The runtime hides credential-shaped values before passing a question or reading to the provider and before delivering answer blocks. Errors have fixed public variants. Sensitive session content stays in memory.

The first real adapter is local Ollama over asynchronous HTTP in the CLI. A cloud adapter would require account and secret management for a first inference. The local adapter takes an explicit per-invocation flag and connects to a fixed loopback address. The remote service cannot redirect the client. The local model receives a fixed demo question and one synthetic observation. The adapter requests a completed answer, limits the raw response to 32 KiB, and emits input and output token counts when the server supplies both. The desktop continues to stream paragraphs from the fixture provider. [Ollama chat API](https://docs.ollama.com/api/chat) · [Local API authentication](https://docs.ollama.com/api/authentication)

The disk representation has its own allowlist. It stores session IDs and counters, timestamps, pin and selection state, a known fixture identifier and the fixture read status. A free-form title can contain a prompt, so the restored title uses the recorded fixture or session number. The desktop uses one background writer, an exclusive process lock and atomic file replacement. If the catalog is invalid or another app owns the lock, the window runs in memory and preserves the existing catalog.

## Verification and limits

Headless tests exercise ordered events, cancellation during a read, a stalled provider and tool, denial, byte and step budgets, and redacted errors. An in-memory HTTP peer exercises the production request encoder, connection driver and response decoder, with success, redirects, oversized bodies and malformed replies. Native tests exercise incremental Markdown, session switching, Stop and metadata restoration. No live inference was run. A smoke test requires an operator to deliberately invoke the local adapter with its model already available.
