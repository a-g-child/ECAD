//! Explicit occurrence ownership transitions; drawings and source revisions remain untouched.
use crate::*;
use ecad_domain::{ObjectRef, Project, SubsystemId};
/// One reversible occurrence/provenance transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnershipOperation {
    /// Unlock one exact pinned occurrence while retaining historical ancestry.
    MakeLocal,
    /// Remove historical ancestry from one already-local occurrence.
    ForgetAncestry,
}
/// Resolve only an explicitly selected occurrence root, never infer a containing parent.
pub fn ownership_root(
    project: &Project,
    selection: &std::collections::BTreeSet<ObjectRef>,
    operation: OwnershipOperation,
) -> Option<SubsystemId> {
    if selection.len() != 1 {
        return None;
    }
    let ObjectRef::Subsystem(root) = *selection.first()? else {
        return None;
    };
    match operation {
        OwnershipOperation::MakeLocal => project.instance(root).map(|_| root),
        OwnershipOperation::ForgetAncestry => project.local_origin(root).map(|_| root),
    }
}
pub(crate) fn commit<S: VersionedProjectStore>(
    document: &mut Document<S>,
    context: &ActionContext,
    operation: OwnershipOperation,
) -> Result<ActionOutcome, ActionDispatchError<S::Error>> {
    let root = ownership_root(document.session().project(), &context.selection, operation)
        .ok_or(ActionDispatchError::WrongParameters)?;
    let command = match operation {
        OwnershipOperation::MakeLocal => Command::DetachInstance(root),
        OwnershipOperation::ForgetAncestry => Command::ForgetLocalOrigin(root),
    };
    Ok(ActionOutcome::Edited(
        document
            .execute(context.revision.expect("validated revision"), command)
            .map_err(ActionDispatchError::Edit)?,
    ))
}
