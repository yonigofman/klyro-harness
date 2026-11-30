//! Klyro's json-render catalog. Wire names and decoder details stay out of the native view.
use super::{
    Component, Infrastructure, MAX_NODES, MetricSource, Rejection, Selection, TableSource,
};
use serde::{Deserialize, Deserializer, de::value::StringDeserializer};
use serde_json::value::RawValue;

#[derive(Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(super) enum Op {
    Add,
    Replace,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Patch<'a> {
    #[serde(deserialize_with = "symbol")]
    pub op: Op,
    pub path: String,
    #[serde(borrow)]
    pub value: &'a RawValue,
}

pub(super) fn patch(line: &str) -> Result<Patch<'_>, Rejection> {
    object(line)
}

pub(super) fn id(key: &str) -> Result<(), Rejection> {
    if key.is_empty()
        || key.len() > 64
        || !key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return Err(Rejection::Schema);
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Element<'a> {
    #[serde(rename = "type", deserialize_with = "symbol")]
    kind: Kind,
    #[serde(borrow)]
    props: &'a RawValue,
    #[serde(default)]
    children: Vec<String>,
}
#[derive(Deserialize)]
enum Kind {
    Column,
    Text,
    Metric,
    Table,
    TopologyMap,
    DeploymentHealth,
    PodGrid,
    ResourceCard,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Text {
    text: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Metric {
    #[serde(deserialize_with = "symbol")]
    source: MetricBinding,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Table {
    #[serde(deserialize_with = "symbol")]
    source: TableBinding,
    #[serde(deserialize_with = "symbol")]
    on_select: Action,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum MetricBinding {
    ReadyReplicas,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum TableBinding {
    Replicas,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum WorkloadBinding {
    Deployment,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Workload {
    #[serde(deserialize_with = "symbol")]
    source: WorkloadBinding,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum Action {
    InspectReplica,
}

// Unit enums also accept externally tagged objects. The protocol uses string symbols.
fn symbol<'de, D, T>(input: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(StringDeserializer::new(String::deserialize(input)?))
}

fn decode<'a, T: Deserialize<'a>>(raw: &'a RawValue) -> Result<T, Rejection> {
    object(raw.get())
}

// Serde also accepts positional arrays for structs. The catalog requires named fields.
fn object<'a, T: Deserialize<'a>>(json: &'a str) -> Result<T, Rejection> {
    if !json.trim_start().starts_with('{') {
        return Err(Rejection::Schema);
    }
    serde_json::from_str(json).map_err(|_| Rejection::Schema)
}

pub(super) fn component(raw: &RawValue) -> Result<Component, Rejection> {
    let element: Element = decode(raw)?;
    if !matches!(element.kind, Kind::Column) && !element.children.is_empty() {
        return Err(Rejection::Tree);
    }
    match element.kind {
        Kind::Column => {
            let _: Empty = decode(element.props)?;
            if element.children.len() > MAX_NODES {
                return Err(Rejection::Budget);
            }
            for child in &element.children {
                id(child)?;
            }
            Ok(Component::Column(element.children))
        }
        Kind::Text => {
            let Text { text } = decode(element.props)?;
            if text.trim().is_empty() || text.len() > 256 || text.chars().any(char::is_control) {
                return Err(Rejection::Schema);
            }
            Ok(Component::Text(text))
        }
        Kind::Metric => {
            let Metric {
                source: MetricBinding::ReadyReplicas,
            } = decode(element.props)?;
            Ok(Component::Metric(MetricSource::ReadyReplicas))
        }
        Kind::TopologyMap | Kind::DeploymentHealth | Kind::PodGrid | Kind::ResourceCard => {
            let Workload {
                source: WorkloadBinding::Deployment,
            } = decode(element.props)?;
            let kind = match element.kind {
                Kind::TopologyMap => Infrastructure::TopologyMap,
                Kind::DeploymentHealth => Infrastructure::DeploymentHealth,
                Kind::PodGrid => Infrastructure::PodGrid,
                Kind::ResourceCard => Infrastructure::ResourceCard,
                _ => unreachable!(),
            };
            Ok(Component::Infrastructure(kind))
        }
        Kind::Table => {
            let Table {
                source: TableBinding::Replicas,
                on_select: Action::InspectReplica,
            } = decode(element.props)?;
            Ok(Component::Table {
                source: TableSource::Replicas,
                select: Selection::InspectReplica,
            })
        }
    }
}
