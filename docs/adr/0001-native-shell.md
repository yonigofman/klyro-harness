# ADR 0001 — Isolate the native desktop build

Status: Proposed for Phase 01 review, implemented in the working tree.

Date: 2026-11-30

The CLI and offline tests must remain buildable without graphics dependencies. The desktop therefore has its own Cargo workspace and lockfile under `desktop/`. It uses published GPUI 0.2.2 and gpui-component 0.5.1, the last non-preview component release in the registry index that depends on Zed's published GPUI 0.2.2 line. Later component releases use a different GPUI package. Exact crate pins and Cargo checksums identify the artifacts, including the GPUI release whose VCS metadata marks its source tree dirty.

We compared GPUI's native window, focus and input examples with the component library's Root example and source for input, tab navigation and resizable panels. The component library provides text editing, focus traversal and splitter behavior. Klyro owns the session fixtures and semantic theme. On macOS the `runtime_shaders` feature supports building with Command Line Tools and compiling shaders on the device. The cost is a separate, larger desktop build and a Metal requirement at launch.

The locked desktop build passed on Apple Silicon with Rust 1.100.1. The root workspace can be built and tested independently. Revisit this split when a desktop package needs to share runtime crates. Removing the isolated desktop package and its workspace exclusion restores the headless-only layout.

Sources: [GPUI window example](https://docs.rs/crate/gpui/0.2.2/source/examples/hello_world.rs), [GPUI shader build](https://docs.rs/crate/gpui/0.2.2/source/build.rs), [component example](https://docs.rs/crate/gpui-component/0.5.1/source/README.md), [component panels](https://docs.rs/crate/gpui-component/0.5.1/source/src/resizable/panel.rs).
