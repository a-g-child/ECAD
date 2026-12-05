//! Explicit cable grouping edits preserve physical conductor identity, A/B wiring and all drawing views.
use crate::{Command, Revision, Session};
use ecad_domain::*;
use std::collections::{BTreeMap, BTreeSet};
use std::{error::Error, fmt};
/// Maximum new unterminated conductors accepted by one cable proposal; larger requests reject.
pub const MAX_NEW_CABLE_SPARES: usize = 128;
/// A rejected grouping proposal leaves project, checkpoint and history untouched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CableReviewError {
    /// Existing model ownership, overview endpoint or core wiring restriction.
    Model(ModelError),
    /// Transfers must explicitly name exactly the selected cores owned by other cables.
    Transfers,
    /// New spare IDs must be fresh, bounded and present in the target membership.
    Spares,
}
impl From<ModelError> for CableReviewError {
    fn from(e: ModelError) -> Self {
        Self::Model(e)
    }
}
impl fmt::Display for CableReviewError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Model(e) => e.fmt(f),
            Self::Spares => f.write_str(
                "New spares must be fresh target members; at most 128 may be created per Apply",
            ),
            Self::Transfers => {
                f.write_str("Approve exactly the selected core transfers from other cables")
            }
        }
    }
}
impl Error for CableReviewError {}
/// Closed grouping proposal at its originating project session revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CablePreview {
    revision: Revision,
    target: CableId,
    candidate: Project,
    changed: BTreeSet<CableId>,
    commands: Vec<Command>,
    spares: BTreeSet<ConductorId>,
}
impl CablePreview {
    /// Captured session/revision; stale or foreign proposals cannot commit.
    pub fn revision(&self) -> Revision {
        self.revision
    }
    /// Existing or newly accepted cable identity; removal retains this identity in undo.
    pub fn target(&self) -> CableId {
        self.target
    }
    /// Validated read-only candidate for before/after and report projections.
    pub fn candidate(&self) -> &Project {
        &self.candidate
    }
    /// Exact cable identities created, changed or removed, including transfer sources.
    pub fn changed(&self) -> &BTreeSet<CableId> {
        &self.changed
    }
    /// Exact newly created, both-ends-free conductor identities retained by this proposal.
    pub fn spares(&self) -> &BTreeSet<ConductorId> {
        &self.spares
    }
    /// Include physical edits to target members in the same undoable cable operation.
    /// # Errors
    /// Rejects unrelated conductors, invalid references and source-owned edits.
    pub fn with_core_properties(
        mut self,
        values: BTreeMap<ConductorId, ConductorPhysical>,
    ) -> Result<Self, CableReviewError> {
        let mut updates = Vec::new();
        for (id, value) in values {
            if self.candidate.conductor_cable(id) != Some(self.target) {
                return Err(CableReviewError::Transfers);
            }
            let old = self
                .candidate
                .conductor(id)
                .expect("target member")
                .physical();
            if old == &value {
                continue;
            }
            if old.core_mark.is_some() && old.core_mark != value.core_mark {
                let mut cleared = old.clone();
                cleared.core_mark = None;
                let command = Command::SetCorePhysical(id, cleared);
                command.apply(&mut self.candidate)?;
                self.commands.push(command);
            }
            updates.push(Command::SetCorePhysical(id, value));
        }
        for command in updates {
            command.apply(&mut self.candidate)?;
            self.commands.push(command);
            self.changed.insert(self.target);
        }
        Ok(self)
    }
    pub(crate) fn commands(&self) -> Vec<Command> {
        self.commands.clone()
    }
}
/// Preview a new or replacement cable with a complete desired membership list.
/// Every selected core already owned by another cable requires an explicit transfer approval.
/// Source cables retain their identity, designation and endpoints, including when they become empty.
/// # Errors
/// Rejects incomplete/extra approvals, missing references, incompatible A/B wiring, hidden/pinned
/// ownership or invalid hierarchy without changing conductor attachments or route geometry.
pub fn preview_cable_assignment(
    session: &Session,
    target: Cable,
    transfers: BTreeSet<ConductorId>,
) -> Result<CablePreview, CableReviewError> {
    preview_cable_assignment_with_spares(session, target, transfers, BTreeSet::new())
}
/// Preview cable membership plus explicitly identified new spare conductors with both ends free.
/// New IDs must occur in the target membership and must not already identify real conductors.
/// Existing conductors, their terminations and every drawing representation remain unchanged.
/// # Errors
/// Rejects reused/omitted IDs, more than 128 spares, and all ordinary cable assignment restrictions.
pub fn preview_cable_assignment_with_spares(
    session: &Session,
    target: Cable,
    transfers: BTreeSet<ConductorId>,
    spares: BTreeSet<ConductorId>,
) -> Result<CablePreview, CableReviewError> {
    preview_cable_assignment_with_area(session, target, transfers, spares, None)
}
/// Create spare conductors with the exact nominal area captured from a library type.
/// Existing members keep their original physical specifications.
/// # Errors
/// Returns the same ownership, compatibility and identity errors as ordinary assignment.
pub fn preview_cable_assignment_with_area(
    session: &Session,
    mut target: Cable,
    transfers: BTreeSet<ConductorId>,
    spares: BTreeSet<ConductorId>,
    area: Option<NominalArea>,
) -> Result<CablePreview, CableReviewError> {
    let project = session.project();
    let retained = project
        .cable(target.id())
        .map(|c| c.structure().clone())
        .unwrap_or_default();
    if !target.structure().is_empty() && target.structure() != &retained {
        return Err(ModelError::from(CableStructureError::ReviewRequired).into());
    }
    if let Some(existing) = project.cable(target.id()) {
        target = target.with_class(existing.class().to_owned())?;
    }
    target = target.with_structure(retained)?;
    let members: BTreeSet<_> = target.conductors().collect();
    if spares.len() > MAX_NEW_CABLE_SPARES || !spares.is_subset(&members) {
        return Err(CableReviewError::Spares);
    }
    for id in &spares {
        if project.conductor(*id).is_some() {
            return Err(ModelError::DuplicateConductor(*id).into());
        }
    }
    let mut sources: BTreeMap<CableId, BTreeSet<ConductorId>> = BTreeMap::new();
    let mut required = BTreeSet::new();
    for id in target.conductors() {
        if let Some(owner) = project
            .conductor_cable(id)
            .filter(|owner| *owner != target.id())
        {
            sources.entry(owner).or_default().insert(id);
            required.insert(id);
        }
    }
    if required != transfers {
        return Err(CableReviewError::Transfers);
    }
    let mut edits = BTreeMap::new();
    for (id, moved) in sources {
        let source = project.cable(id).expect("indexed cable");
        let revised = Cable::new(
            id,
            source.designation(),
            source.endpoint(End::A),
            source.endpoint(End::B),
            source.conductors().filter(|core| !moved.contains(core)),
        )?
        .with_class(source.class().to_owned())?
        .with_connectors([End::A, End::B].map(|e| source.connector(e)))
        .with_structure(source.structure().clone())?;
        edits.insert(id, Some(revised));
    }
    let id = target.id();
    edits.insert(id, Some(target));
    prepare(session, id, edits, spares, area)
}
/// Explicitly remove a cable grouping; conductors, terminations and all routes remain present.
/// # Errors
/// Rejects a missing or pinned cable without changing session/history.
pub fn preview_cable_removal(
    session: &Session,
    id: CableId,
) -> Result<CablePreview, CableReviewError> {
    if session.project().cable(id).is_none() {
        return Err(ModelError::MissingCable(id).into());
    }
    if !session
        .project()
        .cable(id)
        .expect("checked cable")
        .structure()
        .is_empty()
    {
        return Err(ModelError::from(CableStructureError::ReviewRequired).into());
    }
    prepare(session, id, [(id, None)].into(), BTreeSet::new(), None)
}
fn prepare(
    session: &Session,
    target: CableId,
    mut edits: BTreeMap<CableId, Option<Cable>>,
    spares: BTreeSet<ConductorId>,
    area: Option<NominalArea>,
) -> Result<CablePreview, CableReviewError> {
    let project = session.project();
    edits.retain(|id, body| project.cable(*id) != body.as_ref());
    let changed = edits.keys().copied().collect();
    let mut commands: Vec<_> = spares
        .iter()
        .map(|id| {
            Command::InsertConductor(Conductor::new(*id, None, None).with_physical(
                ConductorPhysical {
                    nominal_area: area,
                    ..Default::default()
                },
            ))
        })
        .collect();
    if !edits.is_empty() {
        commands.push(Command::ReplaceCables(edits));
    }
    let mut candidate = project.clone();
    for command in &commands {
        command.apply(&mut candidate)?;
    }
    candidate.validate()?;
    Ok(CablePreview {
        revision: session.revision(),
        target,
        candidate,
        changed,
        commands,
        spares,
    })
}

/// Preview a complete source-owned construction replacement without changing wires or drawings.
/// # Errors
/// Missing/pinned cable, invalid groups or bond ownership reject with no history changes.
pub fn preview_cable_structure(
    session: &Session,
    id: CableId,
    structure: CableStructure,
) -> Result<CablePreview, CableReviewError> {
    let command = Command::SetCableStructure {
        cable: id,
        structure,
    };
    let mut candidate = session.project().clone();
    let changed = command.apply(&mut candidate)?.is_some();
    candidate.validate()?;
    Ok(CablePreview {
        revision: session.revision(),
        target: id,
        candidate,
        changed: if changed {
            [id].into()
        } else {
            BTreeSet::new()
        },
        commands: if changed { vec![command] } else { vec![] },
        spares: BTreeSet::new(),
    })
}
