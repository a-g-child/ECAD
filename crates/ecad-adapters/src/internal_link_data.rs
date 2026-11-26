//! Strict device-local fixed-link records for project v23, body v5 and library v3.
use crate::ProjectFileError;
use ecad_domain::{InternalLink, Project};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct InternalLinkData {
    id: String,
    terminals: Vec<String>,
}
impl From<&InternalLink> for InternalLinkData {
    fn from(link: &InternalLink) -> Self {
        Self {
            id: link.id().to_string(),
            terminals: link.terminals().map(|t| t.to_string()).collect(),
        }
    }
}
impl TryFrom<InternalLinkData> for InternalLink {
    type Error = ProjectFileError;
    fn try_from(data: InternalLinkData) -> Result<Self, Self::Error> {
        Ok(Self::new(
            data.id.parse()?,
            data.terminals
                .into_iter()
                .map(|t| t.parse())
                .collect::<Result<Vec<_>, _>>()?,
        )?)
    }
}
pub(crate) fn project_has_links(project: &Project) -> bool {
    project.devices().any(|d| d.internal_links().len() != 0)
        || project
            .definitions()
            .any(|d| project_has_links(d.content()))
}
/// Inspect field presence before decoding, including empty/null fields in old envelopes.
pub(crate) fn body_requires_links(body: &serde_json::Value) -> bool {
    body["devices"]
        .as_array()
        .is_some_and(|rows| rows.iter().any(|d| d.get("internal_links").is_some()))
}
pub(crate) fn definition_requires_links(definition: &serde_json::Value) -> bool {
    definition["body"]["schema_version"]
        .as_u64()
        .is_some_and(|v| v >= 5)
        || body_requires_links(&definition["body"])
}

/// Missing fields use serde's default; a present null is never a link array.
pub(crate) fn deserialize_links<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Vec<InternalLinkData>>, D::Error> {
    Vec::<InternalLinkData>::deserialize(deserializer).map(Some)
}
