//! Appearance and workspace layout preferences, persisted beside the user's
//! other application support files.
//!
//! Session metadata lives in a separate, versioned file beside preferences.
//!
//! The file is a short `key = value` list rather than a serialized structure:
//! it stays readable, needs no schema migration for a renamed field, and an
//! unknown or malformed line is ignored instead of discarding the rest.
use gpui_kit::component::ThemeMode;
use gpui_kit::{App, BorrowAppContext as _, Global};
use std::path::Path;
use std::path::PathBuf;

/// Preferences live as a GPUI global so every surface — the workspace, the
/// settings window and Kit's own setting fields, which read and write through
/// `&App` — resolves one value instead of keeping copies that drift.
impl Global for Preferences {}

/// Installs the preferences this run uses. Start-up installs the in-memory
/// defaults, so a test or the gallery never reads or writes the user's file;
/// `main` then replaces them with the saved ones.
pub fn install(prefs: Preferences, cx: &mut App) {
    cx.set_global(prefs);
}

pub fn get(cx: &App) -> &Preferences {
    cx.global::<Preferences>()
}

/// Changes a preference and writes the file. A change that leaves every value
/// as it was writes nothing, so repeatedly opening the inspector does not
/// rewrite the file.
pub fn update(cx: &mut App, change: impl FnOnce(&mut Preferences)) {
    cx.update_global::<Preferences, ()>(|prefs, _| {
        let before = prefs.clone();
        change(prefs);
        if *prefs != before {
            prefs.save();
        }
    });
}

#[derive(Clone, Debug, PartialEq)]
pub struct Preferences {
    /// Where the file lives. `None` keeps everything in memory, which is what
    /// tests and the component gallery use.
    path: Option<PathBuf>,
    dark: bool,
    sidebar_collapsed: bool,
    inspector_visible: bool,
    agent_mode: String,
    approved_default_context: Option<String>,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            path: None,
            dark: true,
            sidebar_collapsed: false,
            inspector_visible: true,
            agent_mode: crate::composer::DEFAULT_MODE.to_owned(),
            approved_default_context: None,
        }
    }
}

impl Preferences {
    /// Reads the saved preferences, falling back to the defaults for anything
    /// missing or unreadable.
    pub fn load() -> Self {
        let Some(path) = location() else {
            return Self::default();
        };
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        Self::parse(Some(path), &text)
    }

    /// Applies a preferences file to the defaults. An unknown key or a
    /// malformed line is skipped so the rest of the file still applies.
    fn parse(path: Option<PathBuf>, text: &str) -> Self {
        let mut prefs = Self {
            path,
            ..Self::default()
        };
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "appearance" => prefs.dark = value != "light",
                "sidebar_collapsed" => prefs.sidebar_collapsed = value == "true",
                "inspector_visible" => prefs.inspector_visible = value != "false",
                "agent_mode" => prefs.set_agent_mode(value),
                "approved_default_context"
                    if value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit()) =>
                {
                    prefs.approved_default_context = Some(value.to_owned());
                }
                _ => {}
            }
        }
        prefs
    }

    /// Preferences that are never written, for tests and the gallery.
    pub fn in_memory() -> Self {
        Self::default()
    }

    pub fn appearance(&self) -> ThemeMode {
        if self.dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        }
    }

    pub fn is_dark(&self) -> bool {
        self.dark
    }

    pub fn sidebar_collapsed(&self) -> bool {
        self.sidebar_collapsed
    }

    pub fn inspector_visible(&self) -> bool {
        self.inspector_visible
    }

    pub fn set_appearance(&mut self, dark: bool) {
        self.dark = dark;
    }

    pub fn set_sidebar_collapsed(&mut self, collapsed: bool) {
        self.sidebar_collapsed = collapsed;
    }

    pub fn set_inspector_visible(&mut self, visible: bool) {
        self.inspector_visible = visible;
    }

    /// The agent mode a new session starts in.
    pub fn agent_mode(&self) -> &str {
        &self.agent_mode
    }

    pub fn set_agent_mode(&mut self, mode: &str) {
        if crate::composer::MODES.contains(&mode) {
            self.agent_mode = mode.to_owned();
        }
    }

    pub fn approved_default_context(&self) -> Option<&str> {
        self.approved_default_context.as_deref()
    }

    pub fn approve_default_context(&mut self, fingerprint: Option<String>) {
        self.approved_default_context = fingerprint;
    }

    /// Writes the file. A failure is not worth interrupting the session for,
    /// so the preference stays in memory for this run.
    fn save(&self) {
        let Some(path) = self.path.as_ref() else {
            return;
        };
        let body = format!(
            "# Klyro preferences\nappearance = {}\nsidebar_collapsed = {}\ninspector_visible = {}\nagent_mode = {}\napproved_default_context = {}\n",
            if self.dark { "dark" } else { "light" },
            self.sidebar_collapsed,
            self.inspector_visible,
            self.agent_mode,
            self.approved_default_context().unwrap_or_default()
        );
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, body);
    }

    pub fn session_metadata_path(&self) -> Option<PathBuf> {
        self.path
            .as_ref()
            .map(|p| p.with_file_name("sessions-v1.json"))
    }

    /// The file this instance writes to.
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Preferences stored at an explicit path, for tests of the file format.
    #[cfg(test)]
    pub fn at(path: PathBuf) -> Self {
        Self {
            path: Some(path),
            ..Self::default()
        }
    }
}

/// The per-user preferences file for this platform.
fn location() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let base = if cfg!(target_os = "macos") {
        home?.join("Library/Application Support/Klyro")
    } else if cfg!(target_os = "windows") {
        PathBuf::from(std::env::var_os("APPDATA")?).join("Klyro")
    } else {
        match std::env::var_os("XDG_CONFIG_HOME") {
            Some(config) => PathBuf::from(config).join("klyro"),
            None => home?.join(".config/klyro"),
        }
    };
    Some(base.join("preferences.conf"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_memory_preferences_never_touch_the_disk() {
        let mut prefs = Preferences::in_memory();
        prefs.set_appearance(false);
        prefs.save();
        assert!(!prefs.is_dark());
        assert!(prefs.path().is_none());
    }

    #[test]
    fn an_unknown_agent_mode_is_rejected() {
        let mut prefs = Preferences::in_memory();
        prefs.set_agent_mode("Investigate");
        prefs.set_agent_mode("Nonsense");
        assert_eq!(prefs.agent_mode(), "Investigate");
    }

    #[test]
    fn an_unknown_or_malformed_line_leaves_the_defaults_in_place() {
        let prefs = Preferences::parse(None, "nonsense\nunknown = 3\nappearance = light\n");
        assert!(!prefs.is_dark());
        assert!(prefs.inspector_visible(), "the default survives a bad file");
    }

    #[test]
    fn a_written_file_round_trips_through_the_reader() {
        let path = std::env::temp_dir().join(format!("klyro-prefs-{}.conf", std::process::id()));
        let mut prefs = Preferences::at(path.clone());
        prefs.set_appearance(false);
        prefs.set_sidebar_collapsed(true);
        prefs.set_inspector_visible(false);
        prefs.set_agent_mode("Plan");
        prefs.save();

        let text = std::fs::read_to_string(&path).expect("preferences were written");
        let restored = Preferences::parse(Some(path.clone()), &text);
        assert!(!restored.is_dark());
        assert!(restored.sidebar_collapsed());
        assert!(!restored.inspector_visible());
        assert_eq!(restored.agent_mode(), "Plan");
        let _ = std::fs::remove_file(path);
    }
}
