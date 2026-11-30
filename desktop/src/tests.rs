use super::{COMPOSER_KEY, EVIDENCE_KEY, NEW_SESSION_KEY, State, Workspace, init, window_options};
use gpui_kit::{
    Focusable, Modifiers, MouseButton, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext,
    point, prelude::*, px, size,
};

#[gpui_kit::test]
fn navigate_compose_and_resize(cx: &mut TestAppContext) {
    let (window, workspace) = cx.update(|cx| {
        init(cx);
        gpui_kit::open_window(window_options(cx), cx, |window, cx| {
            cx.new(|cx| Workspace::new(window, cx))
        })
        .unwrap()
    });
    let cx = &mut VisualTestContext::from_window(window, cx);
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
            workspace.read(cx).sessions[0].turns[0].prompt.text,
            "Watch the next rollout"
        )
    });
    cx.simulate_keystrokes("tab");
    cx.update(|window, cx| {
        assert!(
            !workspace.read(cx).composers[0]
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
            workspace.read(cx).composers[0]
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
            !workspace.read(cx).show_evidence,
            "shortcut must hide evidence"
        )
    });
    cx.simulate_keystrokes(EVIDENCE_KEY);
    cx.simulate_keystrokes(NEW_SESSION_KEY);
    cx.update(|_, cx| {
        let workspace = workspace.read(cx);
        assert_eq!(workspace.active, 2);
        assert!(matches!(workspace.sessions[2].state, State::Empty));
    });
    cx.simulate_input("Draft for the empty session");
    let worker = cx.debug_bounds("session-1").unwrap().center();
    cx.simulate_click(worker, Modifiers::none());
    let retry = cx.debug_bounds("retry").unwrap().center();
    cx.simulate_click(retry, Modifiers::none());
    cx.update(|_, cx| {
        assert!(matches!(
            workspace.read(cx).sessions[1].state,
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
        assert_eq!(shell.active, 2);
        assert_eq!(
            shell.composers[2].read(cx).editor.read(cx).value().as_str(),
            "Draft for the empty session"
        );
        assert!(matches!(shell.sessions[1].state, State::Ready));
    });

    let checkout = cx.debug_bounds("session-0").unwrap().center();
    cx.simulate_click(checkout, Modifiers::none());
    cx.update(|_, cx| {
        workspace.update(cx, |shell, cx| {
            let prompt = shell.sessions[0].turns[0].prompt.clone();
            shell.sessions[0]
                .turns
                .extend((0..24).map(|_| crate::session::Turn {
                    prompt: prompt.clone(),
                    answer: Some("Test fixture."),
                    state: crate::RunState::Complete,
                }));
            cx.notify();
        });
    });
    cx.simulate_resize(size(px(800.), px(480.)));
    cx.run_until_parked();
    let viewport = cx.update(|_, cx| {
        let scroll = &workspace.read(cx).scroll;
        assert!(scroll.max_offset().y > px(100.));
        scroll.bounds()
    });
    cx.simulate_event(ScrollEvent {
        position: viewport.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-70.))),
        ..Default::default()
    });
    cx.update(|_, cx| assert!(workspace.read(cx).scroll.offset().y < px(0.)));
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(3));
    cx.run_until_parked();
    cx.simulate_input("Last note");
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| {
        let scroll = &workspace.read(cx).scroll;
        assert_eq!(scroll.offset().y, -scroll.max_offset().y);
    });
}

#[gpui_kit::test]
fn completion_and_stop_stay_with_the_originating_session(cx: &mut TestAppContext) {
    let (window, workspace) = cx.update(|cx| {
        init(cx);
        gpui_kit::open_window(window_options(cx), cx, |w, cx| {
            cx.new(|cx| Workspace::new(w, cx))
        })
        .unwrap()
    });
    let cx = &mut VisualTestContext::from_window(window, cx);
    cx.simulate_keystrokes(COMPOSER_KEY);
    cx.simulate_input("Review @");
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(200));
    cx.run_until_parked();
    cx.simulate_input("deploy");
    cx.simulate_keystrokes("down enter");
    cx.simulate_keystrokes("escape");
    cx.simulate_input("/probe");
    cx.simulate_keystrokes("enter");
    cx.simulate_keystrokes("shift-enter");
    cx.simulate_input("Compare with yesterday");
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| {
        let p = &workspace.read(cx).sessions[0].turns[0].prompt;
        assert_eq!(
            p.context.iter().map(|r| r.id).collect::<Vec<_>>(),
            ["sample:deploy:staging:queue-worker"]
        );
        assert_eq!(p.skills, ["probe-analysis"]);
        assert_eq!(p.text, "Review \nCompare with yesterday");
    });
    cx.simulate_keystrokes("escape");
    cx.simulate_keystrokes("ctrl-pagedown");
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(4));
    cx.run_until_parked();
    cx.update(|_, cx| {
        let ws = workspace.read(cx);
        assert_eq!(ws.active, 1);
        assert!(matches!(
            ws.sessions[0].turns[0].state,
            crate::RunState::Stopped
        ));
        assert!(!ws.composers[0].read(cx).running);
    });
}

#[gpui_kit::test]
fn searchable_model_controls_reasoning_capabilities(cx: &mut TestAppContext) {
    let (window, workspace) = cx.update(|cx| {
        init(cx);
        gpui_kit::open_window(window_options(cx), cx, |w, cx| {
            cx.new(|cx| Workspace::new(w, cx))
        })
        .unwrap()
    });
    let cx = &mut VisualTestContext::from_window(window, cx);
    cx.run_until_parked();
    let picker = cx.debug_bounds("model-picker").unwrap().center();
    cx.simulate_click(picker, Modifiers::none());
    cx.simulate_input("Swift");
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(500));
    cx.run_until_parked();
    cx.simulate_keystrokes("down enter");
    cx.simulate_keystrokes(COMPOSER_KEY);
    cx.simulate_input("Show the snapshot");
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| {
        let prompt = &workspace.read(cx).sessions[0].turns[0].prompt;
        assert_eq!(prompt.model, "Swift");
        assert_eq!(prompt.effort, None);
    });
}

#[gpui_kit::test]
fn attachment_picker_filters_and_toggles_typed_references(cx: &mut TestAppContext) {
    let (window, workspace) = cx.update(|cx| {
        init(cx);
        gpui_kit::open_window(window_options(cx), cx, |w, cx| {
            cx.new(|cx| Workspace::new(w, cx))
        })
        .unwrap()
    });
    let cx = &mut VisualTestContext::from_window(window, cx);
    cx.run_until_parked();
    let trigger = cx.debug_bounds("context-trigger").unwrap();
    cx.simulate_click(trigger.center(), Modifiers::none());
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(250));
    cx.run_until_parked();
    assert!(cx.debug_bounds("context-panel").unwrap().bottom() <= trigger.top());
    let tab = cx.debug_bounds("context-tab-Logs").unwrap().center();
    cx.simulate_click(tab, Modifiers::none());
    cx.simulate_input("missing-source");
    assert!(cx.debug_bounds("context-empty").is_some());
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-a"
    } else {
        "ctrl-a"
    });
    cx.simulate_input("checkout-api");
    cx.simulate_keystrokes("enter");
    cx.simulate_keystrokes("enter");
    cx.simulate_keystrokes("enter");
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("context-panel").is_none());
    let trigger = cx.debug_bounds("context-trigger").unwrap().center();
    let log_chip = cx
        .debug_bounds("chip-sample:log:checkout-probes")
        .unwrap()
        .center();
    cx.simulate_click(log_chip, Modifiers::none());
    assert!(cx.debug_bounds("chip-sample:log:checkout-probes").is_none());
    cx.simulate_click(trigger, Modifiers::none());
    let recent = cx
        .debug_bounds("sample:log:checkout-probes")
        .unwrap()
        .center();
    cx.simulate_click(recent, Modifiers::none());
    let tab = cx.debug_bounds("context-tab-Metrics").unwrap().center();
    cx.simulate_click(tab, Modifiers::none());
    cx.simulate_input("ready");
    cx.simulate_keystrokes("enter escape");
    cx.simulate_keystrokes(COMPOSER_KEY);
    cx.simulate_input("Inspect selected references");
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| {
        let refs = &workspace.read(cx).sessions[0].turns[0].prompt.context;
        assert_eq!(
            refs.iter().map(|r| r.kind).collect::<Vec<_>>(),
            [
                crate::context::ContextKind::Log,
                crate::context::ContextKind::Metric
            ]
        );
    });
}

#[gpui_kit::test]
fn failed_fixture_catalog_can_be_retried(cx: &mut TestAppContext) {
    let window = cx.update(|cx| {
        init(cx);
        gpui_kit::open_window(window_options(cx), cx, |w, cx| {
            cx.new(|cx| Workspace::new(w, cx))
        })
        .unwrap()
        .0
    });
    let cx = &mut VisualTestContext::from_window(window, cx);
    cx.simulate_keystrokes("ctrl-pagedown");
    let trigger = cx.debug_bounds("context-trigger").unwrap().center();
    cx.simulate_click(trigger, Modifiers::none());
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(200));
    cx.run_until_parked();
    let error = cx.debug_bounds("context-failed").unwrap();
    cx.simulate_click(
        point(error.right() - px(26.), error.center().y),
        Modifiers::none(),
    );
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(200));
    cx.run_until_parked();
    assert!(cx.debug_bounds("context-failed").is_none());
    assert!(
        cx.debug_bounds("sample:deploy:staging:checkout-api")
            .is_some()
    );
}

#[gpui_kit::test]
fn prompt_settings_focus_and_execution(cx: &mut TestAppContext) {
    use super::RunState;
    use gpui_kit::component::{ActiveTheme, ThemeMode};
    use std::time::Duration;
    let (window, workspace) = cx.update(|cx| {
        init(cx);
        gpui_kit::open_window(window_options(cx), cx, |w, cx| {
            cx.new(|cx| Workspace::new(w, cx))
        })
        .unwrap()
    });
    let cx = &mut VisualTestContext::from_window(window, cx);
    cx.simulate_keystrokes(COMPOSER_KEY);
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| assert!(workspace.read(cx).sessions[0].turns.is_empty()));
    for control in ["mode-picker", "effort-picker"] {
        let point = cx.debug_bounds(control).unwrap().center();
        cx.simulate_click(point, Modifiers::none());
        cx.simulate_keystrokes("down enter");
    }
    cx.simulate_keystrokes(COMPOSER_KEY);
    cx.simulate_input("Show the rollout");
    let point = cx.debug_bounds("context-trigger").unwrap().center();
    cx.simulate_click(point, Modifiers::none());
    cx.simulate_keystrokes("escape");
    cx.update(|w, cx| {
        assert!(
            workspace.read(cx).composers[0]
                .read(cx)
                .editor
                .focus_handle(cx)
                .is_focused(w)
        );
        super::ui::apply_mode(ThemeMode::Light, cx);
        assert!(!cx.theme().is_dark());
        assert_eq!(
            workspace.read(cx).composers[0]
                .read(cx)
                .editor
                .read(cx)
                .value()
                .as_str(),
            "Show the rollout"
        );
    });
    cx.simulate_keystrokes("enter enter");
    cx.run_until_parked();
    cx.update(|_, cx| {
        let turns = &workspace.read(cx).sessions[0].turns;
        assert_eq!(turns.len(), 1);
        assert_eq!(turns[0].prompt.mode, "Plan");
        assert_eq!(turns[0].prompt.effort, Some("High"));
        assert!(matches!(turns[0].state, RunState::Reading));
    });
    cx.executor().advance_clock(Duration::from_millis(900));
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert!(matches!(
            workspace.read(cx).sessions[0].turns[0].state,
            RunState::Streaming
        ))
    });
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert!(matches!(
            workspace.read(cx).sessions[0].turns[0].state,
            RunState::Complete
        ));
        assert!(!workspace.read(cx).composers[0].read(cx).running);
    });
}

#[gpui_kit::test]
fn first_session_from_an_empty_workspace(cx: &mut TestAppContext) {
    let (window, shell) = cx.update(|cx| {
        init(cx);
        gpui_kit::open_window(window_options(cx), cx, |w, cx| {
            cx.new(|cx| Workspace::from_sessions(vec![], w, cx))
        })
        .unwrap()
    });
    let cx = &mut VisualTestContext::from_window(window, cx);
    cx.simulate_keystrokes(NEW_SESSION_KEY);
    cx.simulate_input("First draft");
    cx.update(|_, cx| {
        let ws = shell.read(cx);
        assert_eq!(ws.sessions.len(), 1);
        assert_eq!(ws.sessions[0].title, "Untitled session 1");
        assert_eq!(
            ws.composers[0].read(cx).editor.read(cx).value().as_str(),
            "First draft"
        );
    });
    assert!(cx.debug_bounds("evidence").is_none());
}

#[gpui_kit::test]
fn recorded_calls_remain_expanded_in_their_session(cx: &mut TestAppContext) {
    let (window, shell) = cx.update(|cx| {
        init(cx);
        gpui_kit::open_window(window_options(cx), cx, |w, cx| {
            cx.new(|cx| Workspace::new(w, cx))
        })
        .unwrap()
    });
    let cx = &mut VisualTestContext::from_window(window, cx);
    let button = cx.debug_bounds("recorded-reads").unwrap();
    cx.simulate_click(
        point(button.left() + px(40.), button.center().y),
        Modifiers::none(),
    );
    cx.simulate_keystrokes("ctrl-pagedown ctrl-pageup");
    cx.update(|_, cx| {
        assert_eq!(shell.read(cx).active, 0);
        assert!(shell.read(cx).sessions[0].trace_expanded);
        assert!(!shell.read(cx).sessions[1].trace_expanded);
    });
}

#[gpui_kit::test]
fn new_chat_alignment_and_sample_selection(cx: &mut TestAppContext) {
    let (window, shell) = cx.update(|cx| {
        init(cx);
        gpui_kit::open_window(window_options(cx), cx, |w, cx| {
            cx.new(|cx| Workspace::new(w, cx))
        })
        .unwrap()
    });
    let cx = &mut VisualTestContext::from_window(window, cx);
    cx.simulate_resize(size(px(1120.), px(720.)));
    let new_session = cx.debug_bounds("new-session").unwrap();
    cx.simulate_click(new_session.center(), Modifiers::none());
    for message in ["Check the rollout", "Which replica is failing?"] {
        cx.simulate_input(message);
        cx.simulate_keystrokes("enter");
    }

    for width in [1120., 800.] {
        cx.simulate_resize(size(px(width), px(if width == 800. { 480. } else { 720. })));
        let new = cx.debug_bounds("new-session").unwrap();
        let row = cx.debug_bounds("session-2").unwrap();
        assert_eq!((new.left(), new.right()), (row.left(), row.right()));
        let first = cx.debug_bounds("turn-0").unwrap();
        let compose = cx.debug_bounds("composer-column").unwrap();
        assert_eq!(
            (first.left(), first.right()),
            (compose.left(), compose.right())
        );
        assert!(cx.debug_bounds("reply-0").is_some());
        assert!(cx.debug_bounds("reply-1").is_none());
        let options = cx.debug_bounds("sample-choices").unwrap();
        cx.update(|_, cx| {
            let ws = shell.read(cx);
            assert_eq!(ws.sessions[2].turns.len(), 2);
            assert_eq!(ws.sessions[2].title, "Check the rollout");
            assert_eq!(ws.scroll.max_offset().y, px(0.), "short history fits");
            let viewport = ws.scroll.bounds();
            assert!(first.top() >= viewport.top() && options.bottom() <= viewport.bottom());
        });
    }

    let choose = cx.debug_bounds("choose-checkout-api").unwrap();
    cx.simulate_click(choose.center(), Modifiers::none());
    cx.update(|w, cx| {
        let ws = shell.read(cx);
        assert_eq!(ws.active, 2);
        let session = &ws.sessions[2];
        assert_eq!(session.turns[0].output(), None);
        assert_eq!(session.turns[1].output(), Some(super::SAMPLES[0].answer));
        assert!(
            ws.composers[2]
                .read(cx)
                .editor
                .focus_handle(cx)
                .is_focused(w)
        );
    });
    assert!(cx.debug_bounds("evidence").is_some());
    assert!(cx.debug_bounds("sample-choices").is_none());
    assert!(cx.debug_bounds("recorded-reads").is_none());
    cx.simulate_keystrokes("ctrl-pageup ctrl-pagedown");
    assert!(cx.debug_bounds("reply-1").is_some());
}

#[test]
fn a_new_chat_can_resolve_one_attached_deployment_or_offer_a_choice() {
    use super::{
        composer::Prompt,
        context::FIXTURES,
        session::{RunState, SAMPLES, Session},
    };
    let mut prompt = Prompt {
        text: "Review the worker".into(),
        mode: "Ask",
        model: "Atlas",
        effort: None,
        context: vec![FIXTURES[4]],
        skills: vec![],
    };
    let mut worker = Session::empty(String::new());
    assert!(matches!(worker.submit(&prompt), RunState::Reading));
    assert_eq!(worker.turns[0].answer, Some(SAMPLES[1].answer));
    assert!(matches!(worker.turns[0].state, RunState::Reading));
    prompt.context.push(FIXTURES[0]);
    let mut ambiguous = Session::empty(String::new());
    assert!(matches!(ambiguous.submit(&prompt), RunState::Complete));
    assert!(ambiguous.snapshot.is_none());
    assert!(ambiguous.turns[0].output().is_none());

    prompt.text = "QUEUE-WORKER".into();
    prompt.context.clear();
    assert!(matches!(ambiguous.submit(&prompt), RunState::Reading));
    assert_eq!(ambiguous.turns[1].answer, Some(SAMPLES[1].answer));
}
