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
        assert_eq!(prompt.model, "Swift");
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
        let refs = &workspace.read(cx).sessions().all()[0].turns[0]
            .prompt
            .context;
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
        assert_eq!(turns[0].prompt.effort, Some("High"));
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
