//! Session management: creating, pinning, renaming, duplicating, deleting,
//! filtering, and the shape Phase 02 persists.
use super::support::*;

#[gpui_kit::test]
fn first_session_from_an_empty_workspace(cx: &mut TestAppContext) {
    let (shell, mut harness) = workspace_with(cx, SessionStore::default());
    let cx = &mut harness;
    cx.simulate_keystrokes(NEW_SESSION_KEY);
    cx.simulate_input("First draft");
    cx.update(|_, cx| {
        let ws = shell.read(cx);
        assert_eq!(ws.sessions().all().len(), 1);
        assert_eq!(ws.sessions().all()[0].title, "Untitled session 1");
        assert_eq!(
            ws.composer_at(0).read(cx).editor.read(cx).value().as_str(),
            "First draft"
        );
    });
    assert!(cx.debug_bounds("evidence").is_none());
}

#[test]
fn a_new_chat_can_resolve_one_attached_deployment_or_offer_a_choice() {
    use crate::fixtures::{FIXTURES, SAMPLES};
    use crate::sessions::{RunState, Session, SessionIds};
    use crate::{composer::Prompt, context::ContextMention};
    let mut prompt = Prompt {
        kubernetes_scope: None,
        text: "Review @queue-worker".into(),
        mode: "Ask",
        model: crate::fixtures::DEMO_MODELS[0].clone(),
        effort: None,
        context: vec![ContextMention {
            item: FIXTURES[4].clone(),
            range: 7..20,
        }],
        skills: vec![],
    };
    let mut ids = SessionIds::default();
    let mut worker = Session::empty(ids.allocate(), String::new());
    assert!(matches!(worker.submit(&prompt), RunState::Reading));
    assert_eq!(worker.sample_answer(prompt.mode), Some(SAMPLES[1].answer));
    assert!(matches!(worker.turns[0].state, RunState::Reading));
    prompt.text.push_str(" and @checkout-api");
    prompt.context.push(ContextMention {
        item: FIXTURES[0].clone(),
        range: 25..38,
    });
    let mut ambiguous = Session::empty(ids.allocate(), String::new());
    assert!(matches!(ambiguous.submit(&prompt), RunState::Complete));
    assert!(ambiguous.snapshot.is_none());
    assert!(ambiguous.turns[0].output().is_none());

    prompt.text = "QUEUE-WORKER".into();
    prompt.context.clear();
    assert!(matches!(ambiguous.submit(&prompt), RunState::Reading));
    assert_eq!(
        ambiguous.sample_answer(prompt.mode),
        Some(SAMPLES[1].answer)
    );
}

/// commands on one workspace, with the sidebar's grouping checked after each
/// change.
#[gpui_kit::test]
fn sessions_can_be_pinned_renamed_duplicated_and_deleted(cx: &mut TestAppContext) {
    use crate::actions::{FIND_SESSION_KEY, RENAME_SESSION_KEY};
    let (workspace, mut harness) = workspace(cx);
    let cx = &mut harness;
    cx.simulate_resize(size(px(1120.), px(720.)));
    cx.run_until_parked();

    // The fixtures open in two recency bands, newest first.
    let (checkout, worker) = cx.update(|_, cx| {
        let shell = workspace.read(cx);
        let order = shell.sessions().order("", std::time::SystemTime::now());
        assert_eq!(order.len(), 2);
        (order[0], order[1])
    });

    // Pinning lifts a session out of its day band and keeps it first.
    cx.update(|_, cx| {
        workspace.update(cx, |shell, cx| shell.toggle_pin(worker, cx));
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        let shell = workspace.read(cx);
        let groups = shell.sessions().groups("", std::time::SystemTime::now());
        assert_eq!(groups[0].title, "Pinned");
        assert_eq!(groups[0].rows, vec![worker]);
        assert_eq!(
            shell.sessions().order("", std::time::SystemTime::now())[0],
            worker
        );
    });

    // A rename commits on Enter and retitles the window.
    cx.simulate_keystrokes(RENAME_SESSION_KEY);
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("rename-session").is_some(),
        "the active row becomes an editable field"
    );
    cx.simulate_keystrokes("cmd-a");
    cx.simulate_input("Probe triage");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    cx.update(|_, cx| {
        let shell = workspace.read(cx);
        assert_eq!(
            shell.sessions().by_id(checkout).unwrap().title,
            "Probe triage"
        );
        assert!(shell.sessions().by_id(checkout).unwrap().turns.is_empty());
    });

    // An empty rename is rejected rather than leaving a session unnamed.
    cx.simulate_keystrokes(RENAME_SESSION_KEY);
    cx.simulate_keystrokes("cmd-a");
    cx.simulate_input("   ");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert_eq!(
            workspace.read(cx).sessions().by_id(checkout).unwrap().title,
            "Probe triage"
        )
    });

    // The filter narrows the list and reports when nothing matches.
    cx.simulate_keystrokes(FIND_SESSION_KEY);
    cx.simulate_input("probe");
    cx.run_until_parked();
    cx.update(|_, cx| {
        let shell = workspace.read(cx);
        assert_eq!(shell.visible_order(cx), vec![checkout]);
    });
    cx.simulate_input("-nothing");
    cx.run_until_parked();
    assert!(cx.debug_bounds("no-session-matches").is_some());
    let clear = cx.debug_bounds("clear-session-filter").unwrap().center();
    cx.simulate_click(clear, Modifiers::none());
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(workspace.read(cx).visible_order(cx).len(), 2));

    // A draft follows its session into a duplicate.
    cx.simulate_keystrokes(COMPOSER_KEY);
    cx.simulate_input("Compare both replicas");
    cx.run_until_parked();
    cx.dispatch_action(crate::actions::DuplicateSession);
    cx.run_until_parked();
    let copy = cx.update(|_, cx| {
        let shell = workspace.read(cx);
        assert_eq!(shell.sessions().all().len(), 3);
        let copy = shell.sessions().active_id().unwrap();
        let session = shell.sessions().by_id(copy).unwrap();
        assert_eq!(session.title, "Probe triage copy");
        assert!(!session.pinned, "a copy starts unpinned");
        assert_eq!(
            shell
                .composer(copy)
                .unwrap()
                .read(cx)
                .draft(cx)
                .text
                .as_str(),
            "Compare both replicas",
            "the copy adopts the original's unsent draft"
        );
        copy
    });

    // Every session is recorded in the shape Phase 02 will persist.
    cx.update(|_, cx| {
        let records = workspace.read(cx).records(cx);
        assert_eq!(records.len(), 3);
        let record = records
            .iter()
            .find(|record| record.id == copy)
            .expect("the copy is recorded");
        assert_eq!(record.draft.text, "Compare both replicas");
        assert_eq!(record.title, "Probe triage copy");
        assert!(record.created_at <= record.last_activity);
        assert_eq!(
            record.snapshot,
            Some(crate::fixtures::SAMPLES[0].resource_id),
            "the copy keeps the original's attached snapshot"
        );
        assert_eq!(record.turns, 0, "no turn was sent in this session");
        let pinned = records
            .iter()
            .find(|record| record.id == worker)
            .expect("the pinned session is recorded");
        assert!(pinned.pinned);
    });

    // Deleting asks first, because the conversation is only in memory.
    cx.dispatch_action(crate::actions::DeleteSession);
    cx.run_until_parked();
    cx.update(|window, cx| {
        assert!(
            window.has_active_dialog(cx),
            "a delete is confirmed before it happens"
        )
    });
    cx.update(|window, cx| {
        window.close_all_dialogs(cx);
        workspace.update(cx, |shell, cx| shell.delete_session(copy, window, cx));
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        let shell = workspace.read(cx);
        assert_eq!(shell.sessions().all().len(), 2);
        assert!(shell.sessions().by_id(copy).is_none());
        assert!(shell.composer(copy).is_none());
        assert!(shell.sessions().active_id().is_some());
    });
}
