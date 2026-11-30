//! Application start-up: the component library, the Klyro theme, the keymap,
//! the native menus and the window this binary opens.
//!
//! Feature behaviour lives in the feature modules. This layer only composes
//! them, so a new surface is registered in one obvious place.
use crate::actions::{
    self, DeleteSession, DuplicateSession, FindSession, NewSession, NextSession, OpenGallery,
    OpenSettings, PreviousSession, Quit, RenameSession, ToggleAppearance, ToggleCommands,
    ToggleEvidence, TogglePin, ToggleSidebar,
};
use crate::prefs::Preferences;
use crate::ui;
use crate::workspace::Workspace;
use gpui_kit::{
    App, AppContext as _, Bounds, Menu, MenuItem, OsAction, TitlebarOptions, Window, WindowBounds,
    WindowOptions, px, size,
};

/// Prepares the application: Kit, theme, fonts, keymap, menus and the global
/// commands that do not belong to one window.
pub fn init(cx: &mut App) {
    gpui_kit::init(cx);
    cx.set_global(crate::providers::LaunchProvider(
        crate::providers::Provider::Demo,
    ));
    // Start from preferences that are never written. `main` replaces them
    // with the stored ones, so a test or the gallery leaves no file behind.
    crate::prefs::install(Preferences::in_memory(), cx);
    ui::install(cx);
    actions::bind(cx);
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_action(|_: &OpenGallery, cx| crate::gallery::open(cx));
    cx.set_menus(menus());
}

/// Restores the saved appearance before the first frame.
pub fn apply_preferences(cx: &mut App) {
    let mode = crate::prefs::get(cx).appearance();
    ui::apply_mode(mode, cx);
}

fn menus() -> Vec<Menu> {
    use gpui_kit::component::input::{Copy, Cut, Paste, Redo, SelectAll, Undo};
    vec![
        Menu::new("Klyro").items([
            MenuItem::action("Settings…", OpenSettings),
            MenuItem::separator(),
            MenuItem::action("Component gallery…", OpenGallery),
            MenuItem::separator(),
            MenuItem::action("Quit Klyro", Quit),
        ]),
        Menu::new("Session").items([
            MenuItem::action("New session", NewSession),
            MenuItem::separator(),
            MenuItem::action("Rename…", RenameSession),
            MenuItem::action("Pin", TogglePin),
            MenuItem::action("Duplicate", DuplicateSession),
            MenuItem::action("Delete…", DeleteSession),
            MenuItem::separator(),
            MenuItem::action("Find a session", FindSession),
            MenuItem::action("Next session", NextSession),
            MenuItem::action("Previous session", PreviousSession),
        ]),
        Menu::new("Edit").items([
            MenuItem::os_action("Undo", Undo, OsAction::Undo),
            MenuItem::os_action("Redo", Redo, OsAction::Redo),
            MenuItem::separator(),
            MenuItem::os_action("Cut", Cut, OsAction::Cut),
            MenuItem::os_action("Copy", Copy, OsAction::Copy),
            MenuItem::os_action("Paste", Paste, OsAction::Paste),
            MenuItem::os_action("Select all", SelectAll, OsAction::SelectAll),
        ]),
        Menu::new("View").items([
            MenuItem::action("Command palette", ToggleCommands),
            MenuItem::separator(),
            MenuItem::action("Session sidebar", ToggleSidebar),
            MenuItem::action("Evidence inspector", ToggleEvidence),
            MenuItem::separator(),
            MenuItem::action("Switch appearance", ToggleAppearance),
        ]),
    ]
}

pub fn window_options(cx: &App) -> WindowOptions {
    let bounds = Bounds::centered(None, size(px(1120.), px(720.)), cx);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(800.), px(480.))),
        titlebar: Some(TitlebarOptions {
            title: Some("Klyro".into()),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// Opens the workspace window with the saved preferences applied.
pub fn open(prefs: Preferences, cx: &mut App) {
    use crate::providers::{LaunchProvider, Provider};
    let demo = std::env::args_os().any(|a| a == "--demo");
    cx.set_global(LaunchProvider(if demo {
        Provider::Demo
    } else {
        Provider::ChatGpt
    }));
    crate::prefs::install(
        if demo {
            Preferences::in_memory()
        } else {
            prefs
        },
        cx,
    );
    apply_preferences(cx);
    let empty = std::env::args_os().any(|arg| arg == "--empty-workspace");
    gpui_kit::open_window(window_options(cx), cx, |window: &mut Window, cx| {
        cx.new(|cx| Workspace::launch(empty, window, cx))
    })
    .expect("open Klyro window");
}
