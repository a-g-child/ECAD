//! Exact cable editor conversion and read-only real-core/construction projections.
use crate::{
    BridgeError,
    cable_part_rows::*,
    manufacturer_part_values::{error, key, number, reference, role, role_name, unique_map},
};
use ecad_app::*;
use ecad_domain::*;
use std::collections::{BTreeMap, BTreeSet};
impl PartRow {
    pub fn parse(self) -> Result<CablePart, BridgeError> {
        let cores = self
            .cores
            .into_iter()
            .map(|c| {
                let mut roles = BTreeSet::new();
                for r in c.roles {
                    if !roles.insert(role(&r)?) {
                        return Err(error("Duplicate supported core role"));
                    }
                }
                Ok(CablePartCore {
                    id: c.id.parse().map_err(error)?,
                    designation: c.designation,
                    roles,
                    max_voltage_mv: number(c.max_voltage_mv)?,
                    max_current_ma: number(c.max_current_ma)?,
                    nominal_area: c
                        .nominal_area_mm2
                        .map(|v| NominalArea::parse_mm2(&v).map_err(error))
                        .transpose()?,
                })
            })
            .collect::<Result<Vec<_>, BridgeError>>()?;
        let construction = self
            .construction
            .map(|c| {
                let pairs = c
                    .pairs
                    .into_iter()
                    .map(|[a, b]| Ok([a.parse().map_err(error)?, b.parse().map_err(error)?]))
                    .collect::<Result<Vec<_>, BridgeError>>()?;
                let screens = c
                    .screens
                    .into_iter()
                    .map(|s| {
                        let mut set = BTreeSet::new();
                        for id in s {
                            if !set.insert(id.parse().map_err(error)?) {
                                return Err(error("Duplicate screen coverage core"));
                            }
                        }
                        Ok(set)
                    })
                    .collect::<Result<Vec<_>, BridgeError>>()?;
                Ok::<_, BridgeError>(CablePartConstruction { pairs, screens })
            })
            .transpose()?;
        CablePart::new(CablePartContent {
            reference: reference(&self.key)?,
            manufacturer: self.manufacturer,
            order_code: self.order_code,
            description: self.description,
            source: self.source,
            cores,
            construction,
        })
        .map_err(error)
    }
}
impl From<&CablePart> for PartRow {
    fn from(p: &CablePart) -> Self {
        let c = p.content();
        Self {
            key: key(c.reference),
            manufacturer: c.manufacturer.clone(),
            order_code: c.order_code.clone(),
            description: c.description.clone(),
            source: c.source.clone(),
            cores: c
                .cores
                .iter()
                .map(|c| CoreRow {
                    id: c.id.to_string(),
                    designation: c.designation.clone(),
                    roles: c.roles.iter().copied().map(role_name).collect(),
                    max_voltage_mv: c.max_voltage_mv.map(|v| v.to_string()),
                    max_current_ma: c.max_current_ma.map(|v| v.to_string()),
                    nominal_area_mm2: c.nominal_area.map(|a| a.format_mm2()),
                })
                .collect(),
            construction: c.construction.as_ref().map(|c| ConstructionRow {
                pairs: c.pairs.iter().map(|p| p.map(|id| id.to_string())).collect(),
                screens: c
                    .screens
                    .iter()
                    .map(|s| s.iter().map(|id| id.to_string()).collect())
                    .collect(),
            }),
        }
    }
}
impl StateRow {
    pub fn parse(self) -> Result<CablePartState, BridgeError> {
        let requirements = unique_map(self.requirements.into_iter().map(|r| {
            Ok((
                r.conductor.parse().map_err(error)?,
                CoreRequirement {
                    role: r.role.map(|r| role(&r)).transpose()?,
                    voltage_mv: number(r.voltage_mv)?,
                    current_ma: number(r.current_ma)?,
                },
            ))
        }))?;
        let assignment =
            self.assignment
                .map(|a| {
                    Ok::<_, BridgeError>(CablePartAssignment {
                        part: reference(&a.part)?,
                        cores: unique_map(a.cores.into_iter().map(|(p, c)| {
                            Ok((p.parse().map_err(error)?, c.parse().map_err(error)?))
                        }))?,
                        allow_unverified: a.allow_unverified,
                    })
                })
                .transpose()?;
        Ok(CablePartState {
            requirements,
            assignment,
        })
    }
}
impl From<&CablePartState> for StateRow {
    fn from(s: &CablePartState) -> Self {
        Self {
            requirements: s
                .requirements
                .iter()
                .map(|(id, r)| RequirementRow {
                    conductor: id.to_string(),
                    role: r.role.map(role_name),
                    voltage_mv: r.voltage_mv.map(|v| v.to_string()),
                    current_ma: r.current_ma.map(|v| v.to_string()),
                })
                .collect(),
            assignment: s.assignment.as_ref().map(|a| AssignmentRow {
                part: key(a.part),
                cores: a
                    .cores
                    .iter()
                    .map(|(p, c)| (p.to_string(), c.to_string()))
                    .collect(),
                allow_unverified: a.allow_unverified,
            }),
        }
    }
}
pub(crate) fn finding(f: CablePartFinding) -> FindingRow {
    use CablePartFindingCode::*;
    FindingRow {
        code: format!("{:?}", f.code),
        conductor: f.conductor.map(|id| id.to_string()),
        part_core: f.part_core.map(|id| id.to_string()),
        incompatible: f.incompatible,
        message: match f.code {
            RoleUnknown => "Real-core role requirement is unspecified",
            RoleMismatch => "Part core does not support the required role",
            VoltageRequirementUnknown => "Voltage requirement is unspecified",
            VoltageCapacityUnknown => "Part voltage capacity is unspecified",
            VoltageExceeded => "Required voltage exceeds the part capacity",
            CurrentRequirementUnknown => "Current requirement is unspecified",
            CurrentCapacityUnknown => "Part current capacity is unspecified",
            CurrentExceeded => "Required current exceeds the part capacity",
            AreaRequirementUnknown => "Real conductor nominal area is unspecified",
            AreaDeclarationUnknown => "Part nominal area is unspecified",
            AreaMismatch => "Part nominal area differs from the real physical conductor area",
            ConstructionUnknown => "Part pair/screen construction is unspecified",
            PairMismatch => "Mapped part pairs differ from the actual cable pairs",
            ScreenMismatch => "Mapped screen coverage or layer count differs from the actual cable",
        }
        .into(),
    }
}
pub(crate) fn capture_cables(s: &Session) -> Result<Vec<CableRow>, BridgeError> {
    let p = s.project();
    let names = crate::connection_label_scene::device_references(p);
    let terminal = |id: Option<TerminalId>| -> String {
        match id {
            None => "Free".into(),
            Some(id) => {
                let owner = p.terminal_owner(id).expect("validated terminal");
                let t = p
                    .device(owner)
                    .expect("owner")
                    .terminals()
                    .find(|t| t.id() == id)
                    .expect("owned terminal");
                format!("{} : {}", names[&owner], t.number())
            }
        }
    };
    let endpoint = |e: CableEndpoint| -> String {
        match e {
            CableEndpoint::Device(id) => names[&id].clone(),
            CableEndpoint::Subsystem(id) => p.subsystem(id).expect("validated scope").name().into(),
        }
    };
    let mut rows = vec![];
    for r in CableBomReport::from_session(s).map_err(error)?.rows() {
        let mut cores = r
            .cores
            .iter()
            .enumerate()
            .map(|(i, c)| RealCoreRow {
                id: c.id.to_string(),
                label: match (&c.wire_number, &c.physical.core_mark) {
                    (Some(wire), Some(mark)) if wire != mark.as_str() => {
                        format!("{wire} · mark {}", mark.as_str())
                    }
                    (Some(wire), _) => wire.clone(),
                    (_, Some(mark)) => mark.as_str().into(),
                    _ => format!("Core {}", i + 1),
                },
                wire_number: c.wire_number.clone(),
                core_mark: c.physical.core_mark.as_ref().map(|m| m.as_str().to_owned()),
                colours: c
                    .physical
                    .colours
                    .as_ref()
                    .map(|c| c.descriptions().to_vec()),
                nominal_area_mm2: c.physical.nominal_area.map(|a| a.format_mm2()),
                end_a: terminal(c.endpoints[0]),
                end_b: terminal(c.endpoints[1]),
                spare: c.endpoints == [None, None],
            })
            .collect::<Vec<_>>();
        qualify_core_labels(&mut cores);
        let construction = actual_construction(&r.structure, &cores, terminal);
        rows.push(CableRow {
            id: r.cable.to_string(),
            label: format!(
                "{} · {} → {}",
                r.designation,
                endpoint(r.endpoints[0]),
                endpoint(r.endpoints[1])
            ),
            cores,
            construction,
            editable: p
                .property(ObjectRef::Cable(r.cable), PropertyId::Designation)
                .is_ok_and(|o| o.access == PropertyAccess::Editable),
            state: (&r.state).into(),
            status: match r.status {
                CablePartStatus::Unassigned => "Unassigned",
                CablePartStatus::CheckedDeclarations => "Checked declarations",
                CablePartStatus::Unverified => "Unverified",
            }
            .into(),
        });
    }
    let labels = rows.iter().map(|r| r.label.clone()).fold(
        BTreeMap::<String, usize>::new(),
        |mut counts, label| {
            *counts.entry(label).or_default() += 1;
            counts
        },
    );
    for (i, r) in rows.iter_mut().enumerate() {
        if labels[&r.label] > 1 {
            r.label = format!("{} · cable {}", r.label, i + 1);
        }
    }
    Ok(rows)
}

// Format actual group and bond observations; source groups remain independently authored.
fn actual_construction(
    structure: &CableStructure,
    cores: &[RealCoreRow],
    terminal: impl Fn(Option<TerminalId>) -> String,
) -> Vec<String> {
    let core_names = cores
        .iter()
        .map(|c| (c.id.clone(), c.label.clone()))
        .collect::<BTreeMap<_, _>>();
    let group = |members: Vec<ConductorId>| {
        members
            .into_iter()
            .map(|id| core_names[&id.to_string()].clone())
            .collect::<Vec<_>>()
            .join(" + ")
    };
    let mut construction = structure
        .pairs()
        .enumerate()
        .map(|(i, g)| format!("Pair {}: {}", i + 1, group(g.cores().into())))
        .collect::<Vec<_>>();
    let screens = structure
        .shields()
        .enumerate()
        .map(|(i, g)| (g.id(), i + 1))
        .collect::<BTreeMap<_, _>>();
    construction.extend(structure.shields().map(|g| {
        format!(
            "Screen {}: {}",
            screens[&g.id()],
            group(g.cores().collect())
        )
    }));
    construction.extend(structure.bonds().map(|b| {
        format!(
            "Screen {} end {:?} → {}",
            screens[&b.shield()],
            b.end(),
            terminal(Some(b.terminal()))
        )
    }));
    construction
}

// A printed mark can itself contain a qualifier. Qualify newly colliding labels
// until unique; each iteration marks another core, and fully qualified suffixes are unique.
fn qualify_core_labels(cores: &mut [RealCoreRow]) {
    let base = cores.iter().map(|c| c.label.clone()).collect::<Vec<_>>();
    let mut qualified = vec![false; cores.len()];
    loop {
        let counts = cores.iter().map(|c| c.label.as_str()).fold(
            BTreeMap::<&str, usize>::new(),
            |mut counts, label| {
                *counts.entry(label).or_default() += 1;
                counts
            },
        );
        let next = cores
            .iter()
            .enumerate()
            .filter_map(|(i, c)| (counts[c.label.as_str()] > 1 && !qualified[i]).then_some(i))
            .collect::<Vec<_>>();
        if next.is_empty() {
            break;
        }
        for i in next {
            qualified[i] = true;
            cores[i].label = format!("{} · core {}", base[i], i + 1);
        }
    }
}
