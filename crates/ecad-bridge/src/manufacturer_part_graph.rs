//! Read-only occurrence symbol evidence; preview pin keys resolve through actual terminal identities.
use crate::manufacturer_part_rows::DeviceSymbolRow;
use ecad_app::ActionContext;
use ecad_domain::*;
pub(crate) fn device_symbol(
    project: &Project,
    context: &ActionContext,
    device: DeviceId,
) -> Option<DeviceSymbolRow> {
    let selected = context.selection.iter().find_map(|target| match target {
        ObjectRef::Symbol(id) => project
            .symbol_representation(*id)
            .filter(|s| s.device == device),
        _ => None,
    });
    let representation = selected
        .or_else(|| {
            project
                .symbol_representations()
                .find(|s| s.device == device && Some(s.view) == context.view)
        })
        .or_else(|| {
            project
                .symbol_representations()
                .find(|s| s.device == device)
        })?;
    let body = project.symbol_revision(representation.symbol)?;
    // Only an explicitly selected symbol targets its port. Selecting equipment itself
    // must retain the equipment's own procurement assignment.
    let group = selected.and_then(|s| {
        let owner = project.device(device)?;
        s.connector.and_then(|id| owner.connector(id)).or_else(|| {
            (!s.pins.is_empty())
                .then(|| {
                    owner.connectors().find(|g| {
                        s.pins
                            .values()
                            .all(|pin| g.contacts.contains_key(&pin.terminal))
                    })
                })
                .flatten()
        })
    });
    Some(DeviceSymbolRow {
        selection_only: body.connector_contacts().is_some() || group.is_some_and(|g| !g.standalone),
        connector: group.map(|g| g.id.to_string()),
        body: crate::symbol_library::body_row(body),
        terminals: representation
            .pins
            .iter()
            .map(|(pin, target)| (pin.to_string(), target.terminal.to_string()))
            .collect(),
    })
}

/// Preserve a saved physical correspondence when a different symbol revision represents it.
pub(crate) fn reference_mapping(
    project: &Project,
    context: &ActionContext,
    device: DeviceId,
) -> Option<crate::symbol_part_mapping::MappingRow> {
    let saved = project.part_reference_mapping(device)?;
    let mut row = crate::symbol_part_mapping::mapping_row(&saved.mapping);
    let Some(symbol) = device_symbol(project, context, device) else {
        return Some(row);
    };
    if row.symbol != symbol.body.key {
        row.symbol = symbol.body.key;
        row.mode = MappingMode::Custom.key().into();
        row.links = symbol
            .terminals
            .iter()
            .filter_map(|(pin, terminal)| {
                let terminal: TerminalId = terminal.parse().ok()?;
                saved
                    .connections
                    .iter()
                    .find(|(_, b)| b.terminal == Some(terminal))
                    .map(|(endpoint, _)| crate::symbol_part_mapping::LinkRow {
                        pin: pin.clone(),
                        connection: crate::symbol_part_mapping::endpoint_key(*endpoint),
                    })
            })
            .collect();
    }
    Some(row)
}
