//! Transport-only captured occurrence choices and before/after source changes.
use ecad_app::{ActionContext, SubsystemAdoptionPreview};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize)]
pub(crate) struct OccurrenceRow {
    pub id: String,
    pub label: String,
    pub current: String,
    pub local: bool,
    pub choices: Vec<String>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct SourceRow {
    pub key: String,
    pub label: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ChangeRow {
    pub kind: String,
    pub id: String,
    pub operation: String,
    pub before: Vec<String>,
    pub after: Vec<String>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ReviewRow {
    pub review: String,
    pub token: Option<String>,
    pub selected_root: Option<String>,
    pub occurrences: Vec<OccurrenceRow>,
    pub sources: Vec<SourceRow>,
    pub draft: Option<serde_json::Value>,
    pub changes: Vec<ChangeRow>,
    pub observations: Vec<String>,
    pub summary: Option<String>,
    pub error: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Edit {
    pub root: String,
    pub target: String,
}
pub(crate) struct Review {
    pub context: ActionContext,
    pub row: ReviewRow,
    pub serial: u64,
    pub proposal: Option<SubsystemAdoptionPreview>,
}
impl Review {
    pub fn key(&self) -> String {
        format!("{}:{}", self.row.review, self.serial)
    }
}
