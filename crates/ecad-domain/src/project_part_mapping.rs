//! Validated occurrence reference bindings with atomic localized state replacement.
use super::Project;
use crate::*;
use std::collections::BTreeSet;
impl Project {
    /// Offline structural mappings in stable actual-device order.
    pub fn part_reference_mappings(
        &self,
    ) -> impl ExactSizeIterator<Item = (&DeviceId, &OccurrencePartMapping)> {
        self.part_reference_mappings.iter()
    }
    /// Saved reference intent for an actual occurrence, independent of its representations.
    pub fn part_reference_mapping(&self, device: DeviceId) -> Option<&OccurrencePartMapping> {
        self.part_reference_mappings.get(&device)
    }
    /// Replace electrical selection and structural evidence coherently, without geometry changes.
    /// # Errors
    /// Pinned ownership, incompatible requirements, foreign endpoints and stale source links reject atomically.
    pub fn set_device_part_choice(
        &mut self,
        device: DeviceId,
        state: DevicePartState,
        mapping: Option<OccurrencePartMapping>,
    ) -> Result<(DevicePartState, Option<OccurrencePartMapping>), ModelError> {
        let old = (
            self.device_part_state(device).cloned().unwrap_or_default(),
            self.part_reference_mapping(device).cloned(),
        );
        if old == (state.clone(), mapping.clone()) {
            return Ok(old);
        }
        self.ensure_editable(crate::reuse::OwnedObject::Device(device))?;
        let mut candidate = self.clone();
        candidate.part_reference_mappings.remove(&device);
        candidate.set_device_part_state(device, state)?;
        if let Some(mapping) = mapping {
            candidate.check_part_mapping(device, &mapping)?;
            candidate.part_reference_mappings.insert(device, mapping);
        }
        self.device_part_states = candidate.device_part_states;
        self.part_reference_mappings = candidate.part_reference_mappings;
        Ok(old)
    }
    pub(super) fn validate_part_mappings(&self) -> Result<(), ModelError> {
        for (device, mapping) in &self.part_reference_mappings {
            self.check_part_mapping(*device, mapping)?;
        }
        Ok(())
    }
    fn check_part_mapping(
        &self,
        device: DeviceId,
        value: &OccurrencePartMapping,
    ) -> Result<(), ModelError> {
        let invalid = |message: &str| ModelError::from(PartError::Invalid(message.into()));
        let assignment = self
            .device_part_state(device)
            .and_then(|s| s.assignment.as_ref())
            .ok_or_else(|| invalid("A reference mapping requires an assigned MFP"))?;
        let body = self
            .symbol_revision(value.mapping.symbol)
            .ok_or(SymbolError::MissingRevision(value.mapping.symbol))?;
        let part = self
            .manufacturer_part(assignment.part)
            .ok_or(PartError::Missing(assignment.part))?;
        if value.mapping.part != assignment.part
            || value.connections.len() > 256
            || value.connections.is_empty()
        {
            return Err(invalid(
                "Reference mapping sources do not match the assignment",
            ));
        }
        value.mapping.validate(body, part, &value.record())?;
        let expected = part_mapping_connections(part, &value.record());
        if expected.len() != value.connections.len()
            || expected.iter().any(|(id, name)| {
                value
                    .connections
                    .get(id)
                    .is_none_or(|v| &v.reference != name)
            })
        {
            return Err(invalid(
                "Keep every exact MFP reference in the offline mapping",
            ));
        }
        let mut used = BTreeSet::new();
        for (id, binding) in &value.connections {
            if binding.reference.trim().is_empty() || binding.reference.len() > 4096 {
                return Err(invalid("Use a nonblank manufacturer reference"));
            }
            if let Some(t) = binding.terminal
                && (self.terminal_owner(t) != Some(device) || !used.insert(t))
            {
                return Err(invalid(
                    "Reference bindings must use distinct real terminals of this device",
                ));
            }
            if let PartConnectionRef::Terminal(t) = id
                && assignment.terminals.get(t) != Some(&binding.terminal)
            {
                return Err(invalid("Physical and reference mappings must agree"));
            }
        }
        if used
            != self
                .device(device)
                .ok_or_else(|| invalid("The mapped device is unavailable"))?
                .terminals()
                .map(Terminal::id)
                .collect()
        {
            return Err(invalid(
                "Account for every real terminal in the reference mapping",
            ));
        }
        for endpoint in value.mapping.links.values() {
            if value
                .connections
                .get(endpoint)
                .is_none_or(|b| b.terminal.is_none())
            {
                return Err(invalid(
                    "Every displayed symbol pin needs a real terminal binding",
                ));
            }
        }
        for representation in self
            .symbol_representations()
            .filter(|s| s.device == device && s.symbol == value.mapping.symbol)
        {
            for (pin, target) in &representation.pins {
                let terminal = value
                    .mapping
                    .links
                    .get(pin)
                    .and_then(|id| value.connections.get(id))
                    .and_then(|b| b.terminal);
                if terminal != Some(target.terminal) {
                    return Err(invalid(
                        "This mapping conflicts with an existing symbol terminal binding",
                    ));
                }
            }
        }
        Ok(())
    }
}
