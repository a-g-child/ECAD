//! Closed project-local part proposals and physical device occurrence BOM snapshots.
use crate::*;
use ecad_domain::*;
use std::{collections::BTreeMap, sync::Arc};

/// Validated complete proposal, retaining its original revision and explicit mapping.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevicePartPreview {
    revision: Revision,
    candidate: Project,
    commands: Vec<Command>,
}
impl DevicePartPreview {
    /// Inspect the complete proposed project before committing it.
    pub fn candidate(&self) -> &Project {
        &self.candidate
    }
    /// Original session revision, never rebased by undo or equal values.
    pub fn revision(&self) -> Revision {
        self.revision
    }
    /// Commit the closed proposal through the document's atomic command batch.
    /// # Errors
    /// Stale revision or command failure rejects without changing history.
    pub fn commit<S: VersionedProjectStore>(self, d: &mut Document<S>) -> Result<bool, EditError> {
        d.execute_batch(self.revision, self.commands)
    }
}
/// Preview optional source bundling and one explicit occurrence state as a single edit.
/// Source references remain immutable; no automatic numbering or electrical mutation occurs.
/// # Errors
/// Invalid declarations, mapping, compatibility or pinned ownership rejects coherently.
pub fn preview_device_part(
    s: &Session,
    source: Option<Arc<ManufacturerPart>>,
    device: DeviceId,
    state: DevicePartState,
) -> Result<DevicePartPreview, ModelError> {
    let mapping = s
        .project()
        .part_reference_mapping(device)
        .filter(|b| {
            state
                .assignment
                .as_ref()
                .is_some_and(|a| a.part == b.mapping.part)
        })
        .cloned();
    preview_device_part_choice(s, source, device, state, mapping)
}
/// Preview an exact structural assignment and source bundle without rewriting wiring.
/// # Errors
/// Invalid source/reference maps, compatibility and ownership reject before document mutation.
pub fn preview_device_part_choice(
    s: &Session,
    source: Option<Arc<ManufacturerPart>>,
    device: DeviceId,
    state: DevicePartState,
    mapping: Option<OccurrencePartMapping>,
) -> Result<DevicePartPreview, ModelError> {
    let mut candidate = s.project().clone();
    let mut commands = vec![];
    if let Some(p) = source {
        let c = Command::InsertManufacturerPart(p);
        if c.apply(&mut candidate)?.is_some() {
            commands.push(c);
        }
    }
    let c = Command::DevicePartChoice {
        device,
        state,
        mapping,
    };
    if c.apply(&mut candidate)?.is_some() {
        commands.push(c);
    }
    candidate.validate()?;
    Ok(DevicePartPreview {
        revision: s.revision(),
        candidate,
        commands,
    })
}
/// Assign only an MFP to an equipment port, preserving equipment procurement and all real contacts.
/// # Errors
/// Missing/pinned groups, standalone groups and unavailable exact MFP bodies reject atomically.
pub fn preview_connector_part(
    s: &Session,
    connector: ConnectorRef,
    source: Option<Arc<ManufacturerPart>>,
) -> Result<DevicePartPreview, ModelError> {
    let d = s
        .project()
        .device(connector.device)
        .ok_or(ModelError::MissingDevice(connector.device))?;
    let group = d
        .connector(connector.connector)
        .ok_or_else(|| ConnectorError("Choose an existing equipment port".into()))?;
    if group.standalone {
        return Err(
            ConnectorError("Assign a standalone connector's MFP to its device".into()).into(),
        );
    }
    let mut commands = vec![];
    let mut candidate = s.project().clone();
    if let Some(body) = &source {
        let c = Command::InsertManufacturerPart(body.clone());
        if c.apply(&mut candidate)?.is_some() {
            commands.push(c);
        }
    }
    let groups = d
        .connectors()
        .cloned()
        .map(|mut g| {
            if g.id == connector.connector {
                g.part = source.as_ref().map(|p| p.reference());
            }
            g
        })
        .collect();
    let c = Command::DeviceConnectors {
        device: connector.device,
        groups,
    };
    if c.apply(&mut candidate)?.is_some() {
        commands.push(c);
    }
    candidate.validate()?;
    Ok(DevicePartPreview {
        revision: s.revision(),
        candidate,
        commands,
    })
}
/// Outcome of comparing declarations; never a certification of physical suitability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DevicePartStatus {
    /// Generic occurrence with no selected part.
    Unassigned,
    /// All modeled declarations satisfy the explicit requirements.
    CheckedDeclarations,
    /// Explicitly accepted missing information, retained in findings.
    Unverified,
}
/// One actual device occurrence; drawings and unused source bodies never add rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceBomRow {
    /// Stable occurrence identity.
    pub device: DeviceId,
    /// Current printed reference.
    pub designation: String,
    /// Functional scope, independent of display reference uniqueness.
    pub subsystem: Option<SubsystemId>,
    /// Requirements and explicit mapping, including physical spare contacts.
    pub state: DevicePartState,
    /// Exact selected offline declaration, if any.
    pub part: Option<Arc<ManufacturerPart>>,
    /// Declared compatibility outcome.
    pub status: DevicePartStatus,
    /// Every modeled unknown, including exact real and part contact identities.
    pub findings: Vec<PartFinding>,
}
/// Device-only BOM at one revision. Cable assemblies and procurement are outside this report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceBomReport {
    project: ProjectId,
    revision: Revision,
    rows: Vec<DeviceBomRow>,
}
impl DeviceBomReport {
    /// Capture actual devices once in deterministic identity order.
    /// # Errors
    /// Rejects an invalid session project instead of omitting malformed selections.
    pub fn from_session(s: &Session) -> Result<Self, ModelError> {
        let p = s.project();
        p.validate()?;
        let rows = p
            .devices()
            .map(|d| {
                let state = p.device_part_state(d.id()).cloned().unwrap_or_default();
                let findings = p.part_findings(d.id(), &state)?;
                let part = state.assignment.as_ref().map(|a| {
                    p.manufacturer_part(a.part)
                        .expect("validated source")
                        .clone()
                });
                let status = if part.is_none() {
                    DevicePartStatus::Unassigned
                } else if findings.is_empty() {
                    DevicePartStatus::CheckedDeclarations
                } else {
                    DevicePartStatus::Unverified
                };
                Ok(DeviceBomRow {
                    device: d.id(),
                    designation: d.designation().into(),
                    subsystem: d.subsystem(),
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
    /// Actual device rows, including every generic unassigned occurrence.
    pub fn rows(&self) -> &[DeviceBomRow] {
        &self.rows
    }
    /// Exact source revision quantities; unassigned occurrences remain in rows.
    pub fn quantities(&self) -> BTreeMap<ManufacturerPartRef, usize> {
        let mut counts = BTreeMap::new();
        for r in &self.rows {
            if let Some(p) = &r.part {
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
    /// Undo, reopening and any committed edit invalidate current-value export.
    pub fn is_current(&self, s: &Session) -> bool {
        self.project == s.project().id() && self.revision == s.revision()
    }
}
