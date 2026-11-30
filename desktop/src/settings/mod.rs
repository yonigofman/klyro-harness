//! The settings window.
//!
//! Appearance, layout and the default agent mode are live and persist through
//! [`crate::prefs`]. Everything a future phase owns — model providers, cluster
//! connections, permissions, skills and MCP servers — is shown as unavailable
//! with the reason, so this window never implies a capability the build does
//! not have.
use crate::actions;
use crate::composer::{MODES, SAMPLE_MODELS};
use crate::prefs;
use crate::ui;
use gpui_kit::assets::IconName as Glyph;
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, Sizable,
    button::Button,
    description_list::DescriptionList,
    empty::Empty,
    h_flex,
    kbd::Kbd,
    label::Label,
    setting::{SettingField, SettingGroup, SettingItem, SettingPage, Settings, SettingsState},
    tag::Tag,
    v_flex,
};
use gpui_kit::{prelude::*, *};

/// The open settings window, so a second request focuses it instead of
/// stacking another copy.
struct OpenWindow(AnyWindowHandle);
impl Global for OpenWindow {}

/// Opens the settings window, or brings the existing one forward.
pub fn open(cx: &mut App) {
    if let Some(OpenWindow(handle)) = cx.try_global::<OpenWindow>() {
        let handle = *handle;
        if handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
        {
            return;
        }
        cx.remove_global::<OpenWindow>();
    }
    let bounds = Bounds::centered(None, size(px(880.), px(620.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(620.), px(460.))),
        titlebar: Some(TitlebarOptions {
            title: Some("Klyro Settings".into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    if let Ok((handle, _)) = gpui_kit::open_window(options, cx, |window, cx| {
        cx.new(|cx| SettingsWindow::new(window, cx))
    }) {
        cx.set_global(OpenWindow(handle));
    }
}

pub struct SettingsWindow {
    state: Entity<SettingsState>,
}

impl SettingsWindow {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            state: cx.new(|cx| SettingsState::new(window, cx)),
        }
    }

    fn appearance(cx: &App) -> SettingPage {
        let _ = cx;
        SettingPage::new("Appearance")
            .icon(Glyph::Palette)
            .description("How the workspace looks and which panels it opens with.")
            .group(
                SettingGroup::new()
                    .title("Theme")
                    .item(
                        SettingItem::new(
                            "Appearance",
                            SettingField::dropdown(
                                vec![
                                    ("dark".into(), "Dark".into()),
                                    ("light".into(), "Light".into()),
                                ],
                                |cx: &App| {
                                    if prefs::get(cx).is_dark() {
                                        "dark".into()
                                    } else {
                                        "light".into()
                                    }
                                },
                                |value: SharedString, cx: &mut App| {
                                    let dark = value.as_ref() != "light";
                                    prefs::update(cx, |prefs| prefs.set_appearance(dark));
                                    ui::apply_mode(
                                        if dark {
                                            gpui_kit::component::ThemeMode::Dark
                                        } else {
                                            gpui_kit::component::ThemeMode::Light
                                        },
                                        cx,
                                    );
                                },
                            )
                            .default_value("dark"),
                        )
                        .description("Klyro applies this to every window at once."),
                    )
                    .item(
                        SettingItem::new(
                            "Typefaces",
                            SettingField::render(|_, _, cx: &mut App| {
                                h_flex()
                                    .gap_2()
                                    .child(ui::technical("Instrument Sans", cx))
                                    .child(ui::caption("interface", cx))
                                    .child(ui::technical("JetBrains Mono", cx))
                                    .child(ui::caption("identifiers", cx))
                            }),
                        )
                        .description("Both typefaces ship with this build."),
                    ),
            )
            .group(
                SettingGroup::new()
                    .title("Layout")
                    .description("Restored the next time Klyro opens.")
                    .item(
                        SettingItem::new(
                            "Collapse the session sidebar",
                            SettingField::switch(
                                |cx: &App| prefs::get(cx).sidebar_collapsed(),
                                |value: bool, cx: &mut App| {
                                    prefs::update(cx, |prefs| prefs.set_sidebar_collapsed(value));
                                },
                            )
                            .default_value(false),
                        )
                        .description("The rail keeps session icons and their tooltips."),
                    )
                    .item(
                        SettingItem::new(
                            "Open the evidence inspector",
                            SettingField::switch(
                                |cx: &App| prefs::get(cx).inspector_visible(),
                                |value: bool, cx: &mut App| {
                                    prefs::update(cx, |prefs| prefs.set_inspector_visible(value));
                                },
                            )
                            .default_value(true),
                        )
                        .description("Only shown for a session with a readable snapshot."),
                    ),
            )
    }

    fn models() -> SettingPage {
        let mut catalog = SettingGroup::new()
            .title("Local catalogue")
            .description("Simulated models. No request leaves this machine.");
        for model in SAMPLE_MODELS {
            let name = model.name();
            let provider = model.provider();
            let efforts = if model.efforts().is_empty() {
                "fixed reasoning".to_owned()
            } else {
                format!("{} reasoning", model.efforts().join(" / "))
            };
            let capacity = model.capacity();
            catalog = catalog.item(SettingItem::render(move |_, _, cx: &mut App| {
                h_flex()
                    .w_full()
                    .gap_3()
                    .justify_between()
                    .child(
                        v_flex()
                            .gap_1()
                            .child(Label::new(name).font_weight(FontWeight::MEDIUM))
                            .child(ui::caption(format!("{provider} · {efforts}"), cx)),
                    )
                    .child(ui::technical(format!("{} k context", capacity / 1000), cx))
            }));
        }
        SettingPage::new("Models")
            .icon(Glyph::Cpu)
            .description("Which models a session can choose from.")
            .group(catalog)
            .group(unavailable(
                "Providers",
                "A real provider arrives in Phase 02 behind a vendor-neutral interface. No API key is stored or required here.",
                "Add a provider…",
            ))
    }

    fn connections() -> SettingPage {
        SettingPage::new("Connections")
            .icon(Glyph::Network)
            .description("Where infrastructure evidence comes from.")
            .group(
                SettingGroup::new()
                    .title("Active source")
                    .item(SettingItem::render(|_, _, cx: &mut App| {
                        DescriptionList::horizontal()
                            .bordered(false)
                            .columns(1)
                            .label_width(px(96.))
                            .small()
                            .item(
                                ui::caption("Source", cx).into_any_element(),
                                Label::new("Local fixtures").into_any_element(),
                                1,
                            )
                            .item(
                                ui::caption("Cluster", cx).into_any_element(),
                                ui::technical("demo-cluster", cx).into_any_element(),
                                1,
                            )
                            .item(
                                ui::caption("Namespace", cx).into_any_element(),
                                ui::technical("staging", cx).into_any_element(),
                                1,
                            )
                            .item(
                                ui::caption("Access", cx).into_any_element(),
                                Label::new("Read-only, simulated").into_any_element(),
                                1,
                            )
                    })),
            )
            .group(unavailable(
                "Kubernetes",
                "Phase 04 adds read-only cluster reads through a scoped kubeconfig context. No cluster is reachable from this build.",
                "Choose a context…",
            ))
    }

    fn agent() -> SettingPage {
        SettingPage::new("Agent")
            .icon(Glyph::Bot)
            .description("How a session runs a turn.")
            .group(
                SettingGroup::new().title("Defaults").item(
                    SettingItem::new(
                        "Mode for a new session",
                        SettingField::dropdown(
                            MODES
                                .iter()
                                .map(|mode| ((*mode).into(), (*mode).into()))
                                .collect(),
                            |cx: &App| prefs::get(cx).agent_mode().to_owned().into(),
                            |value: SharedString, cx: &mut App| {
                                prefs::update(cx, |prefs| prefs.set_agent_mode(value.as_ref()));
                            },
                        )
                        .default_value(crate::composer::DEFAULT_MODE),
                    )
                    .description("A session can change its own mode in the composer."),
                ),
            )
            .group(
                SettingGroup::new()
                    .title("Execution limits")
                    .description("Enforced by the harness, not by this window.")
                    .item(SettingItem::render(|_, _, cx: &mut App| {
                        v_flex()
                            .gap_2()
                            .child(limit("Step budget", "10 steps per turn", cx))
                            .child(limit("Tool output", "Bounded and redacted", cx))
                            .child(limit("Cancellation", "Stop ends the turn at once", cx))
                    })),
            )
            .group(unavailable(
                "Execution",
                "Turns are replayed from local fixtures. Phase 02 connects a real asynchronous runtime.",
                "Run a live turn",
            ))
    }

    fn permissions() -> SettingPage {
        SettingPage::new("Permissions")
            .icon(Glyph::LockKeyhole)
            .description("What Klyro is allowed to do with your infrastructure.")
            .group(
                SettingGroup::new()
                    .title("Policy")
                    .description("Fixed in this build. Mutations need trusted, scoped approval and are never performed here.")
                    .item(
                        SettingItem::new(
                            "Read-only tools",
                            SettingField::switch(|_| true, |_, _| {}),
                        )
                        .disabled(true)
                        .description("Every tool in this build only reads recorded evidence."),
                    )
                    .item(
                        SettingItem::new(
                            "Block destructive tools",
                            SettingField::switch(|_| true, |_, _| {}),
                        )
                        .disabled(true)
                        .description("The policy denies writes, deletes, exec and port-forward."),
                    )
                    .item(
                        SettingItem::new(
                            "Send credentials to a model",
                            SettingField::switch(|_| false, |_, _| {}),
                        )
                        .disabled(true)
                        .description("Credentials and kubeconfigs never enter a prompt."),
                    ),
            )
    }

    fn skills() -> SettingPage {
        let mut group = SettingGroup::new()
            .title("Available skills")
            .description("Local samples the composer can attach with /.");
        for (name, summary) in crate::fixtures::SKILLS {
            group = group.item(SettingItem::render(move |_, _, cx: &mut App| {
                h_flex()
                    .w_full()
                    .gap_3()
                    .justify_between()
                    .child(ui::technical(*name, cx))
                    .child(ui::caption(*summary, cx))
            }));
        }
        SettingPage::new("Skills")
            .icon(Glyph::Command)
            .description("Reusable instructions a turn can use.")
            .group(group)
            .group(unavailable(
                "Installed packs",
                "Skill packs are reviewed and installed from the repository, not from this window. Third-party skills stay untrusted reference material.",
                "Install a pack…",
            ))
    }

    fn mcp() -> SettingPage {
        SettingPage::new("MCP Servers")
            .icon(Glyph::Server)
            .description("External tool servers a session may call.")
            .group(SettingGroup::new().title("Configured servers").item(
                SettingItem::render(|_, _, cx: &mut App| {
                    div().w_full().child(
                        Empty::new()
                            .child(
                                Icon::new(Glyph::Server)
                                    .large()
                                    .text_color(cx.theme().muted_foreground),
                            )
                            .child(Label::new("No MCP servers"))
                            .child(ui::caption(
                                "Klyro cannot reach an MCP server in this build.",
                                cx,
                            )),
                    )
                }),
            ))
            .group(unavailable(
                "Transport",
                "Tool servers are introduced with the agent harness in Phase 02, behind the same policy as built-in tools.",
                "Add a server…",
            ))
    }

    fn keybindings() -> SettingPage {
        let mut group = SettingGroup::new()
            .title("Workspace")
            .description("Shown in menus and the command palette.");
        for (label, shortcut) in actions::KEYMAP {
            group = group.item(SettingItem::render(move |_, _, _| {
                h_flex()
                    .w_full()
                    .gap_3()
                    .justify_between()
                    .child(Label::new(*label))
                    .child(match Keystroke::parse(shortcut) {
                        Ok(stroke) => Kbd::new(stroke).into_any_element(),
                        Err(_) => Kbd::label(*shortcut).into_any_element(),
                    })
            }));
        }
        SettingPage::new("Keybindings")
            .icon(Glyph::Keyboard)
            .description("The keys this build binds.")
            .group(group)
            .group(unavailable(
                "Custom keymap",
                "A user keymap file is not read yet. These bindings are fixed in this build.",
                "Edit the keymap…",
            ))
    }
}

/// A group that names a capability a later phase owns, with the reason and a
/// disabled control so the surface never pretends to offer it.
fn unavailable(title: &'static str, reason: &'static str, action: &'static str) -> SettingGroup {
    SettingGroup::new()
        .title(title)
        .item(SettingItem::render(move |_, _, cx: &mut App| {
            h_flex()
                .w_full()
                .items_start()
                .gap_3()
                .justify_between()
                .child(
                    v_flex()
                        .gap_1()
                        .min_w_0()
                        .child(
                            h_flex()
                                .gap_2()
                                .child(Label::new("Unavailable in this build"))
                                .child(Tag::secondary().small().outline().child("Simulated")),
                        )
                        .child(ui::caption(reason, cx)),
                )
                .child(
                    Button::new(action)
                        .small()
                        .outline()
                        .label(action)
                        .disabled(true)
                        .tooltip(reason),
                )
        }))
}

fn limit(name: &'static str, value: &'static str, cx: &App) -> impl IntoElement {
    h_flex()
        .w_full()
        .gap_3()
        .justify_between()
        .child(Label::new(name))
        .child(ui::technical(value, cx))
}

impl Render for SettingsWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .font_family(cx.theme().font_family.clone())
            .key_context("KlyroSettings")
            .child(
                Settings::new("klyro-settings")
                    .state(&self.state)
                    .sidebar_width(px(208.))
                    .section(
                        gpui_kit::component::setting::SettingSection::new("Workspace")
                            .page(Self::appearance(cx))
                            .page(Self::keybindings()),
                    )
                    .section(
                        gpui_kit::component::setting::SettingSection::new("Agent")
                            .page(Self::models())
                            .page(Self::agent())
                            .page(Self::skills()),
                    )
                    .section(
                        gpui_kit::component::setting::SettingSection::new("Infrastructure")
                            .page(Self::connections())
                            .page(Self::permissions())
                            .page(Self::mcp()),
                    ),
            )
    }
}
