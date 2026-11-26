//! Termination review transport, distinct from authoritative electrical objects and persistence.
use crate::dto::SceneRow;
use ecad_app::ActionContext;
use ecad_domain::*;
use serde::{Deserialize, Serialize};
/// Captured endpoint review and closed proposal operations.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum TerminationRequest {
    /// Capture exactly one selected conductor or route.
    Begin {
        /// Original revision and selection.
        context: serde_json::Value,
    },
    /// Replace any prior proposal, validating every route disposition.
    Preview {
        /// Captured review identity.
        review: String,
        /// Explicit A or B, never inferred from coordinates.
        end: String,
        /// Existing terminal identity, or None to disconnect.
        terminal: Option<String>,
        /// Exactly one disposition for each existing route.
        routes: Vec<TerminationMapping>,
    },
    /// Commit the retained complete proposal without re-querying anchors.
    Commit {
        /// Exact closed proposal.
        token: String,
        /// Shared monotonic input identity.
        input: String,
    },
    /// Drop only this captured review; document/history remain unchanged.
    Cancel {
        /// Exact captured review.
        review: String,
        /// Shared monotonic input identity.
        input: String,
    },
}
/// One explicit drawing disposition; `free`, `remove`, or `anchor` with an exact identity.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TerminationMapping {
    /// Existing route identity from the captured review.
    pub route: String,
    /// Explicit free/remove/anchor choice.
    pub disposition: String,
    /// Required only for anchor disposition.
    pub anchor: Option<String>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct TerminalRow {
    pub id: String,
    pub label: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct AnchorRow {
    pub id: String,
    pub terminal: String,
    pub label: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct RouteRow {
    pub id: String,
    pub view: String,
    pub label: String,
    pub sheets: Vec<String>,
    pub anchors: [Option<String>; 2],
    pub choices: Vec<AnchorRow>,
    pub before: SceneRow,
    pub after: Option<SceneRow>,
    pub removed: bool,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct TerminationRow {
    pub review: String,
    pub token: Option<String>,
    pub conductor: String,
    pub endpoints: [Option<String>; 2],
    pub terminals: Vec<TerminalRow>,
    pub routes: Vec<RouteRow>,
    pub proposed_end: Option<String>,
    pub proposed_terminal: Option<String>,
}
pub(crate) struct TerminationReview {
    pub context: ActionContext,
    pub row: TerminationRow,
    pub serial: u64,
    pub proposal: Option<ecad_app::TerminationPreview>,
}
impl TerminationReview {
    pub fn key(&self) -> String {
        format!("{}:{}", self.row.review, self.serial)
    }
}
pub(crate) fn terminal_label(project: &Project, id: TerminalId) -> String {
    terminal_designation(project, id)
        .map(|name| format!("{name} · {id}"))
        .unwrap_or_else(|| id.to_string())
}
pub(crate) fn terminal_designation(project: &Project, id: TerminalId) -> Option<String> {
    project
        .terminal_owner(id)
        .and_then(|owner| project.device(owner))
        .and_then(|device| {
            device
                .terminals()
                .find(|t| t.id() == id)
                .map(|terminal| format!("{}:{}", device.designation(), terminal.number()))
        })
}
