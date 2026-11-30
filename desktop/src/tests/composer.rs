//! The prompt composer: model capabilities, attachments, completion,
//! sending and stopping.
use super::support::*;

#[gpui_kit::test]
fn completion_and_stop_stay_with_the_originating_session(cx: &mut TestAppContext) {
    let (workspace, mut harness) = workspace(cx);
    let cx = &mut harness;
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
        let p = &workspace.read(cx).sessions().all()[0].turns[0].prompt;
        assert_eq!(
            p.context
                .iter()
                .map(|r| r.item.id.as_ref())
                .collect::<Vec<_>>(),
            ["sample:deploy:staging:queue-worker"]
        );
        assert_eq!(p.skills, ["probe-analysis"]);
        assert_eq!(
            p.text, "Review @queue-worker \nCompare with yesterday",
            "the reference stays where it was written"
        );
    });
    cx.simulate_keystrokes("escape");
    cx.simulate_keystrokes("ctrl-pagedown");
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(4));
    cx.run_until_parked();
    cx.update(|_, cx| {
        let ws = workspace.read(cx);
        assert_eq!(ws.sessions().active_index(), 1);
        assert!(matches!(
            ws.sessions().all()[0].turns[0].state,
            crate::sessions::RunState::Stopped
        ));
        assert!(!ws.composer_at(0).read(cx).running);
    });
}

#[gpui_kit::test]
fn searchable_model_controls_reasoning_capabilities(cx: &mut TestAppContext) {
    let (workspace, mut harness) = workspace(cx);
    let cx = &mut harness;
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
        let prompt = &workspace.read(cx).sessions().all()[0].turns[0].prompt;
        assert_eq!(prompt.model.info.display_name, "Swift");
        assert_eq!(prompt.effort, None);
    });
}

#[gpui_kit::test]
fn attachment_picker_filters_and_toggles_typed_references(cx: &mut TestAppContext) {
    let (workspace, mut harness) = workspace(cx);
    let cx = &mut harness;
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
    // Enter toggles membership of the same filtered row.
    for expected in [1, 0, 1] {
        cx.simulate_keystrokes("enter");
        cx.update(|_, cx| {
            assert_eq!(
                workspace
                    .read(cx)
                    .composer_at(0)
                    .read(cx)
                    .draft(cx)
                    .context
                    .len(),
                expected
            );
        });
    }
    let all = cx.debug_bounds("context-tab-All").unwrap().center();
    cx.simulate_click(all, Modifiers::none());
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-a backspace"
    } else {
        "ctrl-a backspace"
    });
    for id in ["sample:deploy:staging:checkout-api", "sample:file:rollout"] {
        let row = cx.debug_bounds(id).expect("visible resource").center();
        cx.simulate_click(row, Modifiers::none());
    }
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("context-panel").is_none());
    // Three references were chosen, so the prompt now holds three tokens.
    cx.update(|_, cx| {
        let composer = workspace.read(cx).composer_at(0).read(cx);
        assert_eq!(composer.draft(cx).context.len(), 3);
        assert!(
            composer.draft(cx).text.contains("@probe-events.log"),
            "a reference is written into the prompt"
        );
    });
    // Deselecting it in the picker takes the token back out of the prompt.
    let trigger = cx.debug_bounds("context-trigger").unwrap().center();
    cx.simulate_click(trigger, Modifiers::none());
    let log = cx
        .debug_bounds("sample:log:checkout-probes")
        .unwrap()
        .center();
    cx.simulate_click(log, Modifiers::none());
    cx.run_until_parked();
    cx.update(|_, cx| {
        let composer = workspace.read(cx).composer_at(0).read(cx);
        assert_eq!(composer.draft(cx).context.len(), 2);
        assert!(!composer.draft(cx).text.contains("@probe-events.log"));
    });
    let tab = cx.debug_bounds("context-tab-Metrics").unwrap().center();
    cx.simulate_click(tab, Modifiers::none());
    cx.simulate_input("ready");
    cx.simulate_keystrokes("enter escape");
    cx.simulate_keystrokes(COMPOSER_KEY);
    cx.simulate_input("Inspect selected references");
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| {
        let refs = &workspace.read(cx).sessions().all()[0].turns[0]
            .prompt
            .context;
        assert_eq!(
            refs.iter().map(|r| r.item.kind).collect::<Vec<_>>(),
            [
                crate::context::ContextKind::Resource,
                crate::context::ContextKind::File,
                crate::context::ContextKind::Metric
            ],
            "the prompt carries its references in the order they were written"
        );
    });
}

#[gpui_kit::test]
fn prompt_settings_focus_and_execution(cx: &mut TestAppContext) {
    use crate::sessions::RunState;
    use gpui_kit::component::{ActiveTheme, ThemeMode};
    use std::time::Duration;
    let (workspace, mut harness) = workspace(cx);
    let cx = &mut harness;
    cx.simulate_keystrokes(COMPOSER_KEY);
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| assert!(workspace.read(cx).sessions().all()[0].turns.is_empty()));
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
            workspace
                .read(cx)
                .composer_at(0)
                .read(cx)
                .editor
                .focus_handle(cx)
                .is_focused(w)
        );
        crate::ui::apply_mode(ThemeMode::Light, cx);
        assert!(!cx.theme().is_dark());
        assert_eq!(
            workspace
                .read(cx)
                .composer_at(0)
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
        let turns = &workspace.read(cx).sessions().all()[0].turns;
        assert_eq!(turns.len(), 1);
        assert_eq!(turns[0].prompt.mode, "Plan");
        assert_eq!(turns[0].prompt.effort.as_deref(), Some("High"));
        assert!(matches!(turns[0].state, RunState::Reading));
    });
    cx.executor().advance_clock(Duration::from_millis(900));
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert!(matches!(
            workspace.read(cx).sessions().all()[0].turns[0].state,
            RunState::Streaming
        ))
    });
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert!(matches!(
            workspace.read(cx).sessions().all()[0].turns[0].state,
            RunState::Complete
        ));
        assert!(!workspace.read(cx).composer_at(0).read(cx).running);
    });
}

#[gpui_kit::test]
fn mentions_keep_their_exact_positions_when_copied_and_sent(cx: &mut TestAppContext) {
    let (workspace, mut harness) = workspace(cx);
    let cx = &mut harness;
    cx.simulate_keystrokes(COMPOSER_KEY);
    // The first spelling is ordinary text. Only the two picker insertions are tags.
    cx.update(|_, cx| {
        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
            "  λ @checkout-api stays plain. ".into(),
        ))
    });
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-v"
    } else {
        "ctrl-v"
    });
    for suffix in ["has a problem. Compare ", "again."] {
        cx.simulate_input("@");
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(200));
        cx.run_until_parked();
        cx.simulate_input("checkout");
        cx.simulate_keystrokes("enter");
        assert!(cx.debug_bounds("context-panel").is_none());
        cx.simulate_input(suffix);
    }
    let original = cx.update(|_, cx| workspace.read(cx).active_composer().read(cx).draft(cx));
    let spans = |text: &str| {
        text.match_indices("@checkout-api")
            .skip(1)
            .map(|(i, label)| i..i + label.len())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        original.text,
        "  λ @checkout-api stays plain. @checkout-api has a problem. Compare @checkout-api again."
    );
    assert_eq!(
        original
            .context
            .iter()
            .map(|m| m.range.clone())
            .collect::<Vec<_>>(),
        spans(&original.text)
    );
    cx.update(|w, cx| {
        workspace.update(cx, |ws, cx| {
            ws.duplicate_session(ws.sessions().active_id().unwrap(), w, cx);
        })
    });
    cx.update(|_, cx| {
        assert_eq!(
            workspace.read(cx).active_composer().read(cx).draft(cx),
            original
        )
    });
    cx.simulate_keystrokes(COMPOSER_KEY);
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| {
        let ws = workspace.read(cx);
        let prompt = &ws.sessions().active().unwrap().turns.last().unwrap().prompt;
        assert_eq!(prompt.text, original.text.trim());
        assert_eq!(
            prompt
                .context
                .iter()
                .map(|m| m.range.clone())
                .collect::<Vec<_>>(),
            spans(&prompt.text)
        );
        assert!(
            prompt
                .context
                .iter()
                .all(|m| m.item.id == "sample:deploy:staging:checkout-api")
        );
        assert_eq!(ws.composer_at(0).read(cx).draft(cx), original);
    });
}

#[gpui_kit::test]
fn deleting_an_inline_tag_detaches_it_from_the_picker(cx: &mut TestAppContext) {
    let (workspace, mut harness) = workspace(cx);
    let cx = &mut harness;
    cx.simulate_keystrokes(COMPOSER_KEY);
    cx.simulate_input("Investigate @");
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(200));
    cx.run_until_parked();
    cx.simulate_keystrokes("enter backspace backspace");
    assert!(cx.debug_bounds("context-panel").is_none());
    cx.update(|_, cx| {
        let draft = workspace.read(cx).active_composer().read(cx).draft(cx);
        assert_eq!(draft.text, "Investigate ");
        assert!(draft.context.is_empty());
    });
    let trigger = cx.debug_bounds("context-trigger").unwrap().center();
    cx.simulate_click(trigger, Modifiers::none());
    let row = cx
        .debug_bounds("sample:deploy:staging:checkout-api")
        .unwrap()
        .center();
    cx.simulate_click(row, Modifiers::none());
    cx.simulate_keystrokes("escape");
    cx.simulate_input("has a problem");
    cx.update(|_, cx| {
        let draft = workspace.read(cx).active_composer().read(cx).draft(cx);
        assert_eq!(draft.text, "Investigate @checkout-api has a problem");
        assert_eq!(draft.context.len(), 1);
    });
}

#[gpui_kit::test]
fn a_mention_inserted_mid_sentence_keeps_punctuation_and_undo_history(cx: &mut TestAppContext) {
    let (workspace, mut harness) = workspace(cx);
    let cx = &mut harness;
    cx.simulate_keystrokes(COMPOSER_KEY);
    cx.simulate_input("Inspect () first.");
    cx.update(|_, cx| {
        let editor = workspace.read(cx).active_composer().read(cx).editor.clone();
        editor.update(cx, |input, cx| input.set_selected_range(9..9, cx));
    });
    cx.simulate_input("@");
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(200));
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| {
        let draft = workspace.read(cx).active_composer().read(cx).draft(cx);
        assert_eq!(draft.text, "Inspect (@checkout-api) first.");
        assert_eq!(draft.context[0].range, 9..22);
    });
    cx.simulate_keystrokes("backspace");
    cx.update(|_, cx| {
        let draft = workspace.read(cx).active_composer().read(cx).draft(cx);
        assert_eq!(draft.text, "Inspect () first.");
        assert!(draft.context.is_empty());
    });
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-z"
    } else {
        "ctrl-z"
    });
    cx.update(|_, cx| {
        let draft = workspace.read(cx).active_composer().read(cx).draft(cx);
        assert_eq!(draft.text, "Inspect (@checkout-api) first.");
        assert_eq!(draft.context[0].range, 9..22);
    });
}

#[gpui_kit::test]
fn horizontal_arrows_switch_picker_types_and_keep_the_query(cx: &mut TestAppContext) {
    let (workspace, mut harness) = workspace(cx);
    let cx = &mut harness;
    let trigger = cx.debug_bounds("context-trigger").unwrap().center();
    cx.simulate_click(trigger, Modifiers::none());
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(250));
    cx.run_until_parked();
    cx.simulate_input("checkout-api");
    // All → Metrics by wrapping left. Only the checkout gauge matches this query.
    cx.simulate_keystrokes("left");
    assert!(cx.debug_bounds("sample:metric:ready-replicas").is_some());
    assert!(cx.debug_bounds("sample:metric:worker-memory").is_none());
    assert!(
        cx.debug_bounds("sample:deploy:staging:checkout-api")
            .is_none()
    );
    cx.simulate_keystrokes("enter right right"); // Files, with the same query
    assert!(cx.debug_bounds("context-empty").is_some());
    cx.simulate_keystrokes("right");
    assert!(
        cx.debug_bounds("sample:deploy:staging:checkout-api")
            .is_some()
    );
    assert!(cx.debug_bounds("sample:log:checkout-probes").is_none());
    cx.simulate_keystrokes("right enter escape"); // Logs
    assert!(cx.debug_bounds("context-panel").is_none());
    cx.update(|w, cx| {
        let composer = workspace.read(cx).active_composer().read(cx);
        let draft = composer.draft(cx);
        assert_eq!(
            draft
                .context
                .iter()
                .map(|m| m.item.name.as_ref())
                .collect::<Vec<_>>(),
            ["ready_replicas", "probe-events.log"]
        );
        assert!(composer.editor.focus_handle(cx).is_focused(w));
    });

    // @ opens Resources directly. Right selects Logs and Down selects its second row.
    cx.simulate_input("@");
    cx.run_until_parked();
    cx.simulate_keystrokes("right down enter");
    assert!(cx.debug_bounds("context-panel").is_none());
    cx.simulate_input("ac");
    cx.simulate_keystrokes("left");
    cx.simulate_input("b");
    cx.update(|_, cx| {
        let draft = workspace.read(cx).active_composer().read(cx).draft(cx);
        assert_eq!(
            draft.context.last().unwrap().item.name,
            "previous-container.log"
        );
        assert!(draft.text.ends_with("abc"));
    });
}

#[cfg(unix)]
#[gpui_kit::test]
fn chatgpt_sign_in_preserves_draft_and_streams_into_the_session(cx: &mut TestAppContext) {
    use crate::providers::Account;
    cx.dispatcher.allow_parking();
    use std::{
        path::Path,
        time::{Duration, Instant},
    };
    #[track_caller]
    fn wait_for(cx: &mut VisualTestContext, mut done: impl FnMut(&mut VisualTestContext) -> bool) {
        let deadline = Instant::now() + Duration::from_secs(8);
        loop {
            cx.run_until_parked();
            if done(cx) {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "desktop subscription state timed out"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    let (shell, mut harness) = workspace(cx);
    let cx = &mut harness;
    let dir = tempfile::tempdir().unwrap();
    let server =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates/codex/tests/support/app_server.py");
    let backend = klyro_codex::Backend::with_executable(dir.path().into(), server);
    cx.update(|_, cx| Account::use_test_backend(backend, cx));
    cx.simulate_keystrokes(NEW_SESSION_KEY);
    let picker = cx.debug_bounds("provider-picker").unwrap().center();
    cx.simulate_click(picker, Modifiers::none());
    cx.executor().advance_clock(Duration::from_millis(500));
    cx.run_until_parked();
    cx.simulate_keystrokes("up enter");
    cx.update(|_, cx| {
        assert_eq!(
            shell.read(cx).active_composer().read(cx).provider,
            crate::providers::Provider::ChatGpt
        );
    });
    wait_for(cx, |cx| cx.debug_bounds("chatgpt-signed-out").is_some());
    cx.simulate_keystrokes(COMPOSER_KEY);
    cx.simulate_input("Say hello");
    cx.simulate_keystrokes("enter");
    assert!(!dir.path().join("received").exists());
    cx.update(|_, cx| assert!(shell.read(cx).sessions().active().unwrap().turns.is_empty()));
    let action = cx.debug_bounds("chatgpt-account").unwrap().center();
    cx.simulate_click(action, Modifiers::none());
    wait_for(cx, |cx| cx.debug_bounds("chatgpt-connected").is_some());
    let models = cx.debug_bounds("model-picker").unwrap().center();
    cx.simulate_click(models, Modifiers::none());
    cx.simulate_input("Another");
    cx.executor().advance_clock(Duration::from_millis(500));
    cx.run_until_parked();
    cx.simulate_keystrokes("down enter");
    let efforts = cx.debug_bounds("effort-picker").unwrap().center();
    cx.simulate_click(efforts, Modifiers::none());
    cx.simulate_keystrokes("down enter");
    cx.simulate_keystrokes(COMPOSER_KEY);
    cx.simulate_keystrokes("enter");
    wait_for(cx, |cx| {
        cx.update(|_, cx| {
            shell
                .read(cx)
                .sessions()
                .active()
                .unwrap()
                .turns
                .last()
                .is_some_and(|t| t.state == crate::sessions::RunState::Complete)
        })
    });
    assert_eq!(
        std::fs::read_to_string(dir.path().join("received")).unwrap(),
        "Say hello"
    );
    cx.update(|_, cx| {
        let t = &shell.read(cx).sessions().active().unwrap().turns[0];
        assert_eq!(t.prompt.model.source_label(), "ChatGPT · Another model");
        assert_eq!(t.prompt.effort.as_deref(), Some("high"));
        assert_eq!(
            std::fs::read_to_string(dir.path().join("model")).unwrap(),
            "fixture-small"
        );
        assert_eq!(
            std::fs::read_to_string(dir.path().join("effort")).unwrap(),
            "high"
        );
        assert_eq!(t.output(), Some("Hello world"));
        assert!(t.evidence.is_none() && t.surface.is_none());
    });
    cx.simulate_input("Explain @");
    cx.executor().advance_clock(Duration::from_millis(250));
    cx.run_until_parked();
    let resource = cx
        .debug_bounds("sample:deploy:staging:checkout-api")
        .unwrap()
        .center();
    cx.simulate_click(resource, Modifiers::none());
    cx.simulate_keystrokes("escape");
    cx.simulate_keystrokes("enter");
    wait_for(cx, |cx| {
        cx.update(|_, cx| {
            let turns = &shell.read(cx).sessions().active().unwrap().turns;
            turns.len() == 2 && turns[1].state == crate::sessions::RunState::Complete
        })
    });
    let payload: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.path().join("received")).unwrap()).unwrap();
    assert_eq!(payload["current_user_message"], "Explain @checkout-api");
    let context = payload["selected_context"].as_array().unwrap();
    assert_eq!(context.len(), 1);
    assert_eq!(context[0]["name"], "checkout-api");
    assert_eq!(context[0]["synthetic"], true);
    assert_eq!(context[0]["observation"]["ready"], 2);
    assert!(!payload.to_string().contains("queue-worker"));
    assert_eq!(payload["previous_exchanges"][0]["assistant"], "Hello world");
    let scope = klyro_kubernetes::Scope {
        context: "local-reviewed".into(),
        namespace: "testing".into(),
    };
    let catalog = crate::context::LiveCatalog {
        entries: vec![crate::context::ContextRef::kubernetes(
            &scope,
            "private-uid",
            "test-api",
            crate::context::LiveKind::Deployment,
        )],
        scope,
        partial: false,
        pods_unavailable: false,
    };
    cx.update(|window, cx| {
        shell.update(cx, |workspace, cx| {
            workspace.use_test_live_catalog(Some(catalog.clone()), window, cx);
        })
    });
    cx.simulate_input("Explain @");
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("sample:deploy:staging:checkout-api")
            .is_none()
    );
    let live_row = cx
        .debug_bounds("k8s:14:local-reviewed/testing/Deployment/private-uid")
        .unwrap()
        .center();
    cx.simulate_click(live_row, Modifiers::none());
    cx.simulate_keystrokes("enter");
    assert_eq!(
        std::fs::read_to_string(dir.path().join("received")).unwrap(),
        payload.to_string()
    );
    // Escape keeps both the unshared draft and its inline resource identity.
    cx.simulate_keystrokes("escape");
    cx.update(|_, cx| {
        let draft = shell.read(cx).active_composer().read(cx).draft(cx);
        assert!(draft.text.contains("@test-api"));
        assert_eq!(draft.context.len(), 1);
    });
    cx.simulate_keystrokes(COMPOSER_KEY);
    cx.simulate_keystrokes("enter");
    cx.simulate_keystrokes("enter");
    wait_for(cx, |cx| {
        cx.update(|_, cx| {
            let turns = &shell.read(cx).sessions().active().unwrap().turns;
            turns.len() == 3 && turns[2].state == crate::sessions::RunState::Complete
        })
    });
    let received = std::fs::read_to_string(dir.path().join("received")).unwrap();
    let payload: serde_json::Value = serde_json::from_str(&received).unwrap();
    assert_eq!(
        payload["selected_kubernetes_resources"],
        serde_json::json!([
            {"resource":1,"kind":"Deployment", "name":"test-api", "namespace":"testing"}
        ])
    );
    assert!(!received.contains("private-uid") && !received.contains("local-reviewed"));
    let observation = std::fs::read_to_string(dir.path().join("tool-observation")).unwrap();
    assert!(!observation.contains("internal-only") && !observation.contains("private-uid"));
    let observation: serde_json::Value = serde_json::from_str(&observation).unwrap();
    assert_eq!(observation["observation"]["ready"], 2);
    assert_eq!(
        observation["observation"]["events"]["signals"]["Unhealthy"],
        1
    );
    assert!(cx.debug_bounds("live-report-2-0").is_some());
    let evidence_button = cx.debug_bounds("expand-live-report-2-0").unwrap().center();
    cx.simulate_click(evidence_button, Modifiers::none());
    cx.update(|_, cx| {
        let turn = &shell.read(cx).sessions().active().unwrap().turns[2];
        assert!(
            turn.activity
                .iter()
                .any(|event| matches!(event.kind, klyro_agent::EventKind::Denied))
        );
        assert!(turn.activity.iter().any(|event| matches!(
            event.kind,
            klyro_agent::EventKind::Read("kubernetes_status")
        )));
        assert_eq!(turn.reports.len(), 1);
        assert_eq!(turn.expanded_report, Some(0));
    });
    cx.simulate_keystrokes(COMPOSER_KEY);
    cx.simulate_input("How many deployments are there?");
    cx.simulate_keystrokes("enter");
    assert!(!dir.path().join("namespace-observation").exists());
    cx.simulate_keystrokes("enter");
    wait_for(cx, |cx| {
        cx.update(|_, cx| {
            let turns = &shell.read(cx).sessions().active().unwrap().turns;
            turns.len() == 4 && turns[3].state == crate::sessions::RunState::Complete
        })
    });
    let count_output = std::fs::read_to_string(dir.path().join("namespace-observation")).unwrap();
    let count: serde_json::Value = serde_json::from_str(&count_output).unwrap();
    assert_eq!(count["observation"]["count"], 2);
    assert_eq!(count["observation"]["complete"], true);
    assert!(!count_output.contains("test-worker"));
    cx.update(|_, cx| {
        let entry = shell.read(cx).sessions().active().unwrap();
        assert!(entry.turns[3].prompt.context.is_empty());
        assert_eq!(
            entry.turns[3].output(),
            Some("There are 2 Deployments in the connected namespace.")
        );
        assert!(entry.turns[3].activity.iter().any(|event| matches!(
            event.kind,
            klyro_agent::EventKind::Read("kubernetes_deployment_count")
        )));
    });
    assert!(cx.debug_bounds("live-report-3-0").is_some());
    assert!(
        !std::fs::read_to_string(dir.path().join("received"))
            .unwrap()
            .contains("test-api")
    );
    cx.update(|window, cx| {
        shell.update(cx, |workspace, cx| {
            workspace.use_test_live_catalog(None, window, cx);
        })
    });
    cx.simulate_keystrokes(COMPOSER_KEY);
    cx.simulate_input("Hello again");
    cx.simulate_keystrokes("enter");
    wait_for(cx, |cx| {
        cx.update(|_, cx| {
            let turns = &shell.read(cx).sessions().active().unwrap().turns;
            turns.len() == 5 && turns[4].state == crate::sessions::RunState::Complete
        })
    });
    let replay = std::fs::read_to_string(dir.path().join("received")).unwrap();
    assert!(!replay.contains("There are 2 Deployments"));
    assert!(!replay.contains("testing"));
    let action = cx.debug_bounds("chatgpt-account").unwrap().center();
    cx.simulate_click(action, Modifiers::none());
    wait_for(cx, |cx| cx.debug_bounds("chatgpt-signed-out").is_some());
}
