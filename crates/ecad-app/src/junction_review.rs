//! Closed junction/splice creation over explicitly chosen real free conductor ends.
use crate::{Command, ConductorEnd, Revision, RouteCommand, Session};
use ecad_domain::*;
use std::{collections::BTreeSet, error::Error, fmt};

/// Bounded free-end count per review; unrelated project objects are never expanded.
pub const MAX_JUNCTION_ENDS: usize = 128;
/// Invalid junction proposal; failures leave document/history state untouched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JunctionError {
    /// Creation requires Junction/Splice classification and exactly one real terminal.
    Device,
    /// An end was selected more than once or the bounded count was exceeded.
    Ends,
    /// A selected end already has a real attachment and cannot be silently reassigned.
    Attached(ConductorId, End),
    /// Every affected route needs explicit removal approval, with no extra routes.
    Routes,
    /// Ordinary ownership, hierarchy, cable, identity or route validation failed.
    Model(ModelError),
}
impl From<ModelError> for JunctionError {
    fn from(e: ModelError) -> Self {
        Self::Model(e)
    }
}
impl fmt::Display for JunctionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Device => {
                f.write_str("Create a junction or splice with exactly one real terminal")
            }
            Self::Ends => write!(f, "Choose at most {MAX_JUNCTION_ENDS} distinct wire ends"),
            Self::Attached(id, end) => write!(
                f,
                "Wire {id} end {end:?} is already attached; review its endpoints separately"
            ),
            Self::Routes => f.write_str(
                "Explicitly approve removal of every affected drawing route, and no others",
            ),
            Self::Model(e) => e.fmt(f),
        }
    }
}
impl Error for JunctionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Model(e) => Some(e),
            _ => None,
        }
    }
}
/// Retained original revision, exact new identities, attachments and route removals.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JunctionPreview {
    revision: Revision,
    device: Device,
    ends: Vec<ConductorEnd>,
    removed_routes: BTreeSet<RouteId>,
    commands: Vec<Command>,
}
impl JunctionPreview {
    /// Original runtime session revision; equal-content undo never rebases it.
    pub fn revision(&self) -> Revision {
        self.revision
    }
    /// New classified electrical object, including its single real terminal.
    pub fn device(&self) -> &Device {
        &self.device
    }
    /// Explicit ends in conductor-ID/A-before-B order; both ends remain distinct.
    pub fn ends(&self) -> &[ConductorEnd] {
        &self.ends
    }
    /// Explicitly approved affected route identities across all views.
    pub fn removed_routes(&self) -> &BTreeSet<RouteId> {
        &self.removed_routes
    }
    pub(crate) fn commands(&self) -> Vec<Command> {
        self.commands.clone()
    }
}
/// Plan one classified device and explicit free-end fan-out as one reversible batch.
///
/// Zero selected ends is a valid draft. No wire is created, split, renumbered or
/// released from a cable. Drawn free ends cannot remain unanchored after attachment,
/// so this first slice requires explicit removal of their complete affected routes.
/// Symbol/anchor placement is a separate operation, never inferred from coordinates.
/// # Errors
/// Rejects occupied/duplicate/missing ends, invalid device kind/count, incomplete or
/// foreign route approvals, pinned ownership and cable/boundary conflicts atomically.
pub fn preview_junction(
    session: &Session,
    device: Device,
    mut ends: Vec<ConductorEnd>,
    removed_routes: BTreeSet<RouteId>,
) -> Result<JunctionPreview, JunctionError> {
    if device.kind() == DeviceKind::Equipment || device.terminals().len() != 1 {
        return Err(JunctionError::Device);
    }
    if ends.len() > MAX_JUNCTION_ENDS {
        return Err(JunctionError::Ends);
    }
    let key = |e: &ConductorEnd| {
        (
            e.conductor,
            match e.end {
                End::A => 0,
                End::B => 1,
            },
        )
    };
    ends.sort_by_key(key);
    if ends.windows(2).any(|w| key(&w[0]) == key(&w[1])) {
        return Err(JunctionError::Ends);
    }
    let project = session.project();
    let mut affected = BTreeSet::new();
    for end in &ends {
        let wire = project
            .conductor(end.conductor)
            .ok_or(ModelError::MissingConductor(end.conductor))?;
        if wire.endpoint(end.end).is_some() {
            return Err(JunctionError::Attached(end.conductor, end.end));
        }
        affected.extend(
            project
                .drawing()
                .conductor_routes(end.conductor)
                .map(|r| r.id),
        );
    }
    if affected != removed_routes {
        return Err(JunctionError::Routes);
    }
    let terminal = device
        .terminals()
        .next()
        .expect("one validated terminal")
        .id();
    let mut commands: Vec<_> = removed_routes
        .iter()
        .map(|id| Command::Route(RouteCommand::Remove(*id)))
        .collect();
    commands.push(Command::InsertDevice(device.clone()));
    commands.extend(ends.iter().map(|end| Command::SetTermination {
        conductor: end.conductor,
        end: end.end,
        terminal: Some(terminal),
    }));
    let mut candidate = project.clone();
    for command in &commands {
        command.apply(&mut candidate)?;
    }
    candidate.validate()?;
    Ok(JunctionPreview {
        revision: session.revision(),
        device,
        ends,
        removed_routes,
        commands,
    })
}
