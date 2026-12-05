//! Resolve captured selections to real electrical identities without changing the project.
use crate::DrawingDeleteError;
use ecad_domain::*;
use std::collections::BTreeSet;
pub(super) struct Targets {
    pub devices: BTreeSet<DeviceId>,
    pub subsystems: BTreeSet<SubsystemId>,
    pub wires: BTreeSet<ConductorId>,
    pub cable_ids: BTreeSet<CableId>,
    pub graphics: BTreeSet<ObjectRef>,
}
pub(super) fn resolve(
    project: &Project,
    view: ViewId,
    selection: &BTreeSet<ObjectRef>,
) -> Result<Targets, DrawingDeleteError> {
    if selection.is_empty() {
        return Err(DrawingDeleteError::Empty);
    }
    let mut devices = BTreeSet::new();
    let mut subsystems = BTreeSet::new();
    let mut wires = BTreeSet::new();
    let mut cable_ids = BTreeSet::new();
    let mut graphics = BTreeSet::new();
    for target in selection {
        project
            .require_object(*target)
            .map_err(DrawingDeleteError::Model)?;
        let actual = match *target {
            ObjectRef::Symbol(id) => {
                let symbol = project.symbol_representation(id).expect("existing");
                devices.insert(symbol.device);
                Some(symbol.view)
            }
            ObjectRef::Anchor(id) => {
                let anchor = project.drawing().terminal_anchor(id).expect("existing");
                if let Some(owner) = project.symbol_anchor_owner(id)
                    && !selection.contains(&ObjectRef::Symbol(owner))
                    && !selection.contains(&ObjectRef::Device(
                        project
                            .terminal_owner(anchor.terminal)
                            .expect("valid terminal"),
                    ))
                {
                    return Err(DrawingDeleteError::Unsupported(*target));
                }
                devices.insert(
                    project
                        .terminal_owner(anchor.terminal)
                        .expect("valid terminal"),
                );
                Some(anchor.view)
            }
            ObjectRef::Route(id) => {
                let route = project.drawing().route(id).expect("existing");
                wires.insert(route.conductor);
                Some(route.view)
            }
            ObjectRef::Subsystem(id) => {
                subsystems.insert(id);
                None
            }
            ObjectRef::Device(id) => {
                devices.insert(id);
                None
            }
            ObjectRef::Conductor(id) => {
                wires.insert(id);
                None
            }
            ObjectRef::Cable(id) => {
                cable_ids.insert(id);
                None
            }
            ObjectRef::Label(id) => {
                graphics.insert(*target);
                Some(project.drawing().label(id).expect("existing").view)
            }
            ObjectRef::Polyline(id) => {
                graphics.insert(*target);
                Some(project.drawing().polyline(id).expect("existing").view)
            }
            ObjectRef::Picture(id) => {
                graphics.insert(*target);
                Some(project.drawing().picture(id).expect("existing").view)
            }
            _ => return Err(DrawingDeleteError::Unsupported(*target)),
        };
        if actual.is_some_and(|actual| actual != view) {
            return Err(DrawingDeleteError::WrongView(*target));
        }
    }
    Ok(Targets {
        devices,
        subsystems,
        wires,
        cable_ids,
        graphics,
    })
}
