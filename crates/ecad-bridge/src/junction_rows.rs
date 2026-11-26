//! Separate transport for captured junction/splice authoring, with exact string identities.
use ecad_app::{ActionContext, JunctionPreview};
use serde::{Deserialize, Serialize};
/// Operations against one retained junction/splice creation review.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum JunctionRequest {
    /// Capture the current project/revision and reserve fresh device/terminal IDs.
    Begin {
        /// Original action context.
        context: serde_json::Value,
    },
    /// Invalidate the old proposal before parsing strict creation options.
    Preview {
        /// Retained review identity.
        review: String,
        /// Strict options, parsed after token invalidation.
        options: serde_json::Value,
    },
    /// Commit the retained proposal through the shared dispatcher.
    Commit {
        /// Latest closed proposal identity.
        token: String,
        /// Shared monotonic input identity.
        input: String,
    },
    /// Cancel only the matching review without editing the document.
    Cancel {
        /// Retained review identity.
        review: String,
        /// Shared monotonic input identity.
        input: String,
    },
}
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum JunctionKind {
    Junction,
    Splice,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct JunctionOptions {
    pub kind: JunctionKind,
    pub designation: String,
    pub terminal_number: String,
    pub subsystem: Option<String>,
    pub ends: Vec<EndInput>,
    pub remove_routes: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EndInput {
    pub conductor: String,
    pub end: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct JunctionEndRow {
    pub conductor: String,
    pub end: String,
    pub label: String,
    pub blocked: Option<String>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct JunctionRouteRow {
    pub id: String,
    pub conductor: String,
    pub view: String,
    pub view_label: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct JunctionScopeRow {
    pub id: String,
    pub label: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct JunctionRow {
    pub review: String,
    pub token: Option<String>,
    pub device: String,
    pub terminal: String,
    pub ends: Vec<JunctionEndRow>,
    pub routes: Vec<JunctionRouteRow>,
    pub subsystems: Vec<JunctionScopeRow>,
}
pub(crate) struct JunctionReview {
    pub context: ActionContext,
    pub row: JunctionRow,
    pub serial: u64,
    pub proposal: Option<JunctionPreview>,
}
impl JunctionReview {
    pub fn key(&self) -> String {
        format!("{}:{}", self.row.review, self.serial)
    }
}
