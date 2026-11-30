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

#[gpui_kit::test]
fn loading_a_kubeconfig_preselects_its_current_context_and_namespace(cx: &mut TestAppContext) {
    cx.dispatcher.allow_parking();
    let (workspace, mut harness) = workspace(cx);
    let cx = &mut harness;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config");
    std::fs::write(
        &path,
        r#"
apiVersion: v1
kind: Config
current-context: selected
contexts:
- name: other
  context: {cluster: unused, namespace: default}
- name: selected
  context: {cluster: unused, namespace: intended}
"#,
    )
    .unwrap();
    let header = cx.debug_bounds("show-kubernetes").unwrap().center();
    cx.simulate_click(header, Modifiers::none());
    let field = cx.debug_bounds("kubeconfig-path").unwrap().center();
    cx.simulate_click(field, Modifiers::none());
    cx.simulate_input(path.to_str().unwrap());
    let load = cx
        .debug_bounds("load-kubernetes-contexts")
        .unwrap()
        .center();
    cx.simulate_click(load, Modifiers::none());
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        cx.run_until_parked();
        if let Some(scope) = cx.update(|_, cx| workspace.read(cx).selected_cluster_scope(cx)) {
            assert_eq!(scope.context, "selected");
            assert_eq!(scope.namespace, "intended");
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "kubeconfig selection timed out"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}
