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
