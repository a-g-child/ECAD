//! Strict manufacturer review envelopes and transient read projections; no persistence structs.
use ecad_app::{ActionContext, DevicePartPreview};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct InterfaceRow {
    pub family: String,
    pub keying: String,
    pub gender: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ContactRow {
    pub id: String,
    pub designation: String,
    pub roles: Vec<String>,
    pub max_voltage_mv: Option<String>,
    pub max_current_ma: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PartRow {
    pub key: String,
    pub manufacturer: String,
    pub order_code: String,
    pub description: String,
    pub source: String,
    pub kind: String,
    pub interface: Option<InterfaceRow>,
    pub terminals: Vec<ContactRow>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RequirementRow {
    pub terminal: String,
    pub role: Option<String>,
    pub voltage_mv: Option<String>,
    pub current_ma: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RequirementsRow {
    pub kind: Option<String>,
    pub interface: Option<InterfaceRow>,
    pub terminals: Vec<RequirementRow>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AssignmentRow {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub selection_only: bool,
    pub part: String,
    pub terminals: Vec<(String, Option<String>)>,
    pub allow_unverified: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StateRow {
    pub requirements: RequirementsRow,
    pub assignment: Option<AssignmentRow>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Edit {
    pub device: String,
    pub source: Option<PartRow>,
    pub state: StateRow,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct DeviceSymbolRow {
    pub selection_only: bool,
    pub connector: Option<String>,
    pub body: crate::symbol_workspace::SymbolBodyRow,
    pub terminals: Vec<(String, String)>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct DeviceRow {
    pub mapping: Option<crate::symbol_part_mapping::MappingRow>,
    pub symbol: Option<DeviceSymbolRow>,
    pub id: String,
    pub label: String,
    pub terminals: Vec<(String, String)>,
    pub editable: bool,
    pub state: StateRow,
    pub status: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct FindingRow {
    pub code: String,
    pub message: String,
    pub terminal: Option<String>,
    pub part_terminal: Option<String>,
    pub incompatible: bool,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ReviewRow {
    pub catalogue_series: std::collections::BTreeMap<String, String>,
    pub catalogue_numbers: std::collections::BTreeMap<String, String>,
    pub mappings: Vec<crate::symbol_part_mapping::MappingRow>,
    pub connections:
        std::collections::BTreeMap<String, Vec<crate::part_reference_review::EndpointRow>>,
    pub review: String,
    pub token: Option<String>,
    pub new_part: String,
    pub new_contacts: Vec<String>,
    pub selected_device: Option<String>,
    pub devices: Vec<DeviceRow>,
    pub parts: Vec<PartRow>,
    pub catalogue_parts: Vec<String>,
    pub catalogue_records:
        std::collections::BTreeMap<String, crate::manufacturer_catalogue_rows::RecordRow>,
    pub catalogue_pictures: std::collections::BTreeMap<
        String,
        crate::manufacturer_library_details::ReferencePictureRow,
    >,
    pub catalogue_warning: Option<String>,
    pub draft: Option<serde_json::Value>,
    pub findings: Vec<FindingRow>,
    pub summary: Option<String>,
    pub error: Option<String>,
}
pub(crate) struct Review {
    pub context: ActionContext,
    pub serial: u64,
    pub row: ReviewRow,
    pub proposal: Option<DevicePartPreview>,
    pub catalogue_sources: Vec<std::sync::Arc<ecad_domain::ManufacturerPart>>,
}
impl Review {
    pub fn key(&self) -> String {
        format!("{}:{}", self.row.review, self.serial)
    }
}

#[derive(Default)]
pub(crate) struct CatalogueSources {
    pub catalogue_series: std::collections::BTreeMap<String, String>,
    pub catalogue_numbers: std::collections::BTreeMap<String, String>,
    pub mappings: Vec<crate::symbol_part_mapping::MappingRow>,
    pub bodies: Vec<std::sync::Arc<ecad_domain::ManufacturerPart>>,
    pub records: std::collections::BTreeMap<String, crate::manufacturer_catalogue_rows::RecordRow>,
    pub pictures: std::collections::BTreeMap<
        String,
        crate::manufacturer_library_details::ReferencePictureRow,
    >,
    pub warning: Option<String>,
}
