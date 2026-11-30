use super::support::*;

#[gpui_kit::test]
fn recorded_kubernetes_evidence_and_pod_selection_stay_in_their_session(cx: &mut TestAppContext) {
    let (_, mut harness) = workspace(cx);
    let cx = &mut harness;
    cx.simulate_keystrokes(NEW_SESSION_KEY);
    let button = cx.debug_bounds("show-kubernetes").unwrap().center();
    cx.simulate_click(button, Modifiers::none());
    let preview = cx
        .debug_bounds("preview-kubernetes-sample")
        .unwrap()
        .center();
    cx.simulate_click(preview, Modifiers::none());
    for node in [
        "infrastructure-resource",
        "infrastructure-rollout",
        "infrastructure-topology",
        "infrastructure-pods",
    ] {
        assert!(cx.debug_bounds(node).is_some(), "{node} should render");
    }
    let pod = cx
        .debug_bounds("topology-pod-checkout-api-9db2")
        .unwrap()
        .center();
    cx.simulate_click(pod, Modifiers::none());
    assert!(cx.debug_bounds("cluster-selected-pod").is_some());
    cx.simulate_keystrokes(NEW_SESSION_KEY);
    assert!(cx.debug_bounds("cluster-selected-pod").is_none());
    assert!(cx.debug_bounds("preview-kubernetes-sample").is_some());
    let original = cx.debug_bounds("session-2").unwrap().center();
    cx.simulate_click(original, Modifiers::none());
    assert!(cx.debug_bounds("cluster-selected-pod").is_some());
    let button = cx.debug_bounds("show-kubernetes").unwrap().center();
    cx.simulate_click(button, Modifiers::none());
    assert!(cx.debug_bounds("composer-column").is_some());
}

#[gpui_kit::test]
fn rollout_preview_has_its_own_header_area_at_narrow_width(cx: &mut TestAppContext) {
    let (_, mut harness) = workspace(cx);
    let cx = &mut harness;
    cx.simulate_resize(size(px(800.), px(480.)));
    let header = cx.debug_bounds("show-kubernetes").unwrap().center();
    cx.simulate_click(header, Modifiers::none());
    let preview = cx.debug_bounds("preview-kubernetes-sample").unwrap();
    let config = cx.debug_bounds("kubernetes-config-row").unwrap();
    assert!(preview.bottom() < config.top());
    assert!(preview.right() <= config.right());
    cx.simulate_click(preview.center(), Modifiers::none());
    assert!(cx.debug_bounds("infrastructure-resource").is_some());
}
