//! Complete non-mutating symbol placement preflight shared by previews and committed actions.
use crate::{Command, SymbolCommand};
use ecad_domain::*;
use std::sync::Arc;
/// A validated candidate and its localized document commands. Never persisted as document data.
pub struct SymbolPlacementPlan {
    /// Commit these commands together at the original session revision.
    pub commands: Vec<Command>,
    /// Validated non-authoritative scene source for host previews.
    pub candidate: Project,
}
/// Preflight a new representation and optional new equipment without changing source data.
/// # Errors
/// Rejects duplicate new designations, mismatched device identity and all body/mapping/geometry errors.
pub fn plan_symbol_placement(
    project: &Project,
    body: Arc<SymbolRevision>,
    device: Option<Device>,
    representation: SymbolRepresentation,
) -> Result<SymbolPlacementPlan, ModelError> {
    if body.reference() != representation.symbol {
        return Err(SymbolError::InvalidMapping(representation.id).into());
    }
    if let Some(device) = &device {
        if device.id() != representation.device {
            return Err(SymbolError::InvalidMapping(representation.id).into());
        }
        if project
            .devices()
            .any(|d| d.subsystem() == device.subsystem() && d.designation() == device.designation())
        {
            return Err(SymbolError::DuplicateDesignation(device.designation().into()).into());
        }
    }
    let mut commands = vec![SymbolCommand::InsertRevision(body).into()];
    if let Some(device) = device {
        commands.push(Command::InsertDevice(device));
    }
    commands.push(SymbolCommand::InsertRepresentation(Box::new(representation)).into());
    let mut candidate = project.clone();
    for command in &commands {
        command.apply(&mut candidate)?;
    }
    candidate.validate()?;
    Ok(SymbolPlacementPlan {
        commands,
        candidate,
    })
}

/// Complete captured manufacturer selection for an automatically assigned new device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolPlacementPart {
    /// Exact offline reference evidence for the newly created occurrence.
    pub mapping: Option<OccurrencePartMapping>,
    /// Exact body to bundle for offline use.
    pub body: Arc<ManufacturerPart>,
    /// Validated occurrence assignment; unspecified electrical data remains Unverified.
    pub state: DevicePartState,
}
/// Plan symbol placement and its captured default part in one undoable batch.
/// # Errors
/// Existing-device reassignment, missing/incompatible assignments and invalid placements reject.
pub fn plan_mapped_symbol_placement(
    project: &Project,
    body: Arc<SymbolRevision>,
    device: Option<Device>,
    representation: SymbolRepresentation,
    part: Option<SymbolPlacementPart>,
) -> Result<SymbolPlacementPlan, ModelError> {
    let device_id = device.as_ref().map(Device::id);
    let mut plan = plan_symbol_placement(project, body, device, representation)?;
    if let Some(part) = part {
        let device = device_id.ok_or_else(|| {
            ModelError::from(PartError::Invalid(
                "Default parts apply only to newly placed equipment".into(),
            ))
        })?;
        if part.state.assignment.as_ref().map(|a| a.part) != Some(part.body.reference()) {
            return Err(
                PartError::Invalid("Placement part and assignment must match".into()).into(),
            );
        }
        for command in [
            Command::InsertManufacturerPart(part.body),
            Command::DevicePartChoice {
                device,
                mapping: part.mapping,
                state: part.state,
            },
        ] {
            command.apply(&mut plan.candidate)?;
            plan.commands.push(command);
        }
        plan.candidate.validate()?;
    }
    Ok(plan)
}
