//! The conversation column: recorded samples, tool-call disclosure and the
//! failed-read recovery.
use super::support::*;

#[gpui_kit::test]
fn failed_fixture_catalog_can_be_retried(cx: &mut TestAppContext) {
    let (_, mut harness) = workspace(cx);
    let cx = &mut harness;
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
fn recorded_calls_remain_expanded_in_their_session(cx: &mut TestAppContext) {
    let (shell, mut harness) = workspace(cx);
    let cx = &mut harness;
    // The recorded finding is longer than one screen, so the disclosure is
    // reached the way a reader reaches it.
    let viewport = cx.debug_bounds("composer-column").unwrap();
    cx.simulate_event(ScrollEvent {
        position: point(viewport.center().x, viewport.top() - px(120.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(-400.))),
        ..Default::default()
    });
    cx.run_until_parked();
    let button = cx.debug_bounds("recorded-reads").unwrap();
    cx.simulate_click(
        point(button.left() + px(40.), button.center().y),
        Modifiers::none(),
    );
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-pagedown ctrl-pageup");
    cx.update(|_, cx| {
        assert_eq!(shell.read(cx).sessions().active_index(), 0);
        assert!(shell.read(cx).sessions().all()[0].trace_expanded);
        assert!(!shell.read(cx).sessions().all()[1].trace_expanded);
    });
}

#[gpui_kit::test]
fn new_chat_alignment_and_sample_selection(cx: &mut TestAppContext) {
    let (shell, mut harness) = workspace(cx);
    let cx = &mut harness;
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
            assert_eq!(ws.sessions().all()[2].turns.len(), 2);
            assert_eq!(ws.sessions().all()[2].title, "Check the rollout");
            assert_eq!(
                ws.transcript_scroll().max_offset().y,
                px(0.),
                "short history fits"
            );
            let viewport = ws.transcript_scroll().bounds();
            assert!(first.top() >= viewport.top() && options.bottom() <= viewport.bottom());
        });
    }

    let choose = cx.debug_bounds("choose-checkout-api").unwrap();
    cx.simulate_click(choose.center(), Modifiers::none());
    cx.update(|w, cx| {
        let ws = shell.read(cx);
        assert_eq!(ws.sessions().active_index(), 2);
        let session = &ws.sessions().all()[2];
        assert_eq!(session.turns[0].output(), None);
        assert_eq!(
            session.turns[1].output(),
            Some(crate::fixtures::SAMPLES[0].answer)
        );
        assert!(
            ws.composer_at(2)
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

#[gpui_kit::test]
fn run_activity_and_streamed_paragraphs_follow_the_original_turn(cx: &mut TestAppContext) {
    use klyro_agent::EventKind;
    use std::time::Duration;
    let (shell, mut harness) = workspace(cx);
    let cx = &mut harness;
    cx.simulate_input("Explain the sample");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    let disclosure = cx.debug_bounds("run-activity-0").unwrap();
    cx.simulate_click(disclosure.center(), Modifiers::none());
    cx.executor().advance_clock(Duration::from_millis(900));
    cx.run_until_parked();
    cx.update(|_, cx| {
        let turn = &shell.read(cx).sessions().all()[0].turns[0];
        assert!(turn.activity_expanded);
        assert_eq!(
            turn.output(),
            crate::fixtures::SAMPLES[0].answer.split("\n\n").next()
        );
        assert_eq!(turn.activity[2].kind, EventKind::Read("fixture.read"));
    });
    cx.simulate_keystrokes("ctrl-pagedown");
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    cx.update(|_, cx| {
        let sessions = shell.read(cx).sessions();
        let turn = &sessions.all()[0].turns[0];
        assert_eq!(turn.output(), Some(crate::fixtures::SAMPLES[0].answer));
        assert_eq!(
            turn.activity.last().unwrap().kind,
            EventKind::Finished(Ok(()))
        );
        assert!(
            turn.activity
                .iter()
                .all(|e| e.run.session == sessions.all()[0].id.get() && e.run.turn == 1)
        );
        assert!(sessions.all()[1].turns.is_empty());
    });
}

#[gpui_kit::test]
fn generated_replica_results_open_only_the_originating_evidence(cx: &mut TestAppContext) {
    use crate::workspace::ReplicaIntent;
    use std::time::Duration;
    let (shell, mut harness) = workspace(cx);
    let cx = &mut harness;
    cx.simulate_input("Which replica is not ready?");
    cx.simulate_keystrokes("enter");
    cx.executor().advance_clock(Duration::from_millis(900));
    cx.run_until_parked();
    cx.update(|_, cx| {
        let store = shell.read(cx).sessions();
        assert_eq!(
            store.all()[0].turns[0].surface.as_ref().unwrap().revision(),
            1
        );
    });
    assert!(cx.debug_bounds("inspect-checkout-api-9db2").is_none());
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    let failed = cx
        .debug_bounds("inspect-checkout-api-9db2")
        .unwrap()
        .center();
    cx.update(|_, cx| {
        let scroll = shell.read(cx).transcript_scroll();
        assert!(
            scroll.bounds().contains(&failed),
            "button {failed:?} outside viewport {:?}, scroll {:?} max {:?}",
            scroll.bounds(),
            scroll.offset(),
            scroll.max_offset()
        );
    });
    cx.simulate_click(failed, Modifiers::none());
    let request = cx.update(|_, cx| {
        let store = shell.read(cx).sessions();
        let session = store.active().unwrap();
        assert_eq!(session.selected_replica, Some("checkout-api-9db2"));
        ReplicaIntent {
            session: session.id,
            turn: 0,
            revision: 2,
            table: "pods".into(),
            pod: "checkout-api-7cf8",
        }
    });
    // Old revisions, controls without a selection binding, and other fixtures can't change the inspector.
    cx.update(|_, cx| {
        shell.update(cx, |ws, cx| {
            for invalid in [
                ReplicaIntent {
                    revision: 1,
                    ..request.clone()
                },
                ReplicaIntent {
                    table: "heading".into(),
                    ..request.clone()
                },
                ReplicaIntent {
                    pod: "queue-worker-b15a",
                    ..request.clone()
                },
            ] {
                ws.inspect_replica(&invalid, cx);
                assert_eq!(
                    ws.sessions().active().unwrap().selected_replica,
                    Some("checkout-api-9db2")
                );
            }
        })
    });
    cx.simulate_keystrokes("ctrl-pagedown");
    cx.update(|_, cx| {
        shell.update(cx, |ws, cx| {
            ws.inspect_replica(&request, cx);
            assert_eq!(ws.sessions().active().unwrap().selected_replica, None);
        })
    });
    cx.simulate_keystrokes("ctrl-pageup");
    cx.simulate_resize(size(px(800.), px(480.)));
    cx.run_until_parked();
    assert!(cx.debug_bounds("evidence").is_some());
    cx.update(|_, cx| {
        assert_eq!(
            shell.read(cx).sessions().active().unwrap().selected_replica,
            Some("checkout-api-9db2")
        )
    });
}

#[gpui_kit::test]
fn stopping_after_the_first_surface_keeps_it_and_suppresses_later_rows(cx: &mut TestAppContext) {
    use std::time::Duration;
    let (shell, mut harness) = workspace(cx);
    let cx = &mut harness;
    cx.simulate_input("Read fixture readiness");
    cx.simulate_keystrokes("enter");
    cx.executor().advance_clock(Duration::from_millis(900));
    cx.run_until_parked();
    cx.simulate_keystrokes("escape");
    cx.executor().advance_clock(Duration::from_secs(3));
    cx.run_until_parked();
    cx.update(|_, cx| {
        let turn = &shell.read(cx).sessions().active().unwrap().turns[0];
        assert!(matches!(turn.state, crate::sessions::RunState::Stopped));
        assert_eq!(turn.surface.as_ref().unwrap().revision(), 1);
    });
    assert!(cx.debug_bounds("inspect-checkout-api-9db2").is_none());
}
