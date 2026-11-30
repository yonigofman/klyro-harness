# Klyro Harness

An AI-native infrastructure workspace for DevOps engineers. Local-first Rust runtime, native GPUI desktop client, model-agnostic agents and declarative generative UI.

## Getting started

Install stable Rust, then run:

    cargo run -p klyro-cli
    cargo test --workspace

The initial demo is offline and uses synthetic data. No credentials or cluster access are required.

## Architecture

- agent: bounded execution loop and provider/tool contracts
- policy: read-only default; mutations are blocked until trusted approval infrastructure exists
- genui: typed presentation contract independent of the renderer
- cli: executable demo
- desktop: planned GPUI client; see docs/architecture.md

Read AGENTS.md before implementing features. The first milestone is a read-only Kubernetes investigation with a native UI. No real provider, GPUI renderer or Kubernetes adapter is implemented yet.

## Coding agent skills

The repository includes custom skills plus a pinned third-party skill pack. See [docs/skills.md](docs/skills.md) for installation and review guidance.

    python3 scripts/install-skills.py --list
    python3 scripts/install-skills.py

## Development handoff

Start with [Coding agent handoff](docs/AGENT_HANDOFF.md), [product brief](docs/PRODUCT.md), [roadmap](docs/ROADMAP.md) and [current status](docs/STATUS.md). Phase 00 is next.

Use Codex, Claude Code or another coding agent with repository access. Resume from docs/STATUS.md and the current Git working tree; no vendor-specific conversation history is required.
