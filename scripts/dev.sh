#!/bin/sh
set -eu
cd "$(dirname "$0")/../desktop"

watch() {
    if ! command -v watchexec >/dev/null; then
        echo "Install watchexec to rebuild and restart Klyro on save." >&2
        exit 1
    fi
    echo "Klyro dev: rebuilding and restarting on save (session state resets)." >&2
    exec watchexec --restart --watch src --watch assets --watch Cargo.toml --watch Cargo.lock --watch ../crates/agent --watch ../crates/policy --watch ../crates/genui -- cargo run --locked
}

case "${1:-}" in
    --watch) watch ;;
    "") ;;
    *) echo "Usage: scripts/dev.sh [--watch]" >&2; exit 2 ;;
esac
case "$(uname -s)" in Darwin|Linux|MINGW*|MSYS*) ;; *) watch ;; esac
case "$(dx --version 2>/dev/null || true)" in
    "dioxus 0.7.10 "*) ;;
    *) echo "Matching dx 0.7.10 unavailable." >&2; watch ;;
esac

trap 'exit 130' INT
trap 'exit 143' TERM
echo "Klyro dev: native GPUI with Subsecond." >&2
if python3 ../scripts/watch-dx.py dx serve --addr 127.0.0.1 --hot-patch --platform desktop --renderer native --features hot-reload --bin klyro-desktop --locked --interactive false; then
    exit 0
else
    status=$?
    case "$status" in 130|143) exit "$status" ;; esac
    echo "dx exited with status $status; switching to the restart watcher." >&2
    watch
fi
