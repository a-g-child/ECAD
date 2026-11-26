//! Project occurrence numbers, independent of reusable conductor bodies and drawings.
use super::Project;
use crate::{ConductorId, ModelError, PropertyError};
use std::collections::BTreeMap;

impl Project {
    /// Read a conductor's optional project number; require the conductor separately when addressing input.
    pub fn wire_number(&self, id: ConductorId) -> Option<&str> {
        self.wire_numbers.get(&id).map(String::as_str)
    }

    /// Iterate present occurrence numbers in conductor-ID order; source bodies contain none.
    pub fn wire_numbers(&self) -> impl Iterator<Item = (ConductorId, &str)> {
        self.wire_numbers
            .iter()
            .map(|(id, value)| (*id, value.as_str()))
    }

    /// Set or explicitly clear an occurrence number, returning its exact previous value.
    /// Pinned source ownership does not restrict this project parameter.
    /// Ordinary editing uses application commands for revision checks and undo.
    /// # Errors
    /// Missing conductors, invalid text or a duplicate project number reject without mutation.
    pub fn set_wire_number(
        &mut self,
        id: ConductorId,
        number: Option<String>,
    ) -> Result<Option<String>, ModelError> {
        if !self.conductors.contains_key(&id) {
            return Err(ModelError::MissingConductor(id));
        }
        if let Some(value) = &number {
            validate_wire_number_text(value)?;
            if let Some((existing, _)) = self
                .wire_numbers
                .iter()
                .find(|(other, text)| **other != id && *text == value)
            {
                return Err(PropertyError::DuplicateWireNumber {
                    existing: *existing,
                    proposed: id,
                }
                .into());
            }
        }
        Ok(match number {
            Some(value) => self.wire_numbers.insert(id, value),
            None => self.wire_numbers.remove(&id),
        })
    }

    /// Replace the addressed occurrence numbers simultaneously, allowing final-map swaps.
    /// Pinned source bodies are unaffected. Returns exact old values for localized undo.
    /// # Errors
    /// Missing conductors, invalid labels or duplicate resulting values reject without mutation.
    pub fn replace_wire_numbers(
        &mut self,
        changes: BTreeMap<ConductorId, Option<String>>,
    ) -> Result<BTreeMap<ConductorId, Option<String>>, ModelError> {
        let mut candidate = self.wire_numbers.clone();
        let mut previous = BTreeMap::new();
        for (id, value) in &changes {
            if !self.conductors.contains_key(id) {
                return Err(ModelError::MissingConductor(*id));
            }
            previous.insert(*id, self.wire_numbers.get(id).cloned());
            match value {
                Some(value) => {
                    candidate.insert(*id, value.clone());
                }
                None => {
                    candidate.remove(id);
                }
            }
        }
        self.check_number_map(&candidate)?;
        self.wire_numbers = candidate;
        Ok(previous)
    }

    pub(super) fn validate_wire_numbers(&self) -> Result<(), ModelError> {
        self.check_number_map(&self.wire_numbers)
    }
    fn check_number_map(&self, values: &BTreeMap<ConductorId, String>) -> Result<(), ModelError> {
        let mut seen = BTreeMap::new();
        for (id, value) in values {
            if !self.conductors.contains_key(id) {
                return Err(ModelError::MissingConductor(*id));
            }
            validate_wire_number_text(value)?;
            if let Some(existing) = seen.insert(value, *id) {
                return Err(PropertyError::DuplicateWireNumber {
                    existing,
                    proposed: *id,
                }
                .into());
            }
        }
        Ok(())
    }
}

/// Validate exact project wire-number text without requiring a project.
/// # Errors
/// Rejects empty/oversized text, controls and surrounding Unicode whitespace.
pub fn validate_wire_number_text(value: &str) -> Result<(), ModelError> {
    if value.is_empty()
        || value.chars().count() > 128
        || value.trim() != value
        || value.chars().any(char::is_control)
    {
        return Err(PropertyError::InvalidWireNumber.into());
    }
    Ok(())
}
