//! Captured installed-bridge transport; identities and scope references are exact strings.
use ecad_app::{ActionContext, TerminalBridgePreview};
use serde::{Deserialize, Serialize};
/// One retained installed-bridge review protocol.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum TerminalBridgeRequest {
    /// Capture project revision and reserve a fresh bridge ID.
    Begin {
        /// Original project action context.
        context: serde_json::Value,
    },
    /// Invalidate prior proposals before parsing an explicit edit.
    Preview {
        /// Captured review identity.
        review: String,
        /// Strict insert/replace/remove intent.
        edit: serde_json::Value,
    },
    /// Apply only the accepted closed proposal through shared dispatch.
    Commit {
        /// Accepted proposal identity.
        token: String,
        /// Monotonic host input ID.
        input: String,
    },
    /// Release only the matching review without document edits.
    Cancel {
        /// Captured review identity.
        review: String,
        /// Monotonic host input ID.
        input: String,
    },
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum BridgeEdit {
    Upsert {
        id: String,
        subsystem: Option<String>,
        terminals: Vec<String>,
    },
    Remove {
        id: String,
    },
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct BridgeBodyRow {
    pub id: String,
    pub subsystem: Option<String>,
    pub terminals: Vec<String>,
    pub pinned: bool,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct BridgeTerminalRow {
    pub id: String,
    pub label: String,
    pub subsystem: Option<String>,
    pub allowed: bool,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct BridgeScopeRow {
    pub id: String,
    pub label: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct BridgeChangeRow {
    pub before: Option<BridgeBodyRow>,
    pub after: Option<BridgeBodyRow>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct TerminalBridgeRow {
    pub review: String,
    pub token: Option<String>,
    pub new_id: String,
    pub bridges: Vec<BridgeBodyRow>,
    pub terminals: Vec<BridgeTerminalRow>,
    pub scopes: Vec<BridgeScopeRow>,
    pub change: Option<BridgeChangeRow>,
}
pub(crate) struct BridgeReview {
    pub context: ActionContext,
    pub row: TerminalBridgeRow,
    pub serial: u64,
    pub proposal: Option<TerminalBridgePreview>,
}
impl BridgeReview {
    pub fn key(&self) -> String {
        format!("{}:{}", self.row.review, self.serial)
    }
}
