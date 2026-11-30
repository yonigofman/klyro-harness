//! The shared Klyro UI layer: design tokens, theme mapping, brand assets and
//! the small component wrappers every surface reuses.
//!
//! Views compose Kit components through this module so the workspace, the
//! settings window, the palette and any generated surface resolve one set of
//! tokens. Nothing here knows about sessions or evidence.
mod brand;
pub(crate) mod infrastructure;
pub use brand::Brand;

use gpui_kit::component::{
    ActiveTheme, Sizable, Theme, ThemeMode,
    button::{Button, ButtonVariants},
    label::Label,
};
use gpui_kit::{App, ElementId, FontWeight, prelude::*, px, rgb};

// Shared shell metrics in logical pixels. Component padding uses the Kit rem scale.
pub const SIDEBAR_WIDTH: f32 = 196.;
pub const SIDEBAR_RAIL: f32 = 56.;
pub const INSPECTOR_WIDTH: f32 = 268.;
pub const COMPACT_BREAKPOINT: f32 = 980.;
pub const BODY_SIZE: f32 = 14.;
pub const CAPTION_SIZE: f32 = 12.;
pub const CODE_SIZE: f32 = 13.;

pub const STATUS_SIZE: f32 = 11.;
pub const COMPOSER_RADIUS: f32 = 10.;
pub const HEADER_HEIGHT: f32 = 48.;
pub const QUESTION_SIZE: f32 = 26.;
pub const RESOURCE_SIZE: f32 = 19.;
pub const RESULT_SIZE: f32 = 19.;
pub const CONVERSATION_WIDTH: f32 = 736.;
pub const READING_WIDTH: f32 = 596.;

pub fn install(cx: &mut App) {
    let fonts: &[&'static [u8]] = &[
        include_bytes!("../../assets/fonts/InstrumentSans.ttf"),
        include_bytes!("../../assets/fonts/JetBrainsMono.ttf"),
    ];
    cx.text_system()
        .add_fonts(
            fonts
                .iter()
                .map(|font| std::borrow::Cow::Borrowed(*font))
                .collect(),
        )
        .expect("register bundled Klyro typefaces");
    apply_mode(ThemeMode::Dark, cx);
}

pub fn apply_mode(mode: ThemeMode, cx: &mut App) {
    Theme::change(mode, None, cx);
    let swatch = |dark, light| rgb(if mode.is_dark() { dark } else { light }).into();
    let families = cx.text_system().all_font_names();
    Theme::update(cx, |theme| {
        if families.iter().any(|name| name == "Instrument Sans") {
            theme.font_family = "Instrument Sans".into();
        }
        if families.iter().any(|name| name == "JetBrains Mono") {
            theme.mono_font_family = "JetBrains Mono".into();
        }
        theme.font_size = px(BODY_SIZE);
        theme.radius = px(4.);
        theme.shadow = false;
        let colors = &mut theme.colors;
        colors.background = swatch(0x09090b, 0xf2f2f0);
        colors.sidebar = swatch(0x111113, 0xffffff);
        colors.secondary = swatch(0x18181b, 0xfafaf9);
        colors.border = swatch(0x35353a, 0xc9c9c4);
        colors.input = swatch(0x686871, 0x8a8a84);
        colors.popover = swatch(0x1e1e22, 0xffffff);
        colors.foreground = swatch(0xededee, 0x0e0e10);
        colors.muted_foreground = swatch(0xa1a1aa, 0x56565c);
        colors.secondary_hover = swatch(0x232327, 0xf0f0ee);
        colors.secondary_active = swatch(0x2b2b30, 0xe6e6e3);
        colors.accent = colors.secondary_hover;
        colors.accent_foreground = colors.foreground;
        colors.secondary_foreground = colors.foreground;
        colors.popover_foreground = colors.foreground;
        colors.list = colors.popover;
        colors.list_hover = colors.secondary_hover;
        colors.list_active = colors.secondary_active;
        colors.description_list_label_foreground = colors.muted_foreground;
        colors.tab_foreground = colors.muted_foreground;
        colors.tab_active_foreground = colors.foreground;
        // Kit uses primary as ink for tab rules. Volt buttons keep a separate fill.
        colors.primary = swatch(0xc6f24e, 0x466300);
        colors.primary_hover = swatch(0xd4f773, 0xb6e33a);
        colors.primary_active = swatch(0xb3dd3c, 0xa3cf2b);
        colors.primary_foreground = swatch(0x0b0d05, 0xffffff);
        colors.button_primary = rgb(0xc6f24e).into();
        colors.button_primary_hover = colors.primary_hover;
        colors.button_primary_active = colors.primary_active;
        colors.button_primary_foreground = rgb(0x0b0d05).into();
        colors.drag_border = colors.primary;
        colors.ring = swatch(0xc6f24e, 0x466300);
        colors.warning = swatch(0xf5b740, 0x925600);
        colors.danger = swatch(0xff7a6b, 0xc4291c);
        colors.info = swatch(0x7cb7ff, 0x1f5fbf);
        colors.success = swatch(0x3dd68c, 0x0f7a4f);
    });
}

#[track_caller]
pub fn caption(label: impl Into<gpui_kit::SharedString>, cx: &App) -> Label {
    Label::new(label)
        .text_size(px(CAPTION_SIZE))
        .font_weight(FontWeight::MEDIUM)
        .text_color(cx.theme().muted_foreground)
}

#[track_caller]
pub fn technical(value: impl Into<gpui_kit::SharedString>, cx: &App) -> Label {
    Label::new(value)
        .font_family(cx.theme().mono_font_family.clone())
        .text_size(px(CODE_SIZE))
}

pub fn navigation_button(
    id: impl Into<ElementId>,
    glyph: gpui_kit::assets::IconName,
    title: &str,
    compact: bool,
) -> Button {
    Button::new(id)
        .ghost()
        .small()
        .w_full()
        .h(px(32.))
        .icon(glyph)
        .accessibility_label(title.to_owned())
        .when(!compact, |row| {
            row.child(Label::new(title.to_owned()).w_full().min_w_0().truncate())
        })
}

/// Shared semantic readiness treatment for generated tables and the static inspector.
pub fn replica_status(ready: bool, cx: &App) -> Label {
    caption(if ready { "Ready" } else { "Not ready" }, cx)
        .flex_shrink_0()
        .when(!ready, |label| label.text_color(cx.theme().warning))
}
