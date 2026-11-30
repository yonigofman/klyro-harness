use super::*;
use serde_json::json;
const FIRST: &str = crate::fixtures::SUMMARY;
const SECOND: &str = crate::fixtures::TABLE;

#[test]
fn ordered_atomic_updates_recover_after_rejection() {
    let mut doc = Surface::default();
    assert_eq!(doc.apply(2, SECOND), Err(Rejection::Order));
    doc.apply(1, FIRST).unwrap();
    let original = doc.clone();
    for (revision, frame) in [
        (1, FIRST),
        (3, SECOND),
        (2, SECOND.lines().next().unwrap()),
        (2, "{"),
    ] {
        assert!(doc.apply(revision, frame).is_err());
        assert_eq!(doc, original);
    }
    doc.apply(2, SECOND).unwrap();
    assert_eq!(
        doc.get("pods"),
        Some(&Component::Table {
            source: TableSource::Replicas,
            select: Selection::InspectReplica
        })
    );
    assert_eq!(doc.revision(), 2);
}

fn replace(value: serde_json::Value) -> String {
    json!({"op":"replace","path":"/elements/heading","value":value}).to_string()
}

#[test]
fn only_registered_components_bindings_and_actions_are_accepted() {
    let mut doc = Surface::default();
    doc.apply(1, FIRST).unwrap();
    let original = doc.clone();
    for value in [
        json!({"type":"WebView","props":{}}),
        json!({"type":{"Text":null},"props":{"text":"ok"}}),
        json!({"type":"Metric","props":{"source":{"readyReplicas":null}}}),
        json!({"type":"Table","props":{"source":"replicas","onSelect":{"inspectReplica":null}}}),
        json!({"type":"Text","props":["hello"]}),
        json!(["Text", {"text":"hello"}, []]),
        json!({"type":"Text","props":{"text":"ok","style":"red"}}),
        json!({"type":"Text","props":{"text":"ok"},"on":{"press":"run"}}),
        json!({"type":"Metric","props":{"source":"otherSession"}}),
        json!({"type":"Metric","props":{"source":"readyReplicas","value":999}}),
        json!({"type":"Table","props":{"source":"replicas","onSelect":"exec"}}),
        json!({"type":"Table","props":{"source":"replicas","onSelect":"inspectReplica","rows":[["fake"]]}}),
        json!({"type":"Column","props":{},"children":["replicas"]}),
        json!({"type":"Column","props":{},"children":["readiness","readiness"]}),
    ] {
        assert!(doc.apply(2, &replace(value)).is_err());
        assert_eq!(doc, original);
    }
}

#[test]
fn malformed_patch_paths_unknown_fields_and_orphans_are_rejected() {
    let mut doc = Surface::default();
    doc.apply(1, FIRST).unwrap();
    for frame in [
        r#"{"op":{"replace":null},"path":"/elements/heading","value":{"type":"Text","props":{"text":"ok"}}}"#,
        r#"{"op":"remove","path":"/elements/heading","value":null}"#,
        r#"{"op":"replace","path":"/elements/a/b","value":{}}"#,
        r#"{"op":"add","path":"/root","value":"heading"}"#,
        r#"{"op":"replace","path":"/elements/heading","value":{"type":"Text","props":{"text":"one","text":"two"}}}"#,
        r#"{"op":"add","path":"/elements/unused","value":{"type":"Column","props":{}}}"#,
        r#"{"op":"replace","path":"/elements/heading","value":{"type":"Text","props":{"text":"ok"},"children":["readiness"]}}"#,
    ] {
        assert!(doc.apply(2, frame).is_err());
    }
    assert_eq!(doc.revision(), 1);
}

#[test]
fn frame_and_accumulated_bytes_nodes_and_depth_are_bounded() {
    let mut doc = Surface::default();
    assert_eq!(
        doc.apply(1, &" ".repeat(MAX_BYTES + 1)),
        Err(Rejection::Budget)
    );
    doc.apply(1, FIRST).unwrap();
    let valid = replace(json!({"type":"Text","props":{"text":"same"}}));
    let padded = format!(
        "{valid}{}",
        " ".repeat(MAX_BYTES - FIRST.len() - valid.len())
    );
    doc.apply(2, &padded).unwrap();
    assert_eq!(doc.apply(3, &valid), Err(Rejection::Budget));
    for n in [MAX_DEPTH + 1, MAX_NODES + 1] {
        let mut lines = vec![json!({"op":"add","path":"/root","value":"n0"}).to_string()];
        for i in 0..n {
            let children = (i + 1 < n)
                .then(|| format!("n{}", i + 1))
                .into_iter()
                .collect::<Vec<_>>();
            lines.push(json!({"op":"add","path":format!("/elements/n{i}"),"value":{"type":"Column","props":{},"children":children}}).to_string());
        }
        assert_eq!(
            Surface::default().apply(1, &lines.join("\n")),
            Err(Rejection::Budget)
        );
    }
}

#[test]
fn deployment_nodes_only_accept_the_trusted_deployment_binding() {
    let mut surface = Surface::deployment_overview().unwrap();
    for (id, kind) in [
        ("resource", Infrastructure::ResourceCard),
        ("rollout", Infrastructure::DeploymentHealth),
        ("topology", Infrastructure::TopologyMap),
        ("pods", Infrastructure::PodGrid),
    ] {
        assert_eq!(surface.get(id), Some(&Component::Infrastructure(kind)));
    }
    for invalid in [
        r#"{"source":"other"}"#,
        r#"{"source":{"deployment":null}}"#,
        r#"{"source":"deployment","nodes":[{"name":"invented"}]}"#,
        r#"{"source":"deployment","onSelect":"restartPod"}"#,
    ] {
        let patch = format!(
            r#"{{"op":"replace","path":"/elements/topology","value":{{"type":"TopologyMap","props":{invalid}}}}}"#
        );
        assert_eq!(surface.apply(2, &patch), Err(Rejection::Schema));
        assert_eq!(surface.revision(), 1);
    }
}
