//! Whole-object deletion across the electrical model and every drawing, with localized inverses.
use crate::{Command, DrawingCommand, DrawingDeleteError, RouteCommand, SymbolCommand};
use ecad_domain::*;
use std::collections::{BTreeMap, BTreeSet};
#[path = "electrical_delete_cables.rs"]
mod cables;
#[path = "electrical_delete_targets.rs"]
mod targets;

/// Plan deletion of selected equipment/wires and their dependent representations.
/// Explicitly selected empty subsystem containers are removed after their selected children;
/// retained equipment, interfaces, cable references and protected ancestry reject removal.
/// Symbols and standalone terminal placements address their actual device; owned pins
/// require their complete symbol. A whole wire addresses its conductor in every view.
/// Cables ending at removed devices are removed with their cores. Other cable bodies
/// retain surviving cores, requirements and construction, with invalidated part selections cleared.
/// Shared definitions and unrelated equipment are retained. Commands restore exact state on undo.
/// # Errors
/// Missing/cross-view targets, partial owned-pin selections, pinned-instance ownership
/// and any invalid resulting references reject the complete operation before mutation.
pub fn electrical_delete_plan(
    project: &Project,
    view: ViewId,
    selection: &BTreeSet<ObjectRef>,
) -> Result<Vec<Command>, DrawingDeleteError> {
    let targets::Targets {
        devices,
        subsystems,
        mut wires,
        mut cable_ids,
        graphics,
    } = targets::resolve(project, view, selection)?;
    let terminals: BTreeSet<_> = devices
        .iter()
        .flat_map(|id| {
            project
                .device(*id)
                .expect("existing")
                .terminals()
                .map(|t| t.id())
        })
        .collect();
    for cable in project.cables() {
        if [End::A, End::B].into_iter().any(
            |end| matches!(cable.endpoint(end), CableEndpoint::Device(id) if devices.contains(&id)),
        ) {
            cable_ids.insert(cable.id());
        }
    }
    for id in &cable_ids {
        wires.extend(project.cable(*id).expect("existing").conductors());
    }
    wires.extend(
        project
            .conductors()
            .filter(|wire| {
                [End::A, End::B]
                    .into_iter()
                    .any(|end| wire.endpoint(end).is_some_and(|t| terminals.contains(&t)))
            })
            .map(|w| w.id()),
    );
    let (mut commands, ports) =
        hierarchy_cleanup(project, &devices, &cable_ids, &terminals, &subsystems);
    for link in project.symbol_cable_links().filter(|l| {
        cable_ids.contains(&l.cable)
            || [l.a, l.b].iter().any(|id| {
                project
                    .symbol_representation(*id)
                    .is_some_and(|s| devices.contains(&s.device))
            })
    }) {
        commands.push(Command::SymbolCableLink {
            view: link.view,
            cable: link.cable,
            link: None,
        });
    }
    for s in project.symbol_representations().filter(|s| {
        !devices.contains(&s.device) && s.overview_device.is_some_and(|id| devices.contains(&id))
    }) {
        commands.push(
            SymbolCommand::AssignOverview {
                symbol: s.id,
                device: None,
            }
            .into(),
        );
    }
    for label in project
        .connection_labels()
        .filter(|l| devices.contains(&l.device))
    {
        commands.push(Command::ConnectionLabel {
            id: label.id,
            label: None,
        });
    }
    for route in project
        .drawing()
        .routes()
        .filter(|r| wires.contains(&r.conductor))
    {
        commands.push(Command::Route(RouteCommand::Remove(route.id)));
    }
    for symbol in project
        .symbol_representations()
        .filter(|s| devices.contains(&s.device))
    {
        commands.push(SymbolCommand::RemoveRepresentation(symbol.id).into());
    }
    for anchor in project
        .drawing()
        .terminal_anchors()
        .filter(|a| terminals.contains(&a.terminal) && project.symbol_anchor_owner(a.id).is_none())
    {
        commands.push(Command::Route(RouteCommand::RemoveAnchor(anchor.id)));
    }
    for target in graphics {
        commands.push(Command::Drawing(match target {
            ObjectRef::Label(id) => DrawingCommand::RemoveLabel(id),
            ObjectRef::Polyline(id) => DrawingCommand::RemovePolyline(id),
            ObjectRef::Picture(id) => DrawingCommand::RemovePicture(id),
            _ => unreachable!("graphical selection"),
        }));
    }
    for bridge in project
        .terminal_bridges()
        .filter(|b| b.terminals().any(|t| terminals.contains(&t)))
    {
        commands.push(Command::RemoveTerminalBridge(bridge.id()));
    }
    commands.extend(
        cables::commands(project, &cable_ids, &wires, &terminals)
            .map_err(DrawingDeleteError::Model)?,
    );
    commands.extend(wires.into_iter().map(Command::RemoveConductor));
    commands.extend(ports.into_iter().map(Command::RemovePort));
    for device in devices {
        if project.device_part_state(device).is_some() {
            commands.push(Command::DevicePartState {
                device,
                state: Default::default(),
            });
        }
        commands.push(Command::RemoveDevice(device));
    }
    // Children must be removed before parents; domain removal guards reject retained contents,
    // cable references, pinned instances and historical ancestry without changing the live project.
    let mut ordered = subsystems
        .into_iter()
        .map(|id| {
            project
                .subsystem_path(id)
                .map(|path| (std::cmp::Reverse(path.len()), id))
        })
        .collect::<Result<Vec<_>, _>>()
        .map_err(DrawingDeleteError::Model)?;
    ordered.sort();
    commands.extend(
        ordered
            .into_iter()
            .map(|(_, id)| Command::RemoveSubsystem(id)),
    );
    let mut candidate = project.clone();
    for command in &commands {
        command.apply(&mut candidate).map_err(|error| match error {
            ModelError::SubsystemInUse(_) => DrawingDeleteError::SubsystemInUse,
            other => DrawingDeleteError::Model(other),
        })?;
    }
    candidate.validate().map_err(DrawingDeleteError::Model)?;
    Ok(commands)
}

fn hierarchy_cleanup(
    project: &Project,
    devices: &BTreeSet<DeviceId>,
    cable_ids: &BTreeSet<CableId>,
    terminals: &BTreeSet<TerminalId>,
    subsystems: &BTreeSet<SubsystemId>,
) -> (Vec<Command>, Vec<InterfacePortId>) {
    let mut ports: Vec<_> = project
        .ports()
        .filter(|p| terminals.contains(&p.terminal()))
        .collect();
    // Remove outer exposures first; inner exposures are still required by outer ones.
    ports.sort_by_key(|p| {
        let mut depth = 0;
        let mut scope = Some(p.subsystem());
        while let Some(id) = scope {
            depth += 1;
            scope = project.subsystem(id).expect("valid hierarchy").parent();
        }
        (depth, p.id())
    });
    let port_ids: BTreeSet<_> = ports.iter().map(|p| p.id()).collect();
    let mut commands = Vec::new();
    let mut layouts = BTreeMap::new();
    for (sheet, layout) in project.hierarchy_drawings() {
        if layout.scope.is_some_and(|id| subsystems.contains(&id)) {
            layouts.insert(*sheet, None);
            continue;
        }
        let mut next = layout.clone();
        next.nodes
            .retain(|node, _| !matches!(node, HierarchyNode::Device(id) if devices.contains(id)));
        next.nodes.retain(
            |node, _| !matches!(node, HierarchyNode::Subsystem(id) if subsystems.contains(id)),
        );
        next.details.retain(|id, _| !subsystems.contains(id));
        next.cables.retain(|id, _| !cable_ids.contains(id));
        next.continuations
            .retain(|id, link| !port_ids.contains(id) && !port_ids.contains(&link.port));
        if &next != layout {
            layouts.insert(*sheet, Some(next));
        }
    }
    if !layouts.is_empty() {
        commands.push(Command::HierarchyDrawings(layouts));
    }
    (commands, ports.into_iter().map(|p| p.id()).collect())
}
