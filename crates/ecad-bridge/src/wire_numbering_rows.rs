//! Strict transport for retained project numbering; IDs, integer parameters and counts are strings.
use ecad_app::{ActionContext, WireNumberingPreview};
use serde::{Deserialize, Serialize};

/// Operations against one captured conductor numbering review.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum WireNumberingRequest {
    /// Capture the original conductor-only selection and project revision.
    Begin {
        /// Exact project/selection/focus context.
        context: serde_json::Value,
    },
    /// Invalidate the preceding proposal before parsing exact literal/integer options.
    Preview {
        /// Retained review identity.
        review: String,
        /// Strict options parsed only after proposal invalidation.
        options: serde_json::Value,
    },
    /// Apply the retained closed map, without regenerating numbers or selecting new targets.
    Commit {
        /// Latest accepted preview identity.
        token: String,
        /// Shared monotonic host input identity.
        input: String,
    },
    /// Cancel only the matching retained review, preserving data and redo.
    Cancel {
        /// Retained review identity.
        review: String,
        /// Shared monotonic host input identity.
        input: String,
    },
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NumberingOptions {
    pub replace_existing: bool,
    pub prefix: String,
    pub suffix: String,
    pub start: String,
    pub step: String,
    pub min_digits: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct NumberingChangeRow {
    pub conductor: String,
    pub before: Option<String>,
    pub after: Option<String>,
    pub preserved: bool,
    pub changed: bool,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct WireNumberingRow {
    pub review: String,
    pub token: Option<String>,
    pub rows: Vec<NumberingChangeRow>,
    pub changed: String,
}
pub(crate) struct NumberingReview {
    pub context: ActionContext,
    pub row: WireNumberingRow,
    pub serial: u64,
    pub proposal: Option<WireNumberingPreview>,
}
impl NumberingReview {
    pub fn key(&self) -> String {
        format!("{}:{}", self.row.review, self.serial)
    }
}
