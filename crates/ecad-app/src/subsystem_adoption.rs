//! Closed, revision-bound adoption of one exact pinned electrical occurrence.
use crate::*;
use ecad_domain::*;

/// Validated adoption retaining its exact target mapping and original session revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubsystemAdoptionPreview {
    revision: Revision,
    candidate: Project,
    command: Command,
    changes: RevisionChanges,
}
impl SubsystemAdoptionPreview {
    /// Original revision, including runtime session identity.
    pub fn revision(&self) -> Revision {
        self.revision
    }
    /// Complete validated candidate for read-only review.
    pub fn candidate(&self) -> &Project {
        &self.candidate
    }
    /// Source changes by stable definition-local identity.
    pub fn changes(&self) -> &RevisionChanges {
        &self.changes
    }
    /// Commit the reviewed mapping without generating new identities or resolving newer sources.
    /// # Errors
    /// Stale revisions, changed pins or invalid resulting references reject atomically.
    pub fn commit<S: VersionedProjectStore>(self, d: &mut Document<S>) -> Result<bool, EditError> {
        d.execute_batch(self.revision, vec![self.command])
    }
}
/// Capture and validate one explicit adoption without changing history or checkpoints.
/// # Errors
/// Local variants, incompatible identities, malformed maps, expansion limits and
/// invalid external/drawing references reject with the underlying typed model error.
pub fn preview_subsystem_adoption(
    s: &Session,
    root: SubsystemId,
    source: DefinitionRef,
    ids: InstanceIds,
    limits: InstanceLimits,
) -> Result<SubsystemAdoptionPreview, ModelError> {
    let plan = adoption_plan(s.project(), root, source, ids, limits)?;
    let mut candidate = s.project().clone();
    plan.command.apply(&mut candidate)?;
    candidate.validate()?;
    Ok(SubsystemAdoptionPreview {
        revision: s.revision(),
        candidate,
        command: plan.command,
        changes: plan.changes,
    })
}
