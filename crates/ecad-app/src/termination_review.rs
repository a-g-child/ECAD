//! Explicit electrical endpoint changes with complete per-view drawing resolution and exact history.
use crate::{Command, Revision, RouteCommand, Session};
use ecad_domain::*;
use std::collections::{BTreeMap, BTreeSet};
/// Deliberate resolution for one existing route of the edited conductor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TerminationRouteChoice {
    /// Retain exact geometry, releasing the edited endpoint. Valid only when disconnecting.
    Free,
    /// Bind to an existing anchor in this route's view, adjusting only its local endpoint leg.
    Anchor(AnchorId),
    /// Remove this drawing representation without removing the conductor or anchors.
    Remove,
}
/// Immutable whole-project-validated topology proposal at the originating revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminationPreview {
    revision: Revision,
    conductor: ConductorId,
    candidate: Project,
    commands: Vec<Command>,
}
impl TerminationPreview {
    /// Original revision, including runtime session identity.
    pub fn revision(&self) -> Revision {
        self.revision
    }
    /// Actual conductor whose A/B electrical attachment is edited.
    pub fn conductor(&self) -> ConductorId {
        self.conductor
    }
    /// Read-only candidate for review; commit uses the retained commands without re-planning.
    pub fn candidate(&self) -> &Project {
        &self.candidate
    }
    pub(crate) fn commands(&self) -> Vec<Command> {
        self.commands.clone()
    }
}
/// Resolve exactly one selected conductor or its drawing route to the physical conductor.
/// # Errors
/// Rejects empty/mixed selections and missing identities.
pub fn termination_selection(
    project: &Project,
    selection: &BTreeSet<ObjectRef>,
) -> Result<ConductorId, ModelError> {
    let id = match selection.iter().next().filter(|_| selection.len() == 1) {
        Some(ObjectRef::Conductor(id)) => *id,
        Some(ObjectRef::Route(id)) => {
            project
                .drawing()
                .route(*id)
                .ok_or(RouteError::MissingRoute(*id))?
                .conductor
        }
        _ => return Err(RouteError::LayoutRouteSetMismatch.into()),
    };
    project
        .conductor(id)
        .ok_or(ModelError::MissingConductor(id))?;
    Ok(id)
}
/// Prepare one electrical end change and an explicit disposition for every route, including hidden views.
/// No anchors, conductors, cables or terminals are inferred, created or deleted.
/// # Errors
/// Rejects incomplete/foreign route maps, wrong-view/wrong-terminal anchors, invalid geometry,
/// pinned ownership, cable/core restrictions and hierarchy/interface violations without mutation.
pub fn preview_termination(
    session: &Session,
    conductor: ConductorId,
    end: End,
    terminal: Option<TerminalId>,
    choices: BTreeMap<RouteId, TerminationRouteChoice>,
) -> Result<TerminationPreview, ModelError> {
    let project = session.project();
    project
        .conductor(conductor)
        .ok_or(ModelError::MissingConductor(conductor))?;
    let routes: Vec<_> = project
        .drawing()
        .conductor_routes(conductor)
        .cloned()
        .collect();
    if choices.keys().copied().collect::<BTreeSet<_>>() != routes.iter().map(|r| r.id).collect() {
        return Err(RouteError::LayoutRouteSetMismatch.into());
    }
    let mut commands: Vec<_> = routes
        .iter()
        .map(|r| Command::Route(RouteCommand::Remove(r.id)))
        .collect();
    commands.push(Command::SetTermination {
        conductor,
        end,
        terminal,
    });
    for route in routes {
        let changed = match choices[&route.id] {
            TerminationRouteChoice::Remove => continue,
            TerminationRouteChoice::Free if terminal.is_none() => {
                route.rebound_endpoint(end, None)?
            }
            TerminationRouteChoice::Anchor(id) => {
                let anchor = project
                    .drawing()
                    .terminal_anchor(id)
                    .ok_or(RouteError::MissingAnchor(id))?;
                if Some(anchor.terminal) != terminal {
                    return Err(RouteError::AttachmentConflict(route.id).into());
                }
                route.rebound_endpoint(end, Some(anchor))?
            }
            _ => return Err(RouteError::AttachmentConflict(route.id).into()),
        };
        commands.push(Command::Route(RouteCommand::Insert(changed)));
    }
    let mut candidate = project.clone();
    for command in &commands {
        command.apply(&mut candidate)?;
    }
    candidate.validate()?;
    if &candidate == project {
        commands.clear();
    }
    Ok(TerminationPreview {
        revision: session.revision(),
        conductor,
        candidate,
        commands,
    })
}
