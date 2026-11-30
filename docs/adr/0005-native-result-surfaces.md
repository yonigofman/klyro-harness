# 5. Render a bounded json-render catalog in GPUI

Status: Implemented in Phase 03 and awaiting owner review

## Decision

Use the flat json-render spec and a restricted SpecStream adapter. Each run owns one surface. A provider step frames a revision as complete newline-delimited patch operations. The host applies the entire revision to a candidate, validates the resulting tree, then publishes it. The catalog contains plain text, a column, a source-bound metric and a source-bound selectable table. The host supplies data and routes selection to the replica inspector. The decoder and domain model live in Rust, independently of GPUI.

## Upstream comparison

| Candidate | Incremental updates, state and actions | Native fit and implementation cost |
| --- | --- | --- |
| A2UI, Apache-2.0 | Separate surface lifecycle, component updates and data model updates. Events and catalog functions can refer to model paths. | Native renderers are a design goal. A faithful implementation needs lifecycle, binding and catalog negotiation beyond this single-result slice. [Protocol](https://github.com/a2ui-project/a2ui/blob/6330c2171384c33561b871286da7f5204a8a29f4/specification/v1_0/docs/a2ui_protocol.md) |
| OpenUI, MIT | Streaming parser resolves named statements, partial syntax, reactive variables and registered action calls. | A Rust renderer is possible. Implementing language parsing, reconciliation and expression evaluation would dominate this phase. [Language](https://github.com/thesysdev/openui/blob/2b0887f4e0295b7c57c8698778b1bc057711698d/spec/language.md) |
| json-render, Apache-2.0 | JSONL patches address stable element keys. The catalog defines props and actions. The wider ecosystem supports reactive state and bindings. | Its root, element map and patch paths map directly into typed Rust. A custom native catalog needs no JavaScript runtime. [Core and patch examples](https://github.com/vercel-labs/json-render/blob/372ae4f487d02bd2f591e94a84527de40f3938df/packages/core/README.md) |
| OpenGenerativeUI (now OpenIntelligentUI), MIT | Streams a sandboxed web document. Local controls run inside the iframe and can send selected values to the host. Each output is its own artifact. | The renderer needs a browser, scripts and a host bridge. Its trust boundary conflicts with Klyro’s native component catalog. [Implementation](https://github.com/CopilotKit/OpenIntelligentUI/tree/8391a94c1c3939c679e40ddd7bfc08a9ef690e70) |

## Spike and compatibility

The checkout investigation uses the upstream `add /root` and `add /elements/<id>` shapes. Revision one publishes a heading and readiness binding. Revision two replaces the column’s child list and adds the replica table atomically. Only a complete frame becomes visible. Revisions start at one and advance contiguously. A rejected revision leaves its number available for a corrected retry.

This is a catalog-specific SpecStream subset. The frame revision and atomic grouping belong to Klyro’s transport. IDs are ASCII identifiers. State expressions, remote URLs, client-defined styles, arbitrary actions and general JSON Patch operations are outside the accepted schema. Widget state and fixture selection belong to the native session. Future data adapters can implement the same two source handles inside their authorized scope.

## Implementation evidence

The adapter accepts at most 16 KiB across accepted revisions, 32 elements and eight levels. The runtime also charges rejected frames against its run-wide step and byte budgets. A column can refer only to reachable, uniquely parented catalog elements. Text is plain, bounded to 256 bytes and checked after decoding for credential markers. Metrics and tables identify a trusted source. Only the host can supply values and rows.

The native renderer uses the shared typography and readiness labels, a GPUI Kit table and a labeled Kit button for each pod. A local fixture contains at most three rows in this slice. A selection can open the inspector only while its session, turn, revision, table binding and recorded pod still match. Tests exercise a real row click, stale selections, cancellation between revisions, rollback, ordering and malformed input. No live provider or cluster participated. [Two revision fixtures](../../crates/genui/fixtures) · [Native result in dark appearance](../reviews/phase-03/replica-inspector.png) · [Light appearance](../reviews/phase-03/replica-inspector-light.png)
