//! Drawing-only deletion, including attached view-local routes, with no electrical removal.
use crate::{Command, DrawingCommand, RouteCommand, SymbolCommand};
use ecad_domain::*;
use std::{collections::BTreeSet, error::Error, fmt};

/// Selection cannot be removed as a coherent drawing or electrical transaction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DrawingDeleteError {
    /// Select at least one drawing item.
    Empty,
    /// A subsystem still owns children, equipment, interfaces or connections.
    SubsystemInUse,
    /// A target is unsupported by this operation, or is a partial symbol-owned pin.
    Unsupported(ObjectRef),
    /// Every selected drawing item must belong to the captured view.
    WrongView(ObjectRef),
    /// Existing domain validation rejected the proposed removal.
    Model(ModelError),
}
impl fmt::Display for DrawingDeleteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SubsystemInUse => f.write_str("Delete the subsystem’s equipment, child subsystems and connections first"),
            Self::Empty => f.write_str("Select objects to delete"),
            Self::Unsupported(_) => f.write_str("Select supported whole objects; symbol-owned pins require the complete symbol body"),
            Self::WrongView(_) => f.write_str("Delete only items in the active drawing view"),
            Self::Model(e) => e.fmt(f),
        }
    }
}
impl Error for DrawingDeleteError {}
/// Plan one exact drawing transaction, preserving equipment, conductors and immutable bodies.
/// Attached routes are explicitly included before removing selected symbols/standalone anchors.
/// # Errors
/// Rejects unsupported, missing or cross-view selections and all domain validation failures.
pub fn drawing_delete_plan(
    project: &Project,
    view: ViewId,
    selection: &BTreeSet<ObjectRef>,
) -> Result<Vec<Command>, DrawingDeleteError> {
    if selection.is_empty() {
        return Err(DrawingDeleteError::Empty);
    }
    let mut routes = BTreeSet::new();
    let mut anchors = BTreeSet::new();
    let mut commands = vec![];
    let model = DrawingDeleteError::Model;
    for target in selection {
        project.require_object(*target).map_err(model)?;
        let actual = match *target {
            ObjectRef::Symbol(id) => {
                let symbol = project.symbol_representation(id).expect("existing");
                anchors.extend(symbol.pins.values().map(|p| p.anchor));
                commands.push(SymbolCommand::RemoveRepresentation(id).into());
                symbol.view
            }
            ObjectRef::Cable(id) => {
                if project.symbol_cable_link(view, id).is_none() {
                    return Err(DrawingDeleteError::Unsupported(*target));
                }
                view
            }
            ObjectRef::Label(id) => {
                commands.push(Command::Drawing(DrawingCommand::RemoveLabel(id)));
                project.drawing().label(id).expect("existing").view
            }
            ObjectRef::Polyline(id) => {
                commands.push(Command::Drawing(DrawingCommand::RemovePolyline(id)));
                project.drawing().polyline(id).expect("existing").view
            }
            ObjectRef::Picture(id) => {
                commands.push(Command::Drawing(DrawingCommand::RemovePicture(id)));
                project.drawing().picture(id).expect("existing").view
            }
            ObjectRef::Route(id) => {
                routes.insert(id);
                project.drawing().route(id).expect("existing").view
            }
            ObjectRef::Anchor(id) => {
                if let Some(owner) = project.symbol_anchor_owner(id) {
                    if !selection.contains(&ObjectRef::Symbol(owner)) {
                        return Err(DrawingDeleteError::Unsupported(*target));
                    }
                } else {
                    commands.push(Command::Route(RouteCommand::RemoveAnchor(id)));
                    anchors.insert(id);
                }
                project
                    .drawing()
                    .terminal_anchor(id)
                    .expect("existing")
                    .view
            }
            _ => return Err(DrawingDeleteError::Unsupported(*target)),
        };
        if actual != view {
            return Err(DrawingDeleteError::WrongView(*target));
        }
    }
    routes.extend(
        project
            .drawing()
            .routes()
            .filter(|r| r.anchors.iter().flatten().any(|a| anchors.contains(a)))
            .map(|r| r.id),
    );
    let mut links = project
        .symbol_cable_links()
        .filter(|l| {
            l.view == view
                && (selection.contains(&ObjectRef::Cable(l.cable))
                    || selection.contains(&ObjectRef::Symbol(l.a))
                    || selection.contains(&ObjectRef::Symbol(l.b)))
        })
        .map(|l| Command::SymbolCableLink {
            view: l.view,
            cable: l.cable,
            link: None,
        })
        .collect::<Vec<_>>();
    let mut ordered = routes
        .into_iter()
        .map(|id| Command::Route(RouteCommand::Remove(id)))
        .collect::<Vec<_>>();
    links.append(&mut ordered);
    let mut ordered = links;
    ordered.extend(commands);
    let mut candidate = project.clone();
    for command in &ordered {
        command.apply(&mut candidate).map_err(model)?;
    }
    candidate.validate().map_err(model)?;
    Ok(ordered)
}
