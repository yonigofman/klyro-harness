# Klyro Harness

An AI-native infrastructure workspace for DevOps engineers. Local-first Rust runtime, native GPUI desktop client, model-agnostic agents and declarative generative UI.

## Getting started

The headless workspace uses Rust 2024 and declares Rust 1.85 as its minimum. Use a stable Rust toolchain with Cargo, rustfmt and Clippy (see `rust-toolchain.toml`) and a system linker. On macOS, the Xcode Command Line Tools provide the linker. On Linux, use a C toolchain such as Ubuntu's `build-essential`.

With the toolchain installed, run the baseline checks and demo from the repository root.

    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets --locked -- -D warnings
    cargo test --workspace --locked
    cargo run --locked --offline -p klyro-cli

The default CLI run uses synthetic data and works offline. It prints the ordered run events and answer. Offline runs have a 12-step limit, a 30-second deadline and a 32 KiB cumulative data budget.

### Optional local model

With Ollama running locally and `gemma3:1b` already installed, this command opts in to sending the built-in demo question and one synthetic workload observation to `127.0.0.1:11434/api/chat`.

    cargo run --locked --offline -p klyro-cli -- --ollama-local

The adapter uses the installed model and the local API without credentials. The CLI reports token counts when Ollama returns them. The adapter has offline HTTP contract coverage. Live inference awaits an operator smoke test. [Runtime and provider decision](docs/adr/0004-bounded-runs-and-local-provider.md)

## ChatGPT in the native desktop

Launch with `cargo run --manifest-path desktop/Cargo.toml --locked` on a Metal-capable Mac. Install the official Codex CLI and choose **Sign in with ChatGPT** in Klyro. Finish sign-in in the browser and return to the composer. Klyro uses its own Codex profile. The model picker and reasoning choices come from the account's model catalog.

Type `@` or click **Context** and select **checkout-api**, then ask why the rollout is waiting. Sending shares your prompt, selected sample observations and eligible recent exchanges from this session with OpenAI. A deployment includes recorded readiness and pod names, a log includes a short recorded event, and a metric includes a sample reading. Files and namespaces carry reference metadata only. Text pasted or typed into the editor is also part of your prompt.

Each send starts a temporary Codex thread. Follow-ups can include the last six successful ChatGPT exchanges in the open Klyro session, up to 12 KiB of previous text. Free-form conversations stay in Klyro memory until you quit. The account connection can survive restarts. Replies stream as Markdown. Image and local file uploads, live cluster reads and model-generated interactive results are outside the subscription adapter's current capabilities. [Subscription adapter decision](docs/adr/0006-chatgpt-subscription.md)

## Read-only Kubernetes evidence

In a session, open **Kubernetes evidence** from the network icon in the header. Choose **Preview recorded rollout** to try the topology, rollout health, pod grid and resource summary with sample data. Click a pod in either the map or grid to inspect its state.

In **Kubernetes evidence**, click **Use current context** to load the machine's `KUBECONFIG` or `~/.kube/config` and preselect the current context and namespace. Enter a path and click **Load contexts** to use a different trusted kubeconfig. Review the displayed scope, then choose **Connect read-only**. Choose **Connect and use for new sessions** to remember the current default. New sessions connect automatically only while the context, namespace, API endpoint and trust settings still match. Turn this off under **Settings → Connections**. Select a deployment to see its controller ownership, rollout counts, pods and events. Select a pod and container for recent logs. **Watch rollout** listens for a change from the displayed snapshot for up to 12 seconds. Stop or disconnect cancels the request. The panel displays the selected context, namespace and observation time.

Use a least-privilege credential for the selected namespace. The kubeconfig needs an HTTPS API endpoint and embedded token or client certificate credentials. For a disposable kind cluster, the operator can make a flattened kubeconfig from the trusted context, as described in the [Phase 04 review](docs/reviews/phase-04/README.md). After connecting, return to the composer and type `@` or click **Context** to search matching Deployment and Pod names in the connected namespace. Refresh the picker data with **Refresh resources** in Kubernetes evidence. Each session has its own active scope. A ChatGPT send in a connected session asks before sharing Kubernetes results. Ask how many Deployments are in the namespace without attaching anything. To investigate a rollout, tag its Deployment. Kubernetes reads appear as native evidence below the model assessment, with their context, namespace and timestamp. For a tagged single-container Pod, the agent can also request counts of recognized patterns in recent logs. Raw logs, event messages and resource contents stay on the desktop.

## Offline native desktop demo

From a macOS graphical session on a Metal-capable Mac with Command Line Tools and stable Rust, launch the separate desktop workspace. The first build needs network access to fetch the locked dependencies. Subsequent launches can use `--offline`.

    cargo run --manifest-path desktop/Cargo.toml --locked -- --demo

The `--demo` launch opens the sample sessions with in-memory preferences. In the ordinary app, choose **Offline demo** in the provider selector to use fixture replies in an existing session.

Open **Checkout rollout**, expand **2 recorded tool calls** and click `deployment.get` or `events.list` to inspect its local evidence. Drag the inspector divider to resize it. **Worker restarts** demonstrates error recovery with **Reload sample**. Click **New session** to start a conversation. Its first prompt becomes the title. Choose a recorded sample in the thread, type its workload name, or attach its deployment with @ to inspect the fixture in that session.

To try an interactive result, open **Checkout rollout** and send **Which replica failed its readiness check?** The local run first shows a readiness count, then a table of three recorded pods. Select **checkout-api-9db2** to see its namespace and the recorded HTTP 503 probe failure. Select **checkout-api** in the inspector to return to the deployment. [Dark appearance](docs/reviews/phase-03/replica-inspector.png) · [Light appearance](docs/reviews/phase-03/replica-inspector-light.png)

The agent composer accepts multiline prompts. Enter sends, Shift+Enter inserts a line and Escape closes suggestions or stops a simulation from the editor. Type `@`, choose a sample workload and press Enter to insert its tag at the caret. Continue the sentence, for example `@checkout-api has a problem`. Type `/` for skills and commands. The paperclip opens **Attach context** above the composer. Use ← and → to cycle through All, Files, Resources, Logs and Metrics while keeping your search and attachments. Use ↑ and ↓ to move between results, Enter to toggle one and Escape to return to the draft. Recent selections stay within the session. Worker restarts includes a recoverable mock catalog read failure. Backspace immediately after a tag removes that occurrence. Toggling a checked resource off in the paperclip picker removes its occurrences from the draft. Search the mock model picker for **Swift** to try a model with fixed reasoning. Each session retains its draft, controls and conversation until the app closes. On restart, Klyro restores session IDs, the selected session, pins, activity dates and known fixture links from `sessions-v1.json` beside preferences. Free-form titles, prompts, drafts and replies stay in memory. Restored sessions use their fixture name or session number.

### Managing sessions

The sidebar groups sessions as Pinned, Today, Yesterday and Older. Hover a row for its `⋯` menu, or right-click it, for **Rename…**, **Pin**, **Duplicate** and **Delete…**. A duplicate copies the conversation, the attached evidence and the unsent draft. Deleting asks first and names the session. Rename edits the title in place: Enter commits, Escape discards. The field under **New session** filters the list.

Press ⌘/Ctrl K for the command palette, which lists every session command, every workspace command and every open session with its shortcut. ⌘/Ctrl , opens the settings window: Appearance, Keybindings, Models, Agent, Skills, Connections, Permissions and MCP Servers. Appearance, the sidebar and inspector defaults and the agent mode persist between runs; the sections a later phase owns say so and stay disabled.

Tab and Shift-Tab navigate controls. On macOS, ⌘L focuses the prompt, ⇧⌘E toggles the inspector, ⌘B toggles the sidebar, ⌘N creates a session, ⌘F finds one and F2 renames the current one. Other platforms use Ctrl for those shortcuts. Ctrl+Page Up and Ctrl+Page Down switch sessions, and Shift+F10 opens the focused row's menu. The desktop uses Longbridge GPUI Kit 0.12.0. See the [session sidebar](docs/reviews/phase-01-1/sessions-grouped.png), the [command palette](docs/reviews/phase-01-1/command-palette.png) and the [settings window](docs/reviews/phase-01-1/settings-appearance.png).

## Desktop development

Run `just dev` from the repository root. It launches the native GPUI window and watches the desktop package. Open a session, leave a draft in the editor and change a size or spacing inside a small render component. A 15 to 22 pt inspector heading edit was verified on Apple Silicon with the same editor and process. Supported edits refresh in the same process and retain the draft, selection and session state. Changes to struct layout, initialization, dependencies or captured callbacks can require a restart.

Install the local tools once. On macOS, use `brew install just watchexec` and install the official **dx 0.7.10** binary for your architecture on PATH. Cargo also supports `cargo install dioxus-cli --version '=0.7.10' --locked`. The picker, composer and renderer remain native Rust. [DX 0.7.10 releases](https://github.com/DioxusLabs/dioxus/releases/tag/v0.7.10)

The development command runs the following from `desktop/`:

    dx serve --addr 127.0.0.1 --hot-patch --platform desktop --renderer native --features hot-reload --bin klyro-desktop --locked --interactive false

GPUI Kit 0.12.0 resolves gpui-pre 0.3.15. The backend includes the Subsecond render boundaries and dev-server client from Zed's GPUI hot reload work. The optional Cargo feature enables them on the existing backend. GPUI activates the client only with debug assertions on supported platforms. Ordinary builds and `cargo build --release --manifest-path desktop/Cargo.toml --locked` omit the feature and its dependencies. [Upstream implementation](https://github.com/zed-industries/zed/pull/65738)

The launcher recognizes macOS, Linux and Windows POSIX shells (MSYS/MinGW). Only Apple Silicon macOS was exercised. DX 0.7.10 can also crash while loading a patch to a larger view. If the host or installed DX version is unsupported, DX exits with an error, or its log reports a native child crash, the launcher uses watchexec to rebuild and restart on changes to Rust sources, assets, the manifest or the lockfile. Use `just dev-watch` directly when an edit requires a fresh process. A restart clears in-memory conversation content and restores saved session metadata. Ctrl+C stops the active development command. Both recipes also run directly through `scripts/dev.sh` and `scripts/dev.sh --watch`.

### Component gallery and review frames

A development build includes a component gallery — the tokens, typography, button variants, interaction states and inputs on their own, in either appearance. Open it from the Klyro menu, or from the command palette. Release builds exclude it.

Re-render the review frames from the real windows with the capture feature:

    cargo run --manifest-path desktop/Cargo.toml --offline --features capture -- --capture docs/reviews/phase-01-1

## Architecture

The desktop is organized by capability: `app`/`actions`/`prefs` for the application lifecycle, `sessions` for the domain, `workspace` for the window's surfaces, `conversation`/`composer`/`context_picker` for reusable components, `settings` and `gallery` for the other windows, `ui` for tokens and theme, and `fixtures` for every mock value. See [docs/architecture.md](docs/architecture.md) and [ADR 0003](docs/adr/0003-desktop-feature-modules.md).

- agent: bounded execution loop and provider/tool contracts
- policy: read-only default; mutations are blocked until trusted approval infrastructure exists
- genui: typed presentation contract independent of the renderer
- cli: executable demo
- desktop: native GPUI Kit conversation shell with ChatGPT and offline demo providers
- crates/codex: headless ChatGPT subscription transport
- crates/kubernetes: scoped, read-only Kubernetes client and evidence types

Read AGENTS.md before implementing features. A read-only Kubernetes investigation with a native UI is the MVP target. The current desktop reads its evidence from local fixtures.

## Coding agent skills

The repository includes custom skills plus a pinned third-party skill pack. See [docs/skills.md](docs/skills.md) for installation and review guidance.

    python3 scripts/install-skills.py --list
    python3 scripts/install-skills.py

## Development handoff

Start with [Coding agent handoff](docs/AGENT_HANDOFF.md), [product brief](docs/PRODUCT.md), [roadmap](docs/ROADMAP.md) and [current status](docs/STATUS.md).

Use Codex, Claude Code or another coding agent with repository access. Resume from docs/STATUS.md and the current Git working tree; no vendor-specific conversation history is required.
