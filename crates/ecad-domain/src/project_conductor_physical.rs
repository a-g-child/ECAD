//! Pinned ownership and cable-local marking checks for complete conductor physical values.
use super::Project;
use crate::reuse::OwnedObject;
use crate::{ConductorId, ConductorPhysical, ConductorPhysicalError, ModelError};

impl Project {
    /// Replace physical attributes while retaining electrical identity and all drawing geometry.
    /// Ordinary editing uses application commands for revision protection and exact history.
    /// # Errors
    /// Missing/pinned conductors or conflicting marks in the current cable reject without mutation.
    pub fn set_conductor_physical(
        &mut self,
        id: ConductorId,
        physical: ConductorPhysical,
    ) -> Result<ConductorPhysical, ModelError> {
        let current = self.conductor(id).ok_or(ModelError::MissingConductor(id))?;
        let previous = current.physical().clone();
        if previous == physical {
            return Ok(previous);
        }
        self.ensure_editable(OwnedObject::Conductor(id))?;
        if let Some(mark) = &physical.core_mark
            && let Some(cable) = self.conductor_cable(id)
        {
            for other in self.cables[&cable]
                .conductors()
                .filter(|other| *other != id)
            {
                if self.conductors[&other].physical().core_mark.as_ref() == Some(mark) {
                    return Err(ConductorPhysicalError::DuplicateCoreMark {
                        cable,
                        existing: other,
                        proposed: id,
                    }
                    .into());
                }
            }
        }
        self.check_cable_part_area(id, physical.nominal_area)?;
        let next = current.clone().with_physical(physical);
        self.conductors.insert(id, next);
        Ok(previous)
    }
}
