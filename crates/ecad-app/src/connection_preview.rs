//! Captured conductor-plus-route proposals; coincidence never supplies an electrical endpoint.
use crate::{Command, Revision, RouteCommand, Session};
use ecad_domain::*;
use std::{error::Error, fmt};
/// Explicit choice after discovering existing connections between two real terminals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionChoice {
    /// A new conductor; parallel creation must be explicitly confirmed when matches exist.
    New {
        /// The user explicitly chose another conductor.
        parallel: bool,
    },
    /// Route one explicitly selected existing conductor, retaining its A/B identity.
    Existing(ConductorId),
}
/// A connection proposal was rejected without changing the project or history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConnectionError {
    /// Choose two different actual terminals in the captured view.
    Endpoints,
    /// A match requires a deliberate existing/new choice.
    ExistingConnections,
    /// Preserve the underlying validation failure.
    Model(ModelError),
}
impl fmt::Display for ConnectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Endpoints => f.write_str("Choose two different real terminal pins in the active view"),
            Self::ExistingConnections => f.write_str("These terminals are already connected; choose an existing conductor or explicitly create another"),
            Self::Model(e) => e.fmt(f),
        }
    }
}
impl Error for ConnectionError {}
/// Exact closed proposal at its original project revision, independent of host/transports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionPreview {
    revision: Revision,
    view: ViewId,
    route: RouteId,
    commands: Vec<Command>,
    existing: Option<ConductorId>,
}
impl ConnectionPreview {
    /// Original runtime revision, never refreshed implicitly on commit.
    pub fn revision(&self) -> Revision {
        self.revision
    }
    /// Captured drawing view.
    pub fn view(&self) -> ViewId {
        self.view
    }
    /// Route to select after commit; existing routes are selected without duplicate creation.
    pub fn route(&self) -> RouteId {
        self.route
    }
    /// Existing conductor for geometry-only routing; None requires the electrical connection action.
    pub fn existing_conductor(&self) -> Option<ConductorId> {
        self.existing
    }
    pub(crate) fn commands(self) -> Vec<Command> {
        self.commands
    }
    /// Bind explicitly picked free tags to matching ends of the proposed wire in the same transaction.
    pub fn with_net_endpoints(
        mut self,
        session: &Session,
        labels: &[LabelId],
    ) -> Result<Self, ConnectionError> {
        let mut candidate = self.candidate(session)?;
        for id in labels {
            let mut label = *candidate
                .global_labels()
                .get(id)
                .ok_or(ConnectionError::Endpoints)?;
            let route = candidate
                .drawing()
                .route(self.route)
                .ok_or(ConnectionError::Endpoints)?;
            let NetAttachment::Free(position) = label.attachment else {
                return Err(ConnectionError::Endpoints);
            };
            if label.view != route.view {
                return Err(ConnectionError::Endpoints);
            }
            let along = if route.points.first() == Some(&position) {
                0
            } else if route.points.last() == Some(&position) {
                10000
            } else {
                return Err(ConnectionError::Model(ModelError::NetAttachment(
                    "The label must be at the wire endpoint",
                )));
            };
            label.attachment = NetAttachment::Wire(route.id, along);
            let command = Command::GlobalLabel(*id, Some(label));
            command
                .apply(&mut candidate)
                .map_err(ConnectionError::Model)?;
            self.commands.push(command);
        }
        Ok(self)
    }
    /// Capture selection of an already-routed conductor without a history operation.
    /// # Errors
    /// Rejects a missing conductor or a conductor without a route in the requested view.
    /// Existing free-end and self-loop routes can be selected without reauthoring them.
    pub fn existing_route(
        session: &Session,
        view: ViewId,
        conductor: ConductorId,
    ) -> Result<Self, ConnectionError> {
        let route = session
            .project()
            .drawing()
            .conductor_routes(conductor)
            .find(|r| r.view == view)
            .ok_or(ConnectionError::Endpoints)?;
        Ok(Self {
            revision: session.revision(),
            view,
            route: route.id,
            existing: Some(conductor),
            commands: vec![],
        })
    }
    /// Materialize only the captured proposal for display; authoritative state remains untouched.
    /// # Errors
    /// Rejects a changed session and propagates candidate validation errors.
    pub fn candidate(&self, session: &Session) -> Result<Project, ConnectionError> {
        if session.revision() != self.revision {
            return Err(ConnectionError::Endpoints);
        }
        let mut project = session.project().clone();
        for command in &self.commands {
            command
                .apply(&mut project)
                .map_err(ConnectionError::Model)?;
        }
        project.validate().map_err(ConnectionError::Model)?;
        Ok(project)
    }
}
/// Find complete real-terminal matches without interpreting drawn crossings as connections.
pub fn matching_conductors(project: &Project, terminals: [TerminalId; 2]) -> Vec<ConductorId> {
    project
        .conductors()
        .filter(|c| {
            let ends = [c.endpoint(End::A), c.endpoint(End::B)];
            ends == terminals.map(Some) || ends == [Some(terminals[1]), Some(terminals[0])]
        })
        .map(|c| c.id())
        .collect()
}
/// Validate a complete connection/route candidate without modifying the source session.
/// # Errors
/// Rejects invalid ownership, same-terminal/cross-view endpoints, ambiguous existing connections
/// and all checked route geometry/topology failures. An already-routed match selects its route.
pub fn preview_connection(
    session: &Session,
    view: ViewId,
    anchors: [AnchorId; 2],
    mut points: Vec<DrawingPoint>,
    route_id: RouteId,
    conductor_id: ConductorId,
    choice: ConnectionChoice,
) -> Result<ConnectionPreview, ConnectionError> {
    let project = session.project();
    let a = project
        .drawing()
        .terminal_anchor(anchors[0])
        .ok_or(ConnectionError::Endpoints)?;
    let b = project
        .drawing()
        .terminal_anchor(anchors[1])
        .ok_or(ConnectionError::Endpoints)?;
    if a.view != view || b.view != view || a.terminal == b.terminal {
        return Err(ConnectionError::Endpoints);
    }
    let matches = matching_conductors(project, [a.terminal, b.terminal]);
    let mut commands = vec![];
    let mut ends = anchors.map(Some);
    let conductor = match choice {
        ConnectionChoice::New { parallel } => {
            if !matches.is_empty() && !parallel {
                return Err(ConnectionError::ExistingConnections);
            }
            commands.push(Command::InsertConductor(Conductor::new(
                conductor_id,
                Some(a.terminal),
                Some(b.terminal),
            )));
            conductor_id
        }
        ConnectionChoice::Existing(id) => {
            if !matches.contains(&id) {
                return Err(ConnectionError::Endpoints);
            }
            if let Some(route) = project
                .drawing()
                .conductor_routes(id)
                .find(|r| r.view == view)
            {
                return Ok(ConnectionPreview {
                    revision: session.revision(),
                    view,
                    route: route.id,
                    commands: vec![],
                    existing: Some(id),
                });
            }
            if project.conductor(id).expect("matched").endpoint(End::A) != Some(a.terminal) {
                ends.reverse();
                points.reverse();
            }
            id
        }
    };
    commands.push(Command::Route(RouteCommand::Create {
        id: route_id,
        view,
        conductor,
        anchors: ends,
        points,
        mode: RouteMode::Orthogonal,
    }));
    let mut candidate = project.clone();
    for command in &commands {
        command
            .apply(&mut candidate)
            .map_err(ConnectionError::Model)?;
    }
    candidate.validate().map_err(ConnectionError::Model)?;
    Ok(ConnectionPreview {
        revision: session.revision(),
        view,
        route: route_id,
        commands,
        existing: match choice {
            ConnectionChoice::Existing(id) => Some(id),
            _ => None,
        },
    })
}

#[path = "open_wire.rs"]
mod open_wire;
pub use open_wire::{preview_extend_wire, preview_open_wire};

#[cfg(test)]
#[path = "open_wire_tests.rs"]
mod open_wire_tests;

#[path = "wire_join.rs"]
mod wire_join;
pub use wire_join::{
    WireJoinError, WireJoinIds, WireJoinPreview, WireJoinTarget, preview_wire_join,
    wire_join_point_on_segment,
};
