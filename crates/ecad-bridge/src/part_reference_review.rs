//! Structural occurrence assignments compose through captured symbol-to-terminal IDs.
use crate::{
    BridgeError,
    manufacturer_part_rows::*,
    manufacturer_part_values,
    symbol_part_mapping::{LinkRow, endpoint_key},
};
use ecad_app::*;
use ecad_domain::*;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
fn error(value: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("part_assignment", value)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Edit {
    kind: String,
    device: String,
    symbol: String,
    part: String,
    mode: String,
    links: Vec<LinkRow>,
}
#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct EndpointRow {
    pub id: String,
    pub reference: String,
}
pub(crate) fn endpoints(
    part: &ManufacturerPart,
    record: &ManufacturerCatalogueRecord,
) -> Vec<EndpointRow> {
    part_mapping_connections(part, record)
        .into_iter()
        .map(|(id, reference)| EndpointRow {
            id: endpoint_key(id),
            reference,
        })
        .collect()
}
pub(crate) fn prepare(
    session: &Session,
    review: &mut Review,
    raw: serde_json::Value,
) -> Result<DevicePartPreview, BridgeError> {
    let edit: Edit = serde_json::from_value(raw).map_err(error)?;
    if edit.kind != "reference_mapping" || review.context.revision != Some(session.revision()) {
        return Err(error(
            "The assignment target changed. Cancel and reopen the mapper.",
        ));
    }
    if review
        .row
        .selected_device
        .as_ref()
        .is_some_and(|id| id != &edit.device)
    {
        return Err(error("The target symbol is fixed for this assignment"));
    }
    let device = review
        .row
        .devices
        .iter()
        .find(|d| d.id == edit.device)
        .ok_or_else(|| error("Choose a captured symbol"))?;
    if !device.editable {
        return Err(error("Make this occurrence local before assigning an MFP"));
    }
    let symbol = device
        .symbol
        .as_ref()
        .ok_or_else(|| error("Select a placed symbol to assign an MFP"))?;
    if symbol.body.key != edit.symbol {
        return Err(error("The target symbol is fixed for this assignment"));
    }
    let device_id: DeviceId = device.id.parse().map_err(error)?;
    let mut state = session
        .project()
        .device_part_state(device_id)
        .cloned()
        .unwrap_or_default();
    let equipment_port = symbol
        .connector
        .as_deref()
        .map(str::parse::<ConnectorId>)
        .transpose()
        .map_err(error)?
        .and_then(|connector| {
            let r = ConnectorRef {
                device: device_id,
                connector,
            };
            session
                .project()
                .connector(r)
                .filter(|g| !g.standalone)
                .map(|_| r)
        });
    if edit.part.is_empty() {
        if let Some(port) = equipment_port {
            return preview_connector_part(session, port, None).map_err(error);
        }
        state.assignment = None;
        return preview_device_part_choice(session, None, device_id, state, None).map_err(error);
    }
    let part_ref = manufacturer_part_values::reference(&edit.part)?;
    let source = session
        .project()
        .manufacturer_part(part_ref)
        .cloned()
        .or_else(|| {
            review
                .catalogue_sources
                .iter()
                .find(|p| p.reference() == part_ref)
                .cloned()
        })
        .ok_or_else(|| error("Choose an available captured MFP revision"))?;
    if let Some(port) = equipment_port {
        if edit.mode != "selection" || !edit.links.is_empty() {
            return Err(error(
                "Assign the port MFP here; change wiring using a detailed symbol",
            ));
        }
        return preview_connector_part(session, port, Some(source)).map_err(error);
    }
    let record: ManufacturerCatalogueRecord = review
        .row
        .catalogue_records
        .get(&edit.part)
        .cloned()
        .map(|r| r.parse())
        .transpose()?
        .unwrap_or_default();
    let symbol_ref = crate::symbol_library::reference(&edit.symbol)?;
    let body = session
        .project()
        .symbol_revision(symbol_ref)
        .ok_or_else(|| error("The exact symbol revision is unavailable"))?;
    if body.connector_contacts().is_some() {
        if edit.mode != "selection" || !edit.links.is_empty() {
            return Err(error(
                "Assign an MFP here; use a detailed symbol to change contact mappings",
            ));
        }
        state.assignment = Some(PartAssignment {
            selection_only: true,
            part: part_ref,
            terminals: BTreeMap::new(),
            allow_unverified: true,
        });
        review.row.summary = Some(
            "Manufacturer part assigned; contact wiring belongs to the detailed symbol".into(),
        );
        return preview_device_part_choice(session, Some(source), device_id, state, None)
            .map_err(error);
    }
    let mut map = SymbolPartMapping {
        mode: MappingMode::parse(&edit.mode).map_err(error)?,
        symbol: symbol_ref,
        part: part_ref,
        links: BTreeMap::new(),
    };
    for row in edit.links {
        let pin = row.pin.parse().map_err(error)?;
        let endpoint = crate::symbol_part_mapping::parse_endpoint(&row.connection)?;
        if map.links.insert(pin, endpoint).is_some() {
            return Err(error("Map each symbol pin once"));
        }
    }
    map.validate(body, &source, &record).map_err(error)?;
    let connections = compose_connections(
        session.project(),
        device_id,
        symbol,
        &map,
        &source,
        &record,
        &state,
    )?;
    let physical = source
        .content()
        .terminals
        .iter()
        .map(|t| {
            (
                t.id,
                connections[&PartConnectionRef::Terminal(t.id)].terminal,
            )
        })
        .collect();
    state.assignment = Some(PartAssignment {
        selection_only: false,
        part: part_ref,
        terminals: physical,
        allow_unverified: true,
    });
    let mapping = OccurrencePartMapping {
        mapping: map,
        connections,
    };
    let proposal =
        preview_device_part_choice(session, Some(source), device_id, state, Some(mapping))
            .map_err(|e| match e {
                ModelError::Part(PartError::Incompatible(_)) => error("This MFP conflicts with the device requirements. Choose another MFP; review requirements in Reports → Device bill of materials."),
                other => error(other),
            })?;
    review.row.summary = Some(format!("{} reference pins mapped", body.pins().len()));
    Ok(proposal)
}

/// Compose captured symbol endpoints with actual terminals, retaining undrawn bindings.
fn compose_connections(
    project: &Project,
    device_id: DeviceId,
    symbol: &DeviceSymbolRow,
    map: &SymbolPartMapping,
    source: &ManufacturerPart,
    record: &ManufacturerCatalogueRecord,
    state: &DevicePartState,
) -> Result<BTreeMap<PartConnectionRef, PartReferenceBinding>, BridgeError> {
    let part_ref = source.reference();
    let known_pins: BTreeMap<_, _> = symbol
        .terminals
        .iter()
        .map(|(p, t)| {
            Ok((
                p.parse::<SymbolPinId>().map_err(error)?,
                t.parse::<TerminalId>().map_err(error)?,
            ))
        })
        .collect::<Result<_, BridgeError>>()?;
    let mut targets: BTreeMap<_, _> = map
        .links
        .iter()
        .map(|(pin, endpoint)| {
            known_pins
                .get(pin)
                .copied()
                .map(|t| (*endpoint, t))
                .ok_or_else(|| error("The symbol terminal binding changed"))
        })
        .collect::<Result<_, _>>()?;
    let mut used: BTreeSet<_> = targets.values().copied().collect();
    let old = project.part_reference_mapping(device_id);
    let owner = project.device(device_id).expect("captured device");
    let mut connections = BTreeMap::new();
    for (endpoint, reference) in part_mapping_connections(source, record) {
        if let std::collections::btree_map::Entry::Vacant(entry) = targets.entry(endpoint) {
            let retained = old
                .filter(|b| b.mapping.part == part_ref)
                .and_then(|b| b.connections.get(&endpoint))
                .and_then(|b| b.terminal)
                .or_else(|| {
                    if let PartConnectionRef::Terminal(id) = endpoint {
                        state
                            .assignment
                            .as_ref()
                            .filter(|a| a.part == part_ref)
                            .and_then(|a| a.terminals.get(&id))
                            .copied()
                            .flatten()
                    } else {
                        None
                    }
                });
            let matches: Vec<_> = owner
                .terminals()
                .filter(|t| t.number() == reference && !used.contains(&t.id()))
                .map(Terminal::id)
                .collect();
            if let Some(terminal) = retained
                .filter(|t| !used.contains(t))
                .or_else(|| (matches.len() == 1).then(|| matches[0]))
            {
                entry.insert(terminal);
                used.insert(terminal);
            }
        }
        connections.insert(
            endpoint,
            PartReferenceBinding {
                reference,
                terminal: targets.get(&endpoint).copied(),
            },
        );
    }
    if used != owner.terminals().map(Terminal::id).collect() {
        return Err(error(
            "This MFP cannot account for the existing terminals. Choose another MFP or edit the device terminals separately.",
        ));
    }
    Ok(connections)
}
