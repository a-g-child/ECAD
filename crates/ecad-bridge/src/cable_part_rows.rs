//! Cable review projections and strict editor values; distinct from v30 persistence.
use ecad_app::{ActionContext, CablePartPreview};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CoreRow {
    pub id: String,
    pub designation: String,
    pub roles: Vec<String>,
    pub max_voltage_mv: Option<String>,
    pub max_current_ma: Option<String>,
    pub nominal_area_mm2: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConstructionRow {
    pub pairs: Vec<[String; 2]>,
    pub screens: Vec<Vec<String>>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PartRow {
    pub key: String,
    pub manufacturer: String,
    pub order_code: String,
    pub description: String,
    pub source: String,
    pub cores: Vec<CoreRow>,
    pub construction: Option<ConstructionRow>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RequirementRow {
    pub conductor: String,
    pub role: Option<String>,
    pub voltage_mv: Option<String>,
    pub current_ma: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AssignmentRow {
    pub part: String,
    pub cores: Vec<(String, String)>,
    pub allow_unverified: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StateRow {
    pub requirements: Vec<RequirementRow>,
    pub assignment: Option<AssignmentRow>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Edit {
    pub cable: String,
    pub source: Option<PartRow>,
    pub state: StateRow,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct RealCoreRow {
    pub wire_number: Option<String>,
    pub core_mark: Option<String>,
    pub colours: Option<Vec<String>>,
    pub id: String,
    pub label: String,
    pub nominal_area_mm2: Option<String>,
    pub end_a: String,
    pub end_b: String,
    pub spare: bool,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct CableRow {
    pub id: String,
    pub label: String,
    pub cores: Vec<RealCoreRow>,
    pub construction: Vec<String>,
    pub editable: bool,
    pub state: StateRow,
    pub status: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct FindingRow {
    pub code: String,
    pub message: String,
    pub conductor: Option<String>,
    pub part_core: Option<String>,
    pub incompatible: bool,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ReviewRow {
    pub review: String,
    pub token: Option<String>,
    pub new_part: String,
    pub new_cores: Vec<String>,
    pub selected_cable: Option<String>,
    pub cables: Vec<CableRow>,
    pub parts: Vec<PartRow>,
    pub draft: Option<serde_json::Value>,
    pub findings: Vec<FindingRow>,
    pub summary: Option<String>,
    pub error: Option<String>,
}
pub(crate) struct Review {
    pub context: ActionContext,
    pub serial: u64,
    pub row: ReviewRow,
    pub proposal: Option<CablePartPreview>,
}
impl Review {
    pub fn key(&self) -> String {
        format!("{}:{}", self.row.review, self.serial)
    }
}
