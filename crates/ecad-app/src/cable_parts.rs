//! Closed cable-part proposals and revision-bound physical assembly observations.
use crate::*;
use ecad_domain::*;
use std::{collections::BTreeMap, sync::Arc};
/// Complete validated cable selection at its original revision; never recomputes mappings at commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CablePartPreview {
    revision: Revision,
    candidate: Project,
    commands: Vec<Command>,
}
impl CablePartPreview {
    /// Original session epoch/sequence.
    pub fn revision(&self) -> Revision {
        self.revision
    }
    /// Complete proposed project, without affecting history/checkpoints.
    pub fn candidate(&self) -> &Project {
        &self.candidate
    }
    /// Commit exactly this captured proposal through the normal document controller.
    /// # Errors
    /// Stale revisions and command failures reject atomically.
    pub fn commit<S: VersionedProjectStore>(self, d: &mut Document<S>) -> Result<bool, EditError> {
        d.execute_batch(self.revision, self.commands)
    }
}
/// Preview optional immutable source bundling and one complete real-cable selection.
/// # Errors
/// Invalid metadata, ownership, bijection or declared compatibility rejects without mutation.
pub fn preview_cable_part(
    s: &Session,
    source: Option<Arc<CablePart>>,
    cable: CableId,
    state: CablePartState,
) -> Result<CablePartPreview, ModelError> {
    let mut candidate = s.project().clone();
    let mut commands = vec![];
    if let Some(p) = source {
        let c = Command::InsertCablePart(p);
        if c.apply(&mut candidate)?.is_some() {
            commands.push(c);
        }
    }
    let c = Command::CablePartState { cable, state };
    if c.apply(&mut candidate)?.is_some() {
        commands.push(c);
    }
    candidate.validate()?;
    Ok(CablePartPreview {
        revision: s.revision(),
        candidate,
        commands,
    })
}
/// Declared-data result; never a certification or a conductor sizing calculation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CablePartStatus {
    /// Actual generic assembly with no part selected, including empty cables.
    Unassigned,
    /// All modeled declarations agree with independent intent.
    CheckedDeclarations,
    /// Explicitly accepted unknowns, retained in findings.
    Unverified,
}
/// One actual cable assembly; generic empty cables and free-ended spare cores remain visible.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CableBomRow {
    /// Exact assembly identity.
    pub cable: CableId,
    /// Current printed cable designation.
    pub designation: String,
    /// Real ordered overview endpoints, independent of drawing geometry.
    pub endpoints: [CableEndpoint; 2],
    /// Exact project pair/screen/bond identities; assignment does not replace them.
    pub structure: CableStructure,
    /// Every real member's current attributes and attached/free ends.
    pub cores: Vec<ConnectionConductor>,
    /// Independent requirements and exact complete mapping.
    pub state: CablePartState,
    /// Exact offline selected body, if any.
    pub part: Option<Arc<CablePart>>,
    /// Declared-data status.
    pub status: CablePartStatus,
    /// All modeled compatibility findings, including construction unknowns.
    pub findings: Vec<CablePartFinding>,
}
/// Cable-only BOM counting actual assemblies, not purchase lengths, routes or source bodies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CableBomReport {
    project: ProjectId,
    revision: Revision,
    rows: Vec<CableBomRow>,
}
impl CableBomReport {
    /// Capture each actual assembly once and each actual member once, in identity order.
    /// # Errors
    /// Invalid projects or selections reject rather than dropping rows.
    pub fn from_session(s: &Session) -> Result<Self, ModelError> {
        let p = s.project();
        p.validate()?;
        let electrical = ConnectionReport::from_session(s);
        let rows = p
            .cables()
            .map(|c| {
                let state = p.cable_part_state(c.id()).cloned().unwrap_or_default();
                let findings = p.cable_part_findings(c.id(), &state)?;
                let part = state
                    .assignment
                    .as_ref()
                    .map(|a| p.cable_part(a.part).expect("validated source").clone());
                let status = if part.is_none() {
                    CablePartStatus::Unassigned
                } else if findings.is_empty() {
                    CablePartStatus::CheckedDeclarations
                } else {
                    CablePartStatus::Unverified
                };
                Ok(CableBomRow {
                    cable: c.id(),
                    designation: c.designation().into(),
                    endpoints: [c.endpoint(End::A), c.endpoint(End::B)],
                    structure: c.structure().clone(),
                    cores: c
                        .conductors()
                        .map(|id| electrical.conductor(id).expect("actual member").clone())
                        .collect(),
                    state,
                    part,
                    status,
                    findings,
                })
            })
            .collect::<Result<Vec<_>, ModelError>>()?;
        Ok(Self {
            project: p.id(),
            revision: s.revision(),
            rows,
        })
    }
    /// Actual assembly rows, retaining unassigned and empty assemblies.
    pub fn rows(&self) -> &[CableBomRow] {
        &self.rows
    }
    /// Quantities of selected exact source revisions, in units of assemblies rather than length.
    pub fn quantities(&self) -> BTreeMap<ManufacturerPartRef, usize> {
        let mut counts = BTreeMap::new();
        for row in &self.rows {
            if let Some(p) = &row.part {
                *counts.entry(p.reference()).or_default() += 1;
            }
        }
        counts
    }
    /// Original project lineage.
    pub fn project_id(&self) -> ProjectId {
        self.project
    }
    /// Original session epoch and sequence.
    pub fn revision(&self) -> Revision {
        self.revision
    }
    /// Reopening, undo and all document edits conservatively invalidate current-value export.
    pub fn is_current(&self, s: &Session) -> bool {
        self.project == s.project().id() && self.revision == s.revision()
    }
}
