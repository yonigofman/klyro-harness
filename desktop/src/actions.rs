//! Every command the window can run, and the keys bound to it.
//!
//! Actions live here rather than next to their handlers so the palette, the
//! native menus, the keymap and the views all name one command, and so a
//! shortcut appears in exactly one place.
use gpui_kit::{App, KeyBinding};

gpui_kit::actions!(
    klyro,
    [
        PreviousAttachmentType,
        NextAttachmentType,
        /// Move focus to the prompt editor of the active session.
        FocusComposer,
        /// Show or hide the evidence inspector.
        ToggleEvidence,
        /// Collapse the session sidebar to its icon rail, or expand it.
        ToggleSidebar,
        /// Switch between the dark and light appearance.
        ToggleAppearance,
        /// Start a new session.
        NewSession,
        /// Move to the previous session in sidebar order.
        PreviousSession,
        /// Move to the next session in sidebar order.
        NextSession,
        /// Rename the active session in place.
        RenameSession,
        /// Pin or unpin the active session.
        TogglePin,
        /// Copy the active session, its conversation and its draft.
        DuplicateSession,
        /// Ask to delete the active session.
        DeleteSession,
        /// Move focus to the sidebar's session filter.
        FindSession,
        /// Open or close the command palette.
        ToggleCommands,
        /// Open the settings window.
        OpenSettings,
        /// Open the development component gallery.
        OpenGallery,
        /// Leave Klyro.
        Quit
    ]
);

/// A chord on the platform's primary modifier, as GPUI spells it.
#[cfg(target_os = "macos")]
macro_rules! chord {
    ($keys:literal) => {
        concat!("cmd-", $keys)
    };
}
#[cfg(not(target_os = "macos"))]
macro_rules! chord {
    ($keys:literal) => {
        concat!("ctrl-", $keys)
    };
}

pub const COMPOSER_KEY: &str = chord!("l");
pub const EVIDENCE_KEY: &str = chord!("shift-e");
pub const NEW_SESSION_KEY: &str = chord!("n");
pub const FIND_SESSION_KEY: &str = chord!("f");
pub const SIDEBAR_KEY: &str = chord!("b");
pub const PALETTE_KEY: &str = chord!("k");
pub const SETTINGS_KEY: &str = chord!(",");
pub const QUIT_KEY: &str = chord!("q");
pub const RENAME_SESSION_KEY: &str = "f2";
pub const NEXT_SESSION_KEY: &str = "ctrl-pagedown";
pub const PREVIOUS_SESSION_KEY: &str = "ctrl-pageup";

/// The shortcuts this build binds, as the settings window and the palette
/// present them. One list keeps a command's key in a single place.
pub const KEYMAP: &[(&str, &str)] = &[
    ("Command palette", PALETTE_KEY),
    ("New session", NEW_SESSION_KEY),
    ("Find a session", FIND_SESSION_KEY),
    ("Rename session", RENAME_SESSION_KEY),
    ("Next session", NEXT_SESSION_KEY),
    ("Previous session", PREVIOUS_SESSION_KEY),
    ("Focus the prompt", COMPOSER_KEY),
    ("Toggle the sidebar", SIDEBAR_KEY),
    ("Toggle the inspector", EVIDENCE_KEY),
    ("Settings", SETTINGS_KEY),
    ("Session actions menu", "shift-f10"),
    ("Quit", QUIT_KEY),
];

/// Binds the window's commands. The `Klyro` context is the workspace root, so
/// a binding only fires while the workspace has focus.
pub fn bind(cx: &mut App) {
    // Match the focused search input at its own keymap depth while this picker is open.
    let attachment_picker = Some("ContextPicker || (ContextPicker > Input)");
    cx.bind_keys([
        KeyBinding::new("left", PreviousAttachmentType, attachment_picker),
        KeyBinding::new("right", NextAttachmentType, attachment_picker),
        KeyBinding::new(PREVIOUS_SESSION_KEY, PreviousSession, Some("Klyro")),
        KeyBinding::new(NEXT_SESSION_KEY, NextSession, Some("Klyro")),
        KeyBinding::new(COMPOSER_KEY, FocusComposer, Some("Klyro")),
        KeyBinding::new(EVIDENCE_KEY, ToggleEvidence, Some("Klyro")),
        KeyBinding::new(SIDEBAR_KEY, ToggleSidebar, Some("Klyro")),
        KeyBinding::new(NEW_SESSION_KEY, NewSession, Some("Klyro")),
        KeyBinding::new(FIND_SESSION_KEY, FindSession, Some("Klyro")),
        KeyBinding::new(RENAME_SESSION_KEY, RenameSession, Some("Klyro")),
        KeyBinding::new(PALETTE_KEY, ToggleCommands, Some("Klyro")),
        KeyBinding::new(SETTINGS_KEY, OpenSettings, None),
        KeyBinding::new(QUIT_KEY, Quit, None),
    ]);
}
