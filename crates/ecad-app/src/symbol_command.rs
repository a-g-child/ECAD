//! Localized symbol revision/placement/group-layout edits with exact undo and no electrical copies.
use crate::Command;
use ecad_domain::*;
use std::{collections::BTreeMap, sync::Arc};
/// Complete operations for immutable symbols and their view-local device representations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SymbolCommand {
    /// Bundle an immutable body; identical existing content is a no-op.
    InsertRevision(Arc<SymbolRevision>),
    /// Remove an unreferenced body, retaining its exact contents for undo.
    RemoveRevision(SymbolRef),
    /// Insert a representation and all owned pin anchors together.
    InsertRepresentation(Box<SymbolRepresentation>),
    /// Remove an unused representation and owned anchors, preserving the device.
    RemoveRepresentation(SymbolRepresentationId),
    /// Move complete representations and deduplicated connected routes simultaneously.
    Move(BTreeMap<SymbolRepresentationId, DrawingPoint>),
    /// Translate a mixed selection in a single routing pass.
    MoveGroup {
        /// Complete representation origins.
        symbols: BTreeMap<SymbolRepresentationId, DrawingPoint>,
        /// Standalone anchors only.
        anchors: BTreeMap<AnchorId, DrawingPoint>,
    },
    /// Restore exact local symbol/anchor/route state rather than reversing a movement.
    Restore(Box<SymbolLayout>),
    /// Adopt a bundled same-definition body with complete pin-to-real-terminal mappings.
    Adopt {
        /// Exact already bundled target revision.
        target: SymbolRef,
        /// Complete explicit target-pin mappings for each occurrence.
        mappings: BTreeMap<SymbolRepresentationId, BTreeMap<SymbolPinId, TerminalId>>,
    },
    /// Restore an adoption's exact body references, pin maps and affected route geometry.
    RestoreRevision(Box<SymbolLayout>),
}
impl SymbolCommand {
    pub(crate) fn apply(&self, project: &mut Project) -> Result<Option<Self>, ModelError> {
        let inverse = match self {
            Self::InsertRevision(body) => {
                if !project.insert_symbol_revision(body.clone())? {
                    return Ok(None);
                }
                Self::RemoveRevision(body.reference())
            }
            Self::RemoveRevision(pin) => {
                Self::InsertRevision(project.remove_symbol_revision(*pin)?)
            }
            Self::InsertRepresentation(value) => {
                project.insert_symbol_representation((**value).clone())?;
                Self::RemoveRepresentation(value.id)
            }
            Self::RemoveRepresentation(id) => {
                Self::InsertRepresentation(Box::new(project.remove_symbol_representation(*id)?))
            }
            Self::Move(origins) => {
                let old = project.move_symbol_representations(origins.clone())?;
                if old == project.symbol_layout(origins.keys().copied())? {
                    return Ok(None);
                }
                Self::Restore(Box::new(old))
            }
            Self::MoveGroup { symbols, anchors } => {
                let old = project.move_symbols_and_anchors(symbols.clone(), anchors.clone())?;
                let current = SymbolLayout {
                    representations: project
                        .symbol_layout(symbols.keys().copied())?
                        .representations,
                    routes: project
                        .drawing()
                        .route_layout(old.routes.anchors.iter().map(|a| a.id))?,
                };
                if old == current {
                    return Ok(None);
                }
                Self::Restore(Box::new(old))
            }
            Self::Adopt { target, mappings } => {
                let old = project.adopt_symbol_revisions(*target, mappings.clone())?;
                if old == project.symbol_layout(mappings.keys().copied())? {
                    return Ok(None);
                }
                Self::RestoreRevision(Box::new(old))
            }
            Self::RestoreRevision(layout) => {
                let old = project.restore_symbol_revision_layout((**layout).clone())?;
                if old == **layout {
                    return Ok(None);
                }
                Self::RestoreRevision(Box::new(old))
            }
            Self::Restore(layout) => {
                let old = project.restore_symbol_layout((**layout).clone())?;
                if old == **layout {
                    return Ok(None);
                }
                Self::Restore(Box::new(old))
            }
        };
        Ok(Some(inverse))
    }
}
impl From<SymbolCommand> for Command {
    fn from(value: SymbolCommand) -> Self {
        Self::Symbol(Box::new(value))
    }
}
