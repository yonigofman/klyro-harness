//! A development-only gallery of the Klyro UI layer: the semantic tokens, the
//! shared wrappers and the interaction states of the controls the product
//! surfaces use.
//!
//! It exists so a themed component can be checked on its own, in both
//! appearances, without driving a session. Release builds do not include it:
//! [`available`] is false and [`open`] does nothing, so neither the palette
//! nor the menu offers a window that cannot appear.
#[cfg(debug_assertions)]
mod window;

use gpui_kit::App;

/// Whether this build includes the gallery.
pub const fn available() -> bool {
    cfg!(debug_assertions)
}

/// Opens the gallery window in a development build.
pub fn open(cx: &mut App) {
    #[cfg(debug_assertions)]
    window::open(cx);
    #[cfg(not(debug_assertions))]
    let _ = cx;
}
