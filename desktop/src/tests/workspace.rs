//! Layout, navigation, focus and resizing in the workspace window.
use super::support::*;

#[gpui_kit::test]
fn navigate_compose_and_resize(cx: &mut TestAppContext) {
    let (workspace, mut harness) = workspace(cx);
    let cx = &mut harness;
    cx.simulate_resize(size(px(1120.), px(720.)));
    cx.run_until_parked();
    let before = cx.debug_bounds("evidence").expect("visible evidence");
    let handle = point(before.left(), before.center().y);
    let end = handle - point(px(68.), px(0.));
    cx.simulate_mouse_move(handle, None, Modifiers::none());
    cx.simulate_mouse_down(handle, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(
        handle - point(px(8.), px(0.)),
        MouseButton::Left,
        Modifiers::none(),
    );
    cx.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    assert!(cx.debug_bounds("evidence").unwrap().size.width > before.size.width + px(30.));
    cx.simulate_keystrokes(COMPOSER_KEY);
    cx.simulate_input("Watch the next rollout");
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| {
        assert_eq!(
            workspace.read(cx).sessions().all()[0].turns[0].prompt.text,
            "Watch the next rollout"
        )
    });
    cx.simulate_keystrokes("tab");
    cx.update(|window, cx| {
        assert!(
            !workspace
                .read(cx)
                .composer_at(0)
                .read(cx)
                .editor
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        )
    });
    cx.simulate_keystrokes("shift-tab");
    cx.update(|window, cx| {
        assert!(
            workspace
                .read(cx)
                .composer_at(0)
                .read(cx)
                .editor
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        )
    });
    cx.simulate_keystrokes(EVIDENCE_KEY);
    cx.update(|_, cx| {
        assert!(
            !workspace.read(cx).evidence_visible(),
            "shortcut must hide evidence"
        )
    });
    cx.simulate_keystrokes(EVIDENCE_KEY);
    cx.simulate_keystrokes(NEW_SESSION_KEY);
    cx.update(|_, cx| {
        let workspace = workspace.read(cx);
        assert_eq!(workspace.sessions().active_index(), 2);
        assert!(matches!(workspace.sessions().all()[2].state, State::Empty));
    });
    cx.simulate_input("Draft for the empty session");
    let worker = cx.debug_bounds("session-1").unwrap().center();
    cx.simulate_click(worker, Modifiers::none());
    let retry = cx.debug_bounds("retry").unwrap().center();
    cx.simulate_click(retry, Modifiers::none());
    cx.update(|_, cx| {
        assert!(matches!(
            workspace.read(cx).sessions().all()[1].state,
            State::Loading
        ))
    });
    let empty = cx.debug_bounds("session-2").unwrap().center();
    cx.simulate_click(empty, Modifiers::none());
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    cx.update(|_, cx| {
        let shell = workspace.read(cx);
        assert_eq!(shell.sessions().active_index(), 2);
        assert_eq!(
            shell
                .composer_at(2)
                .read(cx)
                .editor
                .read(cx)
                .value()
                .as_str(),
            "Draft for the empty session"
        );
        assert!(matches!(shell.sessions().all()[1].state, State::Ready));
    });

    let checkout = cx.debug_bounds("session-0").unwrap().center();
    cx.simulate_click(checkout, Modifiers::none());
    cx.update(|_, cx| {
        workspace.update(cx, |shell, cx| {
            let prompt = shell.sessions().all()[0].turns[0].prompt.clone();
            shell
                .sessions_mut()
                .get_mut(0)
                .expect("the first fixture")
                .turns
                .extend((0..24).map(|_| crate::sessions::Turn {
                    prompt: prompt.clone(),
                    answer: Some("Test fixture.".into()),
                    activity: vec![],
                    evidence: None,
                    surface: None,
                    reports: Vec::new(),
                    selected_live_pod: None,
                    expanded_report: None,
                    activity_expanded: false,
                    state: crate::sessions::RunState::Complete,
                }));
            cx.notify();
        });
    });
    cx.simulate_resize(size(px(800.), px(480.)));
    cx.run_until_parked();
    let viewport = cx.update(|_, cx| {
        let scroll = workspace.read(cx).transcript_scroll();
        assert!(scroll.max_offset().y > px(100.));
        scroll.bounds()
    });
    cx.simulate_event(ScrollEvent {
        position: viewport.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-70.))),
        ..Default::default()
    });
    cx.update(|_, cx| assert!(workspace.read(cx).transcript_scroll().offset().y < px(0.)));
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(3));
    cx.run_until_parked();
    cx.simulate_input("Last note");
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| {
        let scroll = workspace.read(cx).transcript_scroll();
        assert_eq!(scroll.offset().y, -scroll.max_offset().y);
    });
}
