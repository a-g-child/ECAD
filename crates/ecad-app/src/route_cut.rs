//! Electrical section cuts: fixed surviving geometry, fresh wire-piece identities and exact history.
use crate::{Command, Revision, RouteCommand, Session};
use ecad_domain::*;
use std::collections::BTreeSet;

/// Immutable whole-project-validated cut, bound to the original route/section and revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteCutPreview {
    revision: Revision,
    route: RouteId,
    index: usize,
    candidate: Project,
    commands: Vec<Command>,
    selected: Vec<ObjectRef>,
    notices: Vec<String>,
}
impl RouteCutPreview {
    /// Original session/revision; undo or reload cannot rebase this proposal.
    pub fn revision(&self) -> Revision {
        self.revision
    }
    /// Original route whose section is removed.
    pub fn route(&self) -> RouteId {
        self.route
    }
    /// Original zero-based section index.
    pub fn index(&self) -> usize {
        self.index
    }
    /// Validated read-only result for the review projection.
    pub fn candidate(&self) -> &Project {
        &self.candidate
    }
    /// Surviving active-view pieces, in A-side then B-side order.
    pub fn selected(&self) -> &[ObjectRef] {
        &self.selected
    }
    /// Cable/numbering/all-view consequences requiring explicit review.
    pub fn notices(&self) -> &[String] {
        &self.notices
    }
    pub(crate) fn commands(&self) -> Vec<Command> {
        self.commands.clone()
    }
}
/// Prepare a real gap. A surviving original piece retains its ID and wire number;
/// an interior cut creates a new, unnumbered standalone B-side wire with no copied core mark.
/// Other views must explicitly approve removal: no geometric correspondence is inferred.
/// A sole standalone section removes its conductor; a sole cable-core section retains an
/// unplaced both-free spare so construction/part mappings are not silently destroyed.
/// # Errors
/// Rejects missing/index-invalid routes, reused IDs, pinned ownership, incomplete other-view
/// approvals and any resulting electrical, cable, hierarchy or drawing inconsistency.
pub fn preview_route_cut(
    session: &Session,
    route: RouteId,
    index: usize,
    new_conductor: ConductorId,
    new_route: RouteId,
    other_routes: BTreeSet<RouteId>,
) -> Result<RouteCutPreview, ModelError> {
    let project = session.project();
    let original = project
        .drawing()
        .route(route)
        .ok_or(RouteError::MissingRoute(route))?;
    if index >= original.points.len().saturating_sub(1) {
        return Err(RouteError::InvalidIndex(route).into());
    }
    project.require_editable_conductor(original.conductor)?;
    let wire = project
        .conductor(original.conductor)
        .expect("route conductor");
    let required: BTreeSet<_> = project
        .drawing()
        .conductor_routes(wire.id())
        .filter(|r| r.id != route)
        .map(|r| r.id)
        .collect();
    if required != other_routes {
        return Err(RouteError::LayoutRouteSetMismatch.into());
    }
    let left = index > 0;
    let right = index + 2 < original.points.len();
    if left && right {
        if project.conductor(new_conductor).is_some() {
            return Err(ModelError::DuplicateConductor(new_conductor));
        }
        if project.drawing().route(new_route).is_some() {
            return Err(RouteError::DuplicateRoute(new_route).into());
        }
    }
    let mut commands: Vec<_> = project
        .drawing()
        .conductor_routes(wire.id())
        .map(|r| Command::Route(RouteCommand::Remove(r.id)))
        .collect();
    let mut notices = Vec::new();
    for id in other_routes {
        let r = project.drawing().route(id).expect("approved route");
        let view = project.drawing().view(r.view).expect("route view");
        notices.push(format!("Remove the obsolete complete wire path from view ‘{}’. Redraw the separated pieces there separately.", view.name));
    }
    let cable = project
        .conductor_cable(wire.id())
        .and_then(|id| project.cable(id));
    let mut selected = Vec::new();
    if !left && !right && cable.is_none() {
        commands.push(Command::RemoveConductor(wire.id()));
    } else {
        if !left || !right {
            commands.push(Command::SetTermination {
                conductor: wire.id(),
                end: if !left { End::A } else { End::B },
                terminal: None,
            });
        } else {
            commands.push(Command::SetTermination {
                conductor: wire.id(),
                end: End::B,
                terminal: None,
            });
        }
        if !left && !right {
            commands.push(Command::SetTermination {
                conductor: wire.id(),
                end: End::B,
                terminal: None,
            });
            notices.push("No drawn piece remains. Retain this cable core as an unplaced spare with both ends free; its cable construction and part mapping remain intact.".into());
        } else {
            let mut retained = original.clone();
            if left {
                retained.points = original.points[..=index].to_vec();
                retained.anchors[1] = None;
            } else {
                retained.points = original.points[index + 1..].to_vec();
                retained.anchors[0] = None;
            }
            commands.push(Command::Route(RouteCommand::Insert(retained)));
            selected.push(ObjectRef::Route(route));
        }
        if left && right {
            let mut physical = wire.physical().clone();
            physical.core_mark = None;
            commands.push(Command::InsertConductor(
                Conductor::new(new_conductor, None, wire.endpoint(End::B)).with_physical(physical),
            ));
            let mut piece = original.clone();
            piece.id = new_route;
            piece.conductor = new_conductor;
            piece.points = original.points[index + 1..].to_vec();
            piece.anchors[0] = None;
            commands.push(Command::Route(RouteCommand::Insert(piece)));
            selected.push(ObjectRef::Route(new_route));
            if wire.physical().core_mark.is_some() {
                notices.push("Keep the original physical core marking on the A-side piece. The new B-side wire has no core marking.".into());
            }
            if project.wire_number(wire.id()).is_some() {
                notices.push("Keep the existing wire number on the A-side piece. The new B-side piece is unnumbered.".into());
            }
        }
        if let Some(cable) = cable {
            notices.push(if left && right {
                format!("The A-side piece keeps its core identity, marking and membership in cable ‘{}’. The new B-side piece is a standalone wire without a cable/core assignment. Review its assignment separately.", cable.designation())
            } else {
                format!("The retained core stays in cable ‘{}’, with the cut endpoint unconnected.", cable.designation())
            });
        }
    }
    let mut candidate = project.clone();
    for command in &commands {
        command.apply(&mut candidate)?;
    }
    candidate.validate()?;
    Ok(RouteCutPreview {
        revision: session.revision(),
        route,
        index,
        candidate,
        commands,
        selected,
        notices,
    })
}

#[cfg(test)]
#[path = "route_cut_tests.rs"]
mod tests;
