//! Strict classification capability: project v24, reusable body v6, library v4.
use ecad_domain::{DeviceKind, Project};
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum DeviceKindData {
    Equipment,
    Junction,
    Splice,
}
impl From<DeviceKind> for DeviceKindData {
    fn from(kind: DeviceKind) -> Self {
        match kind {
            DeviceKind::Equipment => Self::Equipment,
            DeviceKind::Junction => Self::Junction,
            DeviceKind::Splice => Self::Splice,
        }
    }
}
impl From<DeviceKindData> for DeviceKind {
    fn from(kind: DeviceKindData) -> Self {
        match kind {
            DeviceKindData::Equipment => Self::Equipment,
            DeviceKindData::Junction => Self::Junction,
            DeviceKindData::Splice => Self::Splice,
        }
    }
}
pub(crate) fn deserialize_kind<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<DeviceKindData>, D::Error> {
    DeviceKindData::deserialize(d).map(Some)
}
pub(crate) fn project_has_kinds(project: &Project) -> bool {
    project.devices().any(|d| d.kind() != DeviceKind::Equipment)
        || project
            .definitions()
            .any(|d| project_has_kinds(d.content()))
}
pub(crate) fn body_requires_kinds(body: &serde_json::Value) -> bool {
    body["devices"]
        .as_array()
        .is_some_and(|rows| rows.iter().any(|d| d.get("kind").is_some()))
}
pub(crate) fn definition_requires_kinds(definition: &serde_json::Value) -> bool {
    definition["body"]["schema_version"]
        .as_u64()
        .is_some_and(|v| v >= 6)
        || body_requires_kinds(&definition["body"])
}
