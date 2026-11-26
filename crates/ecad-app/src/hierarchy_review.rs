//! Closed hierarchy authoring proposals; drawings and electrical containment remain separate.
use crate::*;
use ecad_domain::*;
use std::collections::BTreeMap;
/// One explicit hierarchy operation, without inferred terminal or conductor creation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HierarchyEdit {
    /// Replace addressed drawing layouts together, including explicit removals.
    Drawings(BTreeMap<SheetId, Option<HierarchyDrawing>>),
    /// Create a functional occurrence; no drawing or reusable source is inferred.
    CreateSubsystem(Subsystem),
    /// Expose one existing terminal at an existing functional boundary.
    ExposePort(InterfacePort),
    /// Remove an unreferenced boundary interface.
    RemovePort(InterfacePortId),
    /// Move a local device to an explicit functional scope without moving its drawings.
    MoveDevice(DeviceId, Option<SubsystemId>),
}
/// Validated, immutable proposal at its originating session revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HierarchyPreview {
    revision: Revision,
    commands: Vec<Command>,
    candidate: Project,
}
impl HierarchyPreview {
    /// Original session revision; equal-content undo does not rebase it.
    pub fn revision(&self) -> Revision {
        self.revision
    }
    /// Complete validated read-only candidate for projection/review.
    pub fn candidate(&self) -> &Project {
        &self.candidate
    }
    pub(crate) fn commands(&self) -> Vec<Command> {
        self.commands.clone()
    }
}
/// Prepare one explicit operation without changing document/history/checkpoint.
/// # Errors
/// Invalid scope/exposure, pinned ownership, dangling layouts/links and overflow reject.
pub fn preview_hierarchy(
    session: &Session,
    edit: HierarchyEdit,
) -> Result<HierarchyPreview, ModelError> {
    let command = match edit {
        HierarchyEdit::Drawings(d) => Command::HierarchyDrawings(d),
        HierarchyEdit::CreateSubsystem(s) => Command::InsertSubsystem(s),
        HierarchyEdit::ExposePort(p) => Command::InsertPort(p),
        HierarchyEdit::RemovePort(p) => Command::RemovePort(p),
        HierarchyEdit::MoveDevice(d, s) => Command::SetDeviceSubsystem {
            device: d,
            subsystem: s,
        },
    };
    let mut candidate = session.project().clone();
    let changed = command.apply(&mut candidate)?.is_some();
    candidate.validate()?;
    Ok(HierarchyPreview {
        revision: session.revision(),
        candidate,
        commands: if changed { vec![command] } else { vec![] },
    })
}
