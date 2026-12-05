//! Strict offline occurrence mapping evidence; separate from reusable library and bridge rows.
use crate::ProjectFileError;
use ecad_domain::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReferenceData {
    device: String,
    symbol_definition: String,
    symbol_revision: String,
    part_definition: String,
    part_revision: String,
    mode: String,
    connections: Vec<ConnectionData>,
    links: Vec<LinkData>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConnectionData {
    kind: String,
    id: String,
    reference: String,
    terminal: Option<String>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LinkData {
    pin: String,
    kind: String,
    id: String,
}
fn key(id: PartConnectionRef) -> (String, String) {
    match id {
        PartConnectionRef::Terminal(id) => ("terminal".into(), id.to_string()),
        PartConnectionRef::Catalogue(id) => ("catalogue".into(), id.to_string()),
    }
}
fn endpoint(kind: &str, id: &str) -> Result<PartConnectionRef, ProjectFileError> {
    match kind {
        "terminal" => Ok(PartConnectionRef::Terminal(id.parse()?)),
        "catalogue" => Ok(PartConnectionRef::Catalogue(id.parse()?)),
        _ => Err(
            ModelError::from(PartError::Invalid("Unknown reference endpoint kind".into())).into(),
        ),
    }
}
pub(crate) fn encode(project: &Project) -> Option<Vec<ReferenceData>> {
    (project.part_reference_mappings().len() > 0).then(|| {
        project
            .part_reference_mappings()
            .map(|(device, value)| ReferenceData {
                device: device.to_string(),
                symbol_definition: value.mapping.symbol.definition.to_string(),
                symbol_revision: value.mapping.symbol.revision.to_string(),
                part_definition: value.mapping.part.definition.to_string(),
                part_revision: value.mapping.part.revision.to_string(),
                mode: value.mapping.mode.key().into(),
                connections: value
                    .connections
                    .iter()
                    .map(|(id, b)| {
                        let (kind, id) = key(*id);
                        ConnectionData {
                            kind,
                            id,
                            reference: b.reference.clone(),
                            terminal: b.terminal.map(|t| t.to_string()),
                        }
                    })
                    .collect(),
                links: value
                    .mapping
                    .links
                    .iter()
                    .map(|(pin, endpoint)| {
                        let (kind, id) = key(*endpoint);
                        LinkData {
                            pin: pin.to_string(),
                            kind,
                            id,
                        }
                    })
                    .collect(),
            })
            .collect()
    })
}
pub(crate) fn install(
    rows: Vec<ReferenceData>,
    project: &mut Project,
) -> Result<(), ProjectFileError> {
    let mut seen = BTreeSet::new();
    for row in rows {
        let device = row.device.parse()?;
        if !seen.insert(device) {
            return Err(ModelError::from(PartError::Invalid(
                "Duplicate occurrence reference mapping".into(),
            ))
            .into());
        }
        let mut connections = BTreeMap::new();
        for c in row.connections {
            if connections
                .insert(
                    endpoint(&c.kind, &c.id)?,
                    PartReferenceBinding {
                        reference: c.reference,
                        terminal: c.terminal.map(|t| t.parse()).transpose()?,
                    },
                )
                .is_some()
            {
                return Err(ModelError::from(PartError::Invalid(
                    "Duplicate reference endpoint".into(),
                ))
                .into());
            }
        }
        let mut links = BTreeMap::new();
        for l in row.links {
            if links
                .insert(l.pin.parse()?, endpoint(&l.kind, &l.id)?)
                .is_some()
            {
                return Err(ModelError::from(PartError::Invalid(
                    "Duplicate symbol pin mapping".into(),
                ))
                .into());
            }
        }
        let mapping = OccurrencePartMapping {
            mapping: SymbolPartMapping {
                symbol: SymbolRef {
                    definition: row.symbol_definition.parse()?,
                    revision: row.symbol_revision.parse()?,
                },
                part: ManufacturerPartRef {
                    definition: row.part_definition.parse()?,
                    revision: row.part_revision.parse()?,
                },
                mode: MappingMode::parse(&row.mode)?,
                links,
            },
            connections,
        };
        let state = project
            .device_part_state(device)
            .cloned()
            .unwrap_or_default();
        project.set_device_part_choice(device, state, Some(mapping))?;
    }
    Ok(())
}

/// Absence is legacy; an explicit null must not masquerade as a saved empty mapping set.
pub(crate) fn deserialize<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<Vec<ReferenceData>>, D::Error> {
    Vec::<ReferenceData>::deserialize(d).map(Some)
}
