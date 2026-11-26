//! Captured cable review DTOs; semantic endpoints and exact identities remain strings.
use crate::dto::BridgeError;
use ecad_app::{ActionContext, CablePreview};
use ecad_domain::*;
use serde::{Deserialize, Serialize};
/// Project-wide cable grouping review operations.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum CableRequest {
    /// Capture one project revision and allocate one retained new-cable identity.
    Begin {
        /// Captured project context.
        context: serde_json::Value,
    },
    /// Invalidate the old proposal before parsing a complete grouping edit.
    Preview {
        /// Current review identity.
        review: String,
        /// Strict upsert/remove edit, parsed after token invalidation.
        edit: serde_json::Value,
    },
    /// Commit the closed candidate without reallocating cable identities or re-reading membership.
    Commit {
        /// Current proposal token.
        token: String,
        /// Shared monotonic input identity.
        input: String,
    },
    /// Cancel only the matching retained review.
    Cancel {
        /// Current review identity.
        review: String,
        /// Shared monotonic input identity.
        input: String,
    },
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum CableEdit {
    Structure {
        id: String,
        structure: crate::cable_structure_rows::CableStructureRow,
    },
    Upsert {
        id: String,
        designation: String,
        endpoints: [String; 2],
        conductors: Vec<String>,
        transfers: Vec<String>,
        #[serde(default)]
        new_spares: Option<String>,
        #[serde(default)]
        physical: std::collections::BTreeMap<String, PhysicalRow>,
    },
    Remove {
        id: String,
    },
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct CableRow {
    pub structure: crate::cable_structure_rows::CableStructureRow,
    pub id: String,
    pub designation: String,
    pub endpoints: [String; 2],
    pub conductors: Vec<String>,
}
impl From<&Cable> for CableRow {
    fn from(c: &Cable) -> Self {
        Self {
            id: c.id().to_string(),
            structure: c.structure().into(),
            designation: c.designation().into(),
            endpoints: [
                endpoint_key(c.endpoint(End::A)),
                endpoint_key(c.endpoint(End::B)),
            ],
            conductors: c.conductors().map(|id| id.to_string()).collect(),
        }
    }
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct EndpointRow {
    pub id: String,
    pub label: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct CoreRow {
    pub physical: PhysicalRow,
    pub id: String,
    pub label: String,
    pub endpoints: [Option<String>; 2],
    pub cable: Option<String>,
    pub routes: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct CableChange {
    pub id: String,
    pub before: Option<CableRow>,
    pub after: Option<CableRow>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct CableReviewRow {
    pub pinned: Vec<String>,
    pub structure_ids: crate::cable_structure_rows::StructureIds,
    pub terminals: Vec<crate::cable_structure_rows::StructureTerminal>,
    pub review: String,
    pub token: Option<String>,
    pub new_id: String,
    pub selected_id: Option<String>,
    pub cables: Vec<CableRow>,
    pub endpoints: Vec<EndpointRow>,
    pub conductors: Vec<CoreRow>,
    pub changes: Vec<CableChange>,
    pub new_spares: Vec<String>,
}
pub(crate) struct CableReview {
    pub context: ActionContext,
    pub row: CableReviewRow,
    pub serial: u64,
    pub proposal: Option<CablePreview>,
    pub preset_cores: std::collections::BTreeMap<u16, ConductorPhysical>,
    pub preset_class: String,
    pub preset_area: Option<ecad_domain::NominalArea>,
    pub spare_pool: Vec<ConductorId>,
}
impl CableReview {
    pub fn key(&self) -> String {
        format!("{}:{}", self.row.review, self.serial)
    }
}
pub(crate) fn endpoint_key(e: CableEndpoint) -> String {
    match e {
        CableEndpoint::Device(id) => format!("device:{id}"),
        CableEndpoint::Subsystem(id) => format!("subsystem:{id}"),
    }
}
pub(crate) fn endpoint(value: &str) -> Result<CableEndpoint, BridgeError> {
    let (kind, id) = value
        .split_once(':')
        .ok_or_else(|| BridgeError::new("cables", "Choose an explicit cable endpoint"))?;
    match kind {
        "device" => Ok(CableEndpoint::Device(
            id.parse().map_err(|e| BridgeError::new("cables", e))?,
        )),
        "subsystem" => Ok(CableEndpoint::Subsystem(
            id.parse().map_err(|e| BridgeError::new("cables", e))?,
        )),
        _ => Err(BridgeError::new("cables", "Unknown cable endpoint kind")),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PhysicalRow {
    mark: String,
    colours: Vec<String>,
    area_mm2: String,
}
impl From<&ConductorPhysical> for PhysicalRow {
    fn from(p: &ConductorPhysical) -> Self {
        Self {
            mark: p
                .core_mark
                .as_ref()
                .map(|m| m.as_str().to_owned())
                .unwrap_or_default(),
            colours: p
                .colours
                .as_ref()
                .map(|c| c.descriptions().to_vec())
                .unwrap_or_default(),
            area_mm2: p.nominal_area.map(|a| a.format_mm2()).unwrap_or_default(),
        }
    }
}
impl TryFrom<PhysicalRow> for ConductorPhysical {
    type Error = ConductorPhysicalError;
    fn try_from(p: PhysicalRow) -> Result<Self, Self::Error> {
        Ok(Self {
            core_mark: (!p.mark.is_empty())
                .then(|| CoreMark::new(p.mark))
                .transpose()?,
            colours: (!p.colours.is_empty())
                .then(|| PhysicalColours::new(p.colours))
                .transpose()?,
            nominal_area: (!p.area_mm2.is_empty())
                .then(|| NominalArea::parse_mm2(&p.area_mm2))
                .transpose()?,
        })
    }
}
