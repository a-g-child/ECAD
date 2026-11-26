//! Strict installed-bridge capability records: project v25, body v7 and library v5.
use crate::ProjectFileError;
use ecad_domain::{Project, TerminalBridge};
use serde::{Deserialize, Serialize};
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TerminalBridgeData {
    id: String,
    subsystem: Option<String>,
    terminals: Vec<String>,
}
impl From<&TerminalBridge> for TerminalBridgeData {
    fn from(b: &TerminalBridge) -> Self {
        Self {
            id: b.id().to_string(),
            subsystem: b.subsystem().map(|s| s.to_string()),
            terminals: b.terminals().map(|t| t.to_string()).collect(),
        }
    }
}
impl TryFrom<TerminalBridgeData> for TerminalBridge {
    type Error = ProjectFileError;
    fn try_from(b: TerminalBridgeData) -> Result<Self, Self::Error> {
        Ok(Self::new(
            b.id.parse()?,
            b.subsystem.map(|s| s.parse()).transpose()?,
            b.terminals
                .into_iter()
                .map(|t| t.parse())
                .collect::<Result<Vec<_>, _>>()?,
        )?)
    }
}
pub(crate) fn deserialize_bridges<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<Vec<TerminalBridgeData>>, D::Error> {
    Vec::<TerminalBridgeData>::deserialize(d).map(Some)
}
pub(crate) fn project_has_bridges(p: &Project) -> bool {
    p.terminal_bridges().len() != 0 || p.definitions().any(|d| project_has_bridges(d.content()))
}
pub(crate) fn definition_requires_bridges(d: &serde_json::Value) -> bool {
    d["body"]["schema_version"].as_u64().is_some_and(|v| v >= 7)
        || d["body"].get("terminal_bridges").is_some()
}
pub(crate) fn project_requires_bridges(p: &serde_json::Value) -> bool {
    p.get("terminal_bridges").is_some()
        || p["definitions"]
            .as_array()
            .is_some_and(|rows| rows.iter().any(definition_requires_bridges))
        || ["instances", "local_origins"].iter().any(|field| {
            p[*field].as_array().is_some_and(|rows| {
                rows.iter()
                    .any(|r| r["ids"].get("terminal_bridges").is_some())
            })
        })
}
