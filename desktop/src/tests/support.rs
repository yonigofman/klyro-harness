//! Shared harness for the desktop UI integration tests: a real headless
//! window over the production views, with the recorded fixtures loaded.
pub use crate::actions::{COMPOSER_KEY, EVIDENCE_KEY, NEW_SESSION_KEY};
pub use crate::app::{init, window_options};
pub use crate::sessions::{SessionStore, State};
pub use crate::workspace::Workspace;
pub use gpui_kit::component::WindowExt as _;
pub use gpui_kit::{
    Entity, Focusable, Modifiers, MouseButton, ScrollDelta, ScrollEvent, TestAppContext,
    VisualTestContext, point, prelude::*, px, size,
};

/// Opens the workspace with its recorded fixtures, as the application does.
pub fn workspace(cx: &mut TestAppContext) -> (Entity<Workspace>, VisualTestContext) {
    open(cx, |window, cx| Workspace::launch(false, window, cx))
}

/// Opens the workspace over a collection the test supplies.
pub fn workspace_with(
    cx: &mut TestAppContext,
    store: SessionStore,
) -> (Entity<Workspace>, VisualTestContext) {
    let store = std::cell::Cell::new(Some(store));
    open(cx, move |window, cx| {
        Workspace::with_sessions(store.take().expect("one window"), window, cx)
    })
}

fn open<F>(cx: &mut TestAppContext, build: F) -> (Entity<Workspace>, VisualTestContext)
where
    F: FnOnce(&mut gpui_kit::Window, &mut gpui_kit::Context<Workspace>) -> Workspace,
{
    let (window, workspace) = cx.update(|cx| {
        init(cx);
        gpui_kit::open_window(window_options(cx), cx, |window, cx| {
            cx.new(|cx| build(window, cx))
        })
        .expect("open the test window")
    });
    (workspace, VisualTestContext::from_window(window, cx))
}
