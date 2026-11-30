//! The command palette and the windows it opens.
use super::support::*;

#[gpui_kit::test]
fn the_palette_runs_a_command_and_opens_a_session(cx: &mut TestAppContext) {
    let (shell, mut harness) = workspace(cx);
    let cx = &mut harness;
    cx.simulate_resize(size(px(1120.), px(720.)));
    cx.run_until_parked();

    let (first, second) = cx.update(|_, cx| {
        let order = shell
            .read(cx)
            .sessions()
            .order("", std::time::SystemTime::now());
        (order[0], order[1])
    });
    cx.update(|_, cx| {
        assert_eq!(shell.read(cx).sessions().active_id(), Some(first));
    });

    cx.simulate_keystrokes(crate::actions::PALETTE_KEY);
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("command-palette").is_some(),
        "the palette opens over the workspace"
    );
    cx.update(|window, cx| assert!(window.has_active_dialog(cx)));

    // Searching by session title and confirming opens that session.
    let title = cx.update(|_, cx| {
        shell
            .read(cx)
            .sessions()
            .by_id(second)
            .expect("the second session")
            .title
            .clone()
    });
    cx.simulate_input(&title);
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    cx.update(|window, cx| {
        assert_eq!(shell.read(cx).sessions().active_id(), Some(second));
        assert!(
            !window.has_active_dialog(cx),
            "confirming a command closes the palette"
        );
    });

    // Escape leaves the palette without running anything.
    cx.simulate_keystrokes(crate::actions::PALETTE_KEY);
    cx.run_until_parked();
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert_eq!(shell.read(cx).sessions().active_id(), Some(second));
    });
}

/// The settings window and the development gallery are separate windows over
/// the same theme. Opening them twice must not stack duplicates.
#[gpui_kit::test]
fn settings_and_the_gallery_open_once_each(cx: &mut TestAppContext) {
    let (shell, mut harness) = workspace(cx);
    let cx = &mut harness;
    let before = cx.update(|_, cx| cx.windows().len());

    cx.dispatch_action(crate::actions::OpenSettings);
    cx.run_until_parked();
    let with_settings = cx.update(|_, cx| cx.windows().len());
    assert_eq!(with_settings, before + 1, "settings opens its own window");

    cx.dispatch_action(crate::actions::OpenSettings);
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert_eq!(
            cx.windows().len(),
            with_settings,
            "a second request focuses the open settings window"
        )
    });

    assert!(
        crate::gallery::available(),
        "the gallery ships in a development build"
    );
    cx.update(|_, cx| crate::gallery::open(cx));
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert_eq!(cx.windows().len(), with_settings + 1, "the gallery opens");
    });

    // The workspace keeps its own state while other windows are open.
    cx.update(|_, cx| assert_eq!(shell.read(cx).sessions().all().len(), 2));
}
