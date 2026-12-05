//! Exact string-valued manufacturer editor conversion and deterministic finding descriptions.
use crate::{BridgeError, manufacturer_part_rows::*};
use ecad_domain::*;
use std::collections::{BTreeMap, BTreeSet};
pub(crate) fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("manufacturer_part", e)
}
pub(crate) fn key(r: ManufacturerPartRef) -> String {
    format!("{}:{}", r.definition, r.revision)
}
pub(super) fn reference(s: &str) -> Result<ManufacturerPartRef, BridgeError> {
    let (d, r) = s
        .split_once(':')
        .ok_or_else(|| error("Choose an exact bundled part revision"))?;
    Ok(ManufacturerPartRef {
        definition: d.parse().map_err(error)?,
        revision: r.parse().map_err(error)?,
    })
}
fn kind(v: &str) -> Result<PartKind, BridgeError> {
    match v {
        "device" => Ok(PartKind::Device),
        "connector" => Ok(PartKind::Connector),
        _ => Err(error("Unknown part classification")),
    }
}
fn kind_name(k: PartKind) -> String {
    match k {
        PartKind::Device => "device",
        PartKind::Connector => "connector",
    }
    .into()
}
pub(super) fn role(v: &str) -> Result<TerminalRole, BridgeError> {
    match v {
        "passive" => Ok(TerminalRole::Passive),
        "signal" => Ok(TerminalRole::Signal),
        "supply" => Ok(TerminalRole::Supply),
        "return" => Ok(TerminalRole::Return),
        "protective_earth" => Ok(TerminalRole::ProtectiveEarth),
        "shield" => Ok(TerminalRole::Shield),
        _ => Err(error("Unknown terminal role")),
    }
}
pub(super) fn role_name(r: TerminalRole) -> String {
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
pub(super) fn number(v: Option<String>) -> Result<Option<u64>, BridgeError> {
    v.map(|v| v.parse().map_err(error)).transpose()
}
pub(super) fn unique_map<K: Ord, V>(
    rows: impl IntoIterator<Item = Result<(K, V), BridgeError>>,
) -> Result<BTreeMap<K, V>, BridgeError> {
    let mut map = BTreeMap::new();
    for row in rows {
        let (k, v) = row?;
        if map.insert(k, v).is_some() {
            return Err(error("Duplicate mapping or requirement identity"));
        }
    }
    Ok(map)
}
impl InterfaceRow {
    fn parse(self) -> Result<ConnectorInterface, BridgeError> {
        Ok(ConnectorInterface {
            family: self.family,
            keying: self.keying,
            gender: match self.gender.as_str() {
                "pin" => PartContactGender::Pin,
                "socket" => PartContactGender::Socket,
                "genderless" => PartContactGender::Genderless,
                _ => return Err(error("Unknown contact gender")),
            },
        })
    }
}
impl From<&ConnectorInterface> for InterfaceRow {
    fn from(v: &ConnectorInterface) -> Self {
        Self {
            family: v.family.clone(),
            keying: v.keying.clone(),
            gender: match v.gender {
                PartContactGender::Pin => "pin",
                PartContactGender::Socket => "socket",
                PartContactGender::Genderless => "genderless",
            }
            .into(),
        }
    }
}
impl PartRow {
    pub fn parse(self) -> Result<ManufacturerPart, BridgeError> {
        let terminals = self
            .terminals
            .into_iter()
            .map(|t| {
                let mut roles = BTreeSet::new();
                for r in t.roles {
                    if !roles.insert(role(&r)?) {
                        return Err(error("Duplicate supported role"));
                    }
                }
                Ok(PartTerminal {
                    id: t.id.parse().map_err(error)?,
                    designation: t.designation,
                    roles,
                    max_voltage_mv: number(t.max_voltage_mv)?,
                    max_current_ma: number(t.max_current_ma)?,
                })
            })
            .collect::<Result<Vec<_>, BridgeError>>()?;
        ManufacturerPart::new(ManufacturerPartContent {
            reference: reference(&self.key)?,
            manufacturer: self.manufacturer,
            order_code: self.order_code,
            description: self.description,
            source: self.source,
            kind: kind(&self.kind)?,
            interface: self.interface.map(InterfaceRow::parse).transpose()?,
            terminals,
        })
        .map_err(error)
    }
}
impl From<&ManufacturerPart> for PartRow {
    fn from(v: &ManufacturerPart) -> Self {
        let c = v.content();
        Self {
            key: key(c.reference),
            manufacturer: c.manufacturer.clone(),
            order_code: c.order_code.clone(),
            description: c.description.clone(),
            source: c.source.clone(),
            kind: kind_name(c.kind),
            interface: c.interface.as_ref().map(Into::into),
            terminals: c
                .terminals
                .iter()
                .map(|t| ContactRow {
                    id: t.id.to_string(),
                    designation: t.designation.clone(),
                    roles: t.roles.iter().copied().map(role_name).collect(),
                    max_voltage_mv: t.max_voltage_mv.map(|v| v.to_string()),
                    max_current_ma: t.max_current_ma.map(|v| v.to_string()),
                })
                .collect(),
        }
    }
}
impl StateRow {
    pub fn parse(self) -> Result<DevicePartState, BridgeError> {
        let r = self.requirements;
        let terminals = unique_map(r.terminals.into_iter().map(|t| {
            Ok((
                t.terminal.parse().map_err(error)?,
                TerminalRequirement {
                    role: t.role.map(|r| role(&r)).transpose()?,
                    voltage_mv: number(t.voltage_mv)?,
                    current_ma: number(t.current_ma)?,
                },
            ))
        }))?;
        let assignment = self
            .assignment
            .map(|a| {
                Ok::<_, BridgeError>(PartAssignment {
                    selection_only: a.selection_only,
                    part: reference(&a.part)?,
                    terminals: unique_map(a.terminals.into_iter().map(|(p, t)| {
                        Ok((
                            p.parse().map_err(error)?,
                            t.map(|t| t.parse().map_err(error)).transpose()?,
                        ))
                    }))?,
                    allow_unverified: a.allow_unverified,
                })
            })
            .transpose()?;
        Ok(DevicePartState {
            requirements: DevicePartRequirements {
                kind: r.kind.map(|k| kind(&k)).transpose()?,
                interface: r.interface.map(InterfaceRow::parse).transpose()?,
                terminals,
            },
            assignment,
        })
    }
}
impl From<&DevicePartState> for StateRow {
    fn from(s: &DevicePartState) -> Self {
        Self {
            requirements: RequirementsRow {
                kind: s.requirements.kind.map(kind_name),
                interface: s.requirements.interface.as_ref().map(Into::into),
                terminals: s
                    .requirements
                    .terminals
                    .iter()
                    .map(|(t, r)| RequirementRow {
                        terminal: t.to_string(),
                        role: r.role.map(role_name),
                        voltage_mv: r.voltage_mv.map(|n| n.to_string()),
                        current_ma: r.current_ma.map(|n| n.to_string()),
                    })
                    .collect(),
            },
            assignment: s.assignment.as_ref().map(|a| AssignmentRow {
                selection_only: a.selection_only,
                part: key(a.part),
                terminals: a
                    .terminals
                    .iter()
                    .map(|(p, t)| (p.to_string(), t.map(|t| t.to_string())))
                    .collect(),
                allow_unverified: a.allow_unverified,
            }),
        }
    }
}
pub(crate) fn finding(f: PartFinding) -> FindingRow {
    use PartFindingCode::*;
    let message = match f.code {
        MappingUnknown => {
            "Only the MFP is assigned; use a detailed symbol to define contact mappings"
        }
        ContactsUnknown => {
            "Part connection capabilities are unspecified; catalogue references are informational"
        }
        KindUnknown => "Device requirement classification is unspecified",
        KindMismatch => "Part classification differs from the device requirement",
        InterfaceUnknown => "Connector interface is unspecified on the part or device",
        InterfaceMismatch => "Connector family, keying or contact gender differs",
        RoleUnknown => "Terminal role requirement is unspecified",
        RoleMismatch => "Part contact does not support the required terminal role",
        VoltageRequirementUnknown => "Voltage requirement is unspecified",
        VoltageCapacityUnknown => "Part voltage capacity is unspecified",
        VoltageExceeded => "Required voltage exceeds the declared part capacity",
        CurrentRequirementUnknown => "Current requirement is unspecified",
        CurrentCapacityUnknown => "Part current capacity is unspecified",
        CurrentExceeded => "Required current exceeds the declared part capacity",
    };
    FindingRow {
        code: format!("{:?}", f.code),
        message: message.into(),
        terminal: f.terminal.map(|t| t.to_string()),
        part_terminal: f.part_terminal.map(|t| t.to_string()),
        incompatible: f.incompatible,
    }
}
