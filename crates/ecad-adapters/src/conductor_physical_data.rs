//! Versioned physical conductor records shared by project v22 and reusable body v4/library v2.
use crate::ProjectFileError;
use ecad_domain::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PhysicalData {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    core_mark: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    colours: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    nominal_area_um2: Option<String>,
}
impl From<&ConductorPhysical> for PhysicalData {
    fn from(p: &ConductorPhysical) -> Self {
        Self {
            core_mark: p.core_mark.as_ref().map(|m| m.as_str().to_owned()),
            colours: p.colours.as_ref().map(|c| c.descriptions().to_vec()),
            nominal_area_um2: p.nominal_area.map(|a| a.square_micrometres().to_string()),
        }
    }
}
impl TryFrom<PhysicalData> for ConductorPhysical {
    type Error = ProjectFileError;
    fn try_from(p: PhysicalData) -> Result<Self, Self::Error> {
        let area = p
            .nominal_area_um2
            .map(|value| {
                if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(ConductorPhysicalError::Area);
                }
                NominalArea::new(value.parse().map_err(|_| ConductorPhysicalError::Area)?)
            })
            .transpose()
            .map_err(ModelError::from)?;
        Ok(Self {
            core_mark: p
                .core_mark
                .map(CoreMark::new)
                .transpose()
                .map_err(ModelError::from)?,
            colours: p
                .colours
                .map(PhysicalColours::new)
                .transpose()
                .map_err(ModelError::from)?,
            nominal_area: area,
        })
    }
}

pub(crate) fn project_has_physical(p: &Project) -> bool {
    p.conductors().any(|c| !c.physical().is_empty())
        || p.definitions()
            .any(|d| d.content().conductors().any(|c| !c.physical().is_empty()))
}

/// Check field presence before normalization so older envelopes cannot smuggle newer data.
pub(crate) fn body_requires_physical(body: &serde_json::Value) -> bool {
    body["conductors"]
        .as_array()
        .is_some_and(|rows| rows.iter().any(|c| c.get("physical").is_some()))
}
pub(crate) fn definition_requires_physical(definition: &serde_json::Value) -> bool {
    definition["body"]["schema_version"] == 4 || body_requires_physical(&definition["body"])
}
