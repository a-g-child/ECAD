//! Shared strict captured-review protocol; domain-specific payloads remain separate.
use serde::Deserialize;
/// Captured part mapping operations shared by browser and native delivery.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum PartReviewRequest {
    /// Capture current real occurrences and immutable offline sources.
    Begin {
        /// Original action context.
        context: serde_json::Value,
    },
    /// Retain unfinished exact editor values and invalidate the previous proposal.
    Draft {
        /// Matching retained review.
        review: String,
        /// Complete unfinished editor state.
        edit: serde_json::Value,
    },
    /// Validate and close the complete explicit proposal.
    Preview {
        /// Matching retained review.
        review: String,
        /// Complete editor state.
        edit: serde_json::Value,
    },
    /// Commit a previously accepted closed proposal through the registered action.
    Commit {
        /// Exact accepted proposal.
        token: String,
        /// Shared monotonic input identity.
        input: String,
    },
    /// Release the matching review without document edits.
    Cancel {
        /// Matching retained review.
        review: String,
        /// Shared monotonic input identity.
        input: String,
    },
}
