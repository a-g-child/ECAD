//! Strict project v29 declarations, generic requirements and explicit real-terminal maps.
use crate::ProjectFileError;
use ecad_domain::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PartsData {
    sources: Vec<PartData>,
    devices: Vec<StateData>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PartData {
    definition: String,
    revision: String,
    manufacturer: String,
    order_code: String,
    description: String,
    source: String,
    kind: String,
    interface: Option<InterfaceData>,
    terminals: Vec<TerminalData>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct InterfaceData {
    family: String,
    keying: String,
    gender: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TerminalData {
    id: String,
    designation: String,
    roles: Vec<String>,
    max_voltage_mv: Option<String>,
    max_current_ma: Option<String>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StateData {
    device: String,
    kind: Option<String>,
    interface: Option<InterfaceData>,
    requirements: Vec<RequirementData>,
    assignment: Option<AssignmentData>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RequirementData {
    terminal: String,
    role: Option<String>,
    voltage_mv: Option<String>,
    current_ma: Option<String>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AssignmentData {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    selection_only: bool,
    definition: String,
    revision: String,
    mapping: Vec<MappingData>,
    allow_unverified: bool,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MappingData {
    part_terminal: String,
    terminal: Option<String>,
}
fn invalid(s: &str) -> ProjectFileError {
    ModelError::from(PartError::Invalid(s.into())).into()
}
fn kind(k: PartKind) -> String {
    match k {
        PartKind::Device => "device",
        PartKind::Connector => "connector",
    }
    .into()
}
fn parse_kind(s: String) -> Result<PartKind, ProjectFileError> {
    match s.as_str() {
        "device" => Ok(PartKind::Device),
        "connector" => Ok(PartKind::Connector),
        _ => Err(invalid("Unknown part classification")),
    }
}
pub(super) fn role(r: TerminalRole) -> String {
    match r {
        TerminalRole::Passive => "passive",
        TerminalRole::Signal => "signal",
        TerminalRole::Supply => "supply",
        TerminalRole::Return => "return",
        TerminalRole::ProtectiveEarth => "protective_earth",
        TerminalRole::Shield => "shield",
    }
    .into()
}
pub(super) fn parse_role(s: String) -> Result<TerminalRole, ProjectFileError> {
    match s.as_str() {
        "passive" => Ok(TerminalRole::Passive),
        "signal" => Ok(TerminalRole::Signal),
        "supply" => Ok(TerminalRole::Supply),
        "return" => Ok(TerminalRole::Return),
        "protective_earth" => Ok(TerminalRole::ProtectiveEarth),
        "shield" => Ok(TerminalRole::Shield),
        _ => Err(invalid("Unknown terminal function")),
    }
}
fn number(s: Option<String>) -> Result<Option<u64>, ProjectFileError> {
    s.map(|s| {
        s.parse()
            .map_err(|_| invalid("Use exact unsigned integer millivolts/milliamperes"))
    })
    .transpose()
}
impl From<&ConnectorInterface> for InterfaceData {
    fn from(i: &ConnectorInterface) -> Self {
        Self {
            family: i.family.clone(),
            keying: i.keying.clone(),
            gender: match i.gender {
                PartContactGender::Pin => "pin",
                PartContactGender::Socket => "socket",
                PartContactGender::Genderless => "genderless",
            }
            .into(),
        }
    }
}
impl InterfaceData {
    fn parse(self) -> Result<ConnectorInterface, ProjectFileError> {
        Ok(ConnectorInterface {
            family: self.family,
            keying: self.keying,
            gender: match self.gender.as_str() {
                "pin" => PartContactGender::Pin,
                "socket" => PartContactGender::Socket,
                "genderless" => PartContactGender::Genderless,
                _ => return Err(invalid("Unknown declared contact gender")),
            },
        })
    }
}
impl PartsData {
    pub(crate) fn encode(p: &Project) -> Option<Self> {
        if p.manufacturer_parts().len() == 0 && p.device_part_states().len() == 0 {
            return None;
        }
        Some(Self {
            sources: p
                .manufacturer_parts()
                .map(|p| PartData::from(p.as_ref()))
                .collect(),
            devices: p
                .device_part_states()
                .map(|(d, s)| StateData {
                    device: d.to_string(),
                    kind: s.requirements.kind.map(kind),
                    interface: s.requirements.interface.as_ref().map(Into::into),
                    requirements: s
                        .requirements
                        .terminals
                        .iter()
                        .map(|(t, r)| RequirementData {
                            terminal: t.to_string(),
                            role: r.role.map(role),
                            voltage_mv: r.voltage_mv.map(|n| n.to_string()),
                            current_ma: r.current_ma.map(|n| n.to_string()),
                        })
                        .collect(),
                    assignment: s.assignment.as_ref().map(|a| AssignmentData {
                        selection_only: a.selection_only,
                        definition: a.part.definition.to_string(),
                        revision: a.part.revision.to_string(),
                        mapping: a
                            .terminals
                            .iter()
                            .map(|(p, t)| MappingData {
                                part_terminal: p.to_string(),
                                terminal: t.map(|t| t.to_string()),
                            })
                            .collect(),
                        allow_unverified: a.allow_unverified,
                    }),
                })
                .collect(),
        })
    }
    pub(crate) fn install(self, p: &mut Project) -> Result<(), ProjectFileError> {
        for source in self.sources {
            let source = source.parse()?;
            if p.manufacturer_part(source.reference()).is_some() {
                return Err(invalid("Duplicate immutable part reference"));
            }
            p.insert_manufacturer_part(source)?;
        }
        let mut seen = BTreeSet::new();
        for row in self.devices {
            let device = row.device.parse()?;
            if !seen.insert(device) {
                return Err(invalid("Duplicate part-state device"));
            }
            let mut terminals = BTreeMap::new();
            for r in row.requirements {
                if terminals
                    .insert(
                        r.terminal.parse()?,
                        TerminalRequirement {
                            role: r.role.map(parse_role).transpose()?,
                            voltage_mv: number(r.voltage_mv)?,
                            current_ma: number(r.current_ma)?,
                        },
                    )
                    .is_some()
                {
                    return Err(invalid("Duplicate requirement terminal"));
                }
            }
            let assignment = row
                .assignment
                .map(|a| {
                    let mut terminals = BTreeMap::new();
                    for m in a.mapping {
                        if terminals
                            .insert(
                                m.part_terminal.parse()?,
                                m.terminal.map(|t| t.parse()).transpose()?,
                            )
                            .is_some()
                        {
                            return Err(invalid("Duplicate mapped part terminal"));
                        }
                    }
                    Ok(PartAssignment {
                        selection_only: a.selection_only,
                        part: ManufacturerPartRef {
                            definition: a.definition.parse()?,
                            revision: a.revision.parse()?,
                        },
                        terminals,
                        allow_unverified: a.allow_unverified,
                    })
                })
                .transpose()?;
            let state = DevicePartState {
                requirements: DevicePartRequirements {
                    kind: row.kind.map(parse_kind).transpose()?,
                    interface: row.interface.map(InterfaceData::parse).transpose()?,
                    terminals,
                },
                assignment,
            };
            if state == DevicePartState::default() {
                return Err(invalid("Do not persist empty part-state records"));
            }
            p.set_device_part_state(device, state)?;
        }
        Ok(())
    }
}
pub(crate) fn deserialize<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<PartsData>, D::Error> {
    PartsData::deserialize(d).map(Some)
}

impl From<&ManufacturerPart> for PartData {
    fn from(p: &ManufacturerPart) -> Self {
        let c = p.content();
        Self {
            definition: c.reference.definition.to_string(),
            revision: c.reference.revision.to_string(),
            manufacturer: c.manufacturer.clone(),
            order_code: c.order_code.clone(),
            description: c.description.clone(),
            source: c.source.clone(),
            kind: kind(c.kind),
            interface: c.interface.as_ref().map(Into::into),
            terminals: c
                .terminals
                .iter()
                .map(|t| TerminalData {
                    id: t.id.to_string(),
                    designation: t.designation.clone(),
                    roles: t.roles.iter().copied().map(role).collect(),
                    max_voltage_mv: t.max_voltage_mv.map(|n| n.to_string()),
                    max_current_ma: t.max_current_ma.map(|n| n.to_string()),
                })
                .collect(),
        }
    }
}
impl PartData {
    pub(crate) fn parse(self) -> Result<Arc<ManufacturerPart>, ProjectFileError> {
        let source = self;
        let reference = ManufacturerPartRef {
            definition: source.definition.parse()?,
            revision: source.revision.parse()?,
        };
        let terminals = source
            .terminals
            .into_iter()
            .map(|t| {
                let mut roles = BTreeSet::new();
                for r in t.roles {
                    if !roles.insert(parse_role(r)?) {
                        return Err(invalid("Duplicate terminal role"));
                    }
                }
                Ok(PartTerminal {
                    id: t.id.parse()?,
                    designation: t.designation,
                    roles,
                    max_voltage_mv: number(t.max_voltage_mv)?,
                    max_current_ma: number(t.max_current_ma)?,
                })
            })
            .collect::<Result<Vec<_>, ProjectFileError>>()?;
        ManufacturerPart::new(ManufacturerPartContent {
            reference,
            manufacturer: source.manufacturer,
            order_code: source.order_code,
            description: source.description,
            source: source.source,
            kind: parse_kind(source.kind)?,
            interface: source.interface.map(InterfaceData::parse).transpose()?,
            terminals,
        })
        .map(Arc::new)
        .map_err(Into::into)
    }
}
