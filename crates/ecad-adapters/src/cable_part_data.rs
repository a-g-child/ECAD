//! Strict outer project v30 cable declarations and independent occurrence requirements/maps.
use crate::ProjectFileError;
use ecad_domain::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CablePartsData {
    sources: Vec<PartData>,
    cables: Vec<StateData>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReferenceData {
    definition: String,
    revision: String,
}
impl From<ManufacturerPartRef> for ReferenceData {
    fn from(r: ManufacturerPartRef) -> Self {
        Self {
            definition: r.definition.to_string(),
            revision: r.revision.to_string(),
        }
    }
}
impl ReferenceData {
    fn parse(self) -> Result<ManufacturerPartRef, ProjectFileError> {
        Ok(ManufacturerPartRef {
            definition: self.definition.parse()?,
            revision: self.revision.parse()?,
        })
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PartData {
    reference: ReferenceData,
    manufacturer: String,
    order_code: String,
    description: String,
    source: String,
    cores: Vec<CoreData>,
    construction: Option<ConstructionData>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CoreData {
    id: String,
    designation: String,
    roles: Vec<String>,
    max_voltage_mv: Option<String>,
    max_current_ma: Option<String>,
    nominal_area_um2: Option<String>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConstructionData {
    pairs: Vec<[String; 2]>,
    screens: Vec<Vec<String>>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StateData {
    cable: String,
    requirements: Vec<RequirementData>,
    assignment: Option<AssignmentData>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RequirementData {
    conductor: String,
    role: Option<String>,
    voltage_mv: Option<String>,
    current_ma: Option<String>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AssignmentData {
    reference: ReferenceData,
    cores: Vec<MappingData>,
    allow_unverified: bool,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MappingData {
    part_core: String,
    conductor: String,
}
fn invalid(s: &str) -> ProjectFileError {
    ModelError::from(PartError::Invalid(s.into())).into()
}
fn number(s: Option<String>) -> Result<Option<u64>, ProjectFileError> {
    s.map(|s| {
        s.parse()
            .map_err(|_| invalid("Use exact unsigned integer cable values"))
    })
    .transpose()
}
impl CablePartsData {
    pub(crate) fn encode(p: &Project) -> Option<Self> {
        if p.cable_parts().len() == 0 && p.cable_part_states().len() == 0 {
            return None;
        }
        Some(Self {
            sources: p
                .cable_parts()
                .map(|p| {
                    let c = p.content();
                    PartData {
                        reference: c.reference.into(),
                        manufacturer: c.manufacturer.clone(),
                        order_code: c.order_code.clone(),
                        description: c.description.clone(),
                        source: c.source.clone(),
                        cores: c
                            .cores
                            .iter()
                            .map(|c| CoreData {
                                id: c.id.to_string(),
                                designation: c.designation.clone(),
                                roles: c
                                    .roles
                                    .iter()
                                    .copied()
                                    .map(crate::manufacturer_part_data::role)
                                    .collect(),
                                max_voltage_mv: c.max_voltage_mv.map(|v| v.to_string()),
                                max_current_ma: c.max_current_ma.map(|v| v.to_string()),
                                nominal_area_um2: c
                                    .nominal_area
                                    .map(|v| v.square_micrometres().to_string()),
                            })
                            .collect(),
                        construction: c.construction.as_ref().map(|c| ConstructionData {
                            pairs: c.pairs.iter().map(|a| a.map(|id| id.to_string())).collect(),
                            screens: c
                                .screens
                                .iter()
                                .map(|s| s.iter().map(|id| id.to_string()).collect())
                                .collect(),
                        }),
                    }
                })
                .collect(),
            cables: p
                .cable_part_states()
                .map(|(id, s)| StateData {
                    cable: id.to_string(),
                    requirements: s
                        .requirements
                        .iter()
                        .map(|(id, r)| RequirementData {
                            conductor: id.to_string(),
                            role: r.role.map(crate::manufacturer_part_data::role),
                            voltage_mv: r.voltage_mv.map(|v| v.to_string()),
                            current_ma: r.current_ma.map(|v| v.to_string()),
                        })
                        .collect(),
                    assignment: s.assignment.as_ref().map(|a| AssignmentData {
                        reference: a.part.into(),
                        cores: a
                            .cores
                            .iter()
                            .map(|(p, c)| MappingData {
                                part_core: p.to_string(),
                                conductor: c.to_string(),
                            })
                            .collect(),
                        allow_unverified: a.allow_unverified,
                    }),
                })
                .collect(),
        })
    }
    pub(crate) fn install(self, p: &mut Project) -> Result<(), ProjectFileError> {
        for s in self.sources {
            let reference = s.reference.parse()?;
            if p.cable_part(reference).is_some() {
                return Err(invalid("Duplicate cable part reference"));
            }
            let cores = s
                .cores
                .into_iter()
                .map(|c| {
                    let mut roles = BTreeSet::new();
                    for r in c.roles {
                        if !roles.insert(crate::manufacturer_part_data::parse_role(r)?) {
                            return Err(invalid("Duplicate core role"));
                        }
                    }
                    Ok(CablePartCore {
                        id: c.id.parse()?,
                        designation: c.designation,
                        roles,
                        max_voltage_mv: number(c.max_voltage_mv)?,
                        max_current_ma: number(c.max_current_ma)?,
                        nominal_area: number(c.nominal_area_um2)?
                            .map(NominalArea::new)
                            .transpose()
                            .map_err(ModelError::from)?,
                    })
                })
                .collect::<Result<Vec<_>, ProjectFileError>>()?;
            let construction = s
                .construction
                .map(|c| {
                    let pairs = c
                        .pairs
                        .into_iter()
                        .map(|[a, b]| Ok([a.parse()?, b.parse()?]))
                        .collect::<Result<Vec<_>, ProjectFileError>>()?;
                    let screens = c
                        .screens
                        .into_iter()
                        .map(|s| {
                            let mut set = BTreeSet::new();
                            for id in s {
                                if !set.insert(id.parse()?) {
                                    return Err(invalid("Duplicate screen coverage core"));
                                }
                            }
                            Ok(set)
                        })
                        .collect::<Result<Vec<_>, ProjectFileError>>()?;
                    Ok::<_, ProjectFileError>(CablePartConstruction { pairs, screens })
                })
                .transpose()?;
            p.insert_cable_part(Arc::new(CablePart::new(CablePartContent {
                reference,
                manufacturer: s.manufacturer,
                order_code: s.order_code,
                description: s.description,
                source: s.source,
                cores,
                construction,
            })?))?;
        }
        let mut seen = BTreeSet::new();
        for row in self.cables {
            let id = row.cable.parse()?;
            if !seen.insert(id) {
                return Err(invalid("Duplicate cable part state"));
            }
            let mut requirements = BTreeMap::new();
            for r in row.requirements {
                if requirements
                    .insert(
                        r.conductor.parse()?,
                        CoreRequirement {
                            role: r
                                .role
                                .map(crate::manufacturer_part_data::parse_role)
                                .transpose()?,
                            voltage_mv: number(r.voltage_mv)?,
                            current_ma: number(r.current_ma)?,
                        },
                    )
                    .is_some()
                {
                    return Err(invalid("Duplicate core requirement"));
                }
            }
            let assignment = row
                .assignment
                .map(|a| {
                    let mut cores = BTreeMap::new();
                    for m in a.cores {
                        if cores
                            .insert(m.part_core.parse()?, m.conductor.parse()?)
                            .is_some()
                        {
                            return Err(invalid("Duplicate part-core mapping"));
                        }
                    }
                    Ok::<_, ProjectFileError>(CablePartAssignment {
                        part: a.reference.parse()?,
                        cores,
                        allow_unverified: a.allow_unverified,
                    })
                })
                .transpose()?;
            let state = CablePartState {
                requirements,
                assignment,
            };
            if state == CablePartState::default() {
                return Err(invalid("Do not persist empty cable part state records"));
            }
            p.set_cable_part_state(id, state)?;
        }
        Ok(())
    }
}
pub(crate) fn deserialize<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<CablePartsData>, D::Error> {
    CablePartsData::deserialize(d).map(Some)
}
