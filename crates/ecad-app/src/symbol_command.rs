//! Localized symbol revision/placement/group-layout edits with exact undo and no electrical copies.
use crate::Command;
use ecad_domain::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
/// Complete operations for immutable symbols and their view-local device representations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SymbolCommand {
    /// Assign an overview symbol to the detailed connector occurrence.
    AssignOverview {
        /// Drawing representation.
        symbol: SymbolRepresentationId,
        /// Detailed device or None to clear.
        device: Option<DeviceId>,
    },
    /// Bundle an immutable body; identical existing content is a no-op.
    InsertRevision(Arc<SymbolRevision>),
    /// Remove an unreferenced body, retaining its exact contents for undo.
    RemoveRevision(SymbolRef),
    /// Insert a representation and all owned pin anchors together.
    InsertRepresentation(Box<SymbolRepresentation>),
    /// Remove an unused representation and owned anchors, preserving the device.
    RemoveRepresentation(SymbolRepresentationId),
    /// Restore a removed representation and its exact per-pin caption offsets.
    RestoreRepresentation {
        /// Complete original representation.
        value: Box<SymbolRepresentation>,
        /// Non-default offsets belonging only to its original owned pin anchors.
        captions: BTreeMap<AnchorId, DrawingPoint>,
    },
    /// Move complete representations and deduplicated connected routes simultaneously.
    Move(BTreeMap<SymbolRepresentationId, DrawingPoint>),
    /// Translate a mixed selection in a single routing pass.
    MoveGroup {
        /// Complete representation origins.
        symbols: BTreeMap<SymbolRepresentationId, DrawingPoint>,
        /// Standalone anchors only.
        anchors: BTreeMap<AnchorId, DrawingPoint>,
    },
    /// Mirror complete representations and standalone anchors around one explicit axis.
    MirrorGroup {
        /// Complete selected representations.
        symbols: BTreeSet<SymbolRepresentationId>,
        /// Independently selected standalone anchors.
        anchors: BTreeSet<AnchorId>,
        /// Exact document-space point defining the reflection line.
        pivot: DrawingPoint,
        /// Horizontal or vertical reflection line.
        axis: MirrorAxis,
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
            Self::AssignOverview { symbol, device } => {
                let old = project.assign_overview_device(*symbol, *device)?;
                if old == *device {
                    return Ok(None);
                }
                Self::AssignOverview {
                    symbol: *symbol,
                    device: old,
                }
            }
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
                let value = project
                    .symbol_representation(*id)
                    .ok_or(SymbolError::MissingRepresentation(*id))?;
                let captions = value
                    .pins
                    .values()
                    .filter_map(|p| {
                        let a = project
                            .drawing()
                            .terminal_anchor(p.anchor)
                            .expect("owned pin");
                        (a.label_offset != DrawingPoint::default())
                            .then_some((a.id, a.label_offset))
                    })
                    .collect();
                Self::RestoreRepresentation {
                    value: Box::new(project.remove_symbol_representation(*id)?),
                    captions,
                }
            }
            Self::RestoreRepresentation { value, captions } => {
                if captions
                    .keys()
                    .any(|id| !value.pins.values().any(|m| m.anchor == *id))
                {
                    return Err(SymbolError::LayoutMismatch.into());
                }
                let mut candidate = project.clone();
                candidate.insert_symbol_representation((**value).clone())?;
                for (id, offset) in captions {
                    candidate.set_object_label_offset(ObjectLabelOwner::Anchor(*id), *offset)?;
                }
                *project = candidate;
                Self::RemoveRepresentation(value.id)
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
                    cables: project.symbol_layout(symbols.keys().copied())?.cables,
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
            Self::MirrorGroup {
                symbols,
                anchors,
                pivot,
                axis,
            } => {
                let old = project.mirror_symbols_and_anchors(
                    symbols.clone(),
                    anchors.clone(),
                    *pivot,
                    *axis,
                )?;
                if old.representations.is_empty()
                    && old.routes
                        == project
                            .drawing()
                            .route_layout(old.routes.anchors.iter().map(|a| a.id))?
                {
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
