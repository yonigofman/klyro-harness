//! Klyro — a native AI harness for DevOps investigations.
//!
//! This file is the entry point only. The layers below it are:
//!
//! | Module | Owns |
//! | --- | --- |
//! | [`app`] | start-up: Kit, theme, keymap, native menus, the window |
//! | [`actions`] | every command the window can run, and its shortcut |
//! | [`sessions`] | session domain state and the session collection |
//! | [`workspace`] | the window's surfaces: sidebar, conversation, inspector, palette |
//! | [`composer`], [`context_picker`] | self-contained retained widgets |
//! | [`settings`], [`gallery`] | the settings window and the development gallery |
//! | [`ui`] | design tokens, theme mapping, brand assets, shared wrappers |
//! | [`context`], [`fixtures`], [`prefs`] | context references, mock data, stored preferences |
//!
//! Everything a running Klyro shows is simulated: no model provider, cluster
//! or credential is reachable from this build.
mod actions;
mod app;
#[cfg(feature = "capture")]
mod capture;
mod composer;
mod context;
mod context_picker;
mod conversation;
mod fixtures;
mod gallery;
mod prefs;
mod sessions;
mod settings;
mod ui;
mod workspace;

fn main() {
    #[cfg(feature = "capture")]
    if let Some(dir) = capture_argument() {
        capture::run(dir);
        return;
    }
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
            app::init(cx);
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            app::open(prefs::Preferences::load(), cx);
            cx.activate(true);
        });
}

/// `--capture <dir>` renders the review frames instead of starting a session.
#[cfg(feature = "capture")]
fn capture_argument() -> Option<std::path::PathBuf> {
    let mut args = std::env::args_os();
    while let Some(arg) = args.next() {
        if arg == "--capture" {
            return args.next().map(std::path::PathBuf::from);
        }
    }
    None
}

#[cfg(test)]
mod tests;
