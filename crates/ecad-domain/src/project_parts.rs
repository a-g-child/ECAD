//! Immutable project-local part sources and ownership-checked occurrence choices.
use super::Project;
use crate::*;
use std::{collections::BTreeSet, sync::Arc};
impl Project {
    /// Project-bundled immutable manufacturer declarations in exact reference order.
    pub fn manufacturer_parts(&self) -> impl ExactSizeIterator<Item = &Arc<ManufacturerPart>> {
        self.manufacturer_parts.values()
    }
    /// Find one exact offline part body.
    pub fn manufacturer_part(&self, r: ManufacturerPartRef) -> Option<&Arc<ManufacturerPart>> {
        self.manufacturer_parts.get(&r)
    }
    /// Inspect nondefault project occurrence requirements/selections in real device order.
    pub fn device_part_states(
        &self,
    ) -> impl ExactSizeIterator<Item = (&DeviceId, &DevicePartState)> {
        self.device_part_states.iter()
    }
    /// Inspect a current occurrence choice; absence means wholly generic/unassigned.
    pub fn device_part_state(&self, d: DeviceId) -> Option<&DevicePartState> {
        self.device_part_states.get(&d)
    }
    /// Bundle a declaration without external library publication or automatic adoption.
    /// # Errors
    /// Different content at an existing immutable reference rejects.
    pub fn insert_manufacturer_part(
        &mut self,
        part: Arc<ManufacturerPart>,
    ) -> Result<bool, ModelError> {
        self.check_device_part_source(&part)?;
        if self.cable_part(part.reference()).is_some() {
            return Err(PartError::Conflict(part.reference()).into());
        }
        if let Some(old) = self.manufacturer_part(part.reference()) {
            if old == &part {
                return Ok(false);
            }
            return Err(PartError::Conflict(part.reference()).into());
        }
        self.manufacturer_parts.insert(part.reference(), part);
        Ok(true)
    }
    /// Remove only an unused project source, retaining its exact body for history.
    /// # Errors
    /// Missing or selected references reject without mutation.
    pub fn remove_manufacturer_part(
        &mut self,
        r: ManufacturerPartRef,
    ) -> Result<Arc<ManufacturerPart>, ModelError> {
        if self
            .device_part_states
            .values()
            .any(|s| s.assignment.as_ref().is_some_and(|a| a.part == r))
            || self
                .devices()
                .any(|d| d.connectors().any(|c| c.part == Some(r)))
        {
            return Err(PartError::InUse(r).into());
        }
        self.manufacturer_parts
            .remove(&r)
            .ok_or(PartError::Missing(r).into())
    }
    /// Replace complete requirements/selection atomically, preserving every electrical identity and route.
    /// # Errors
    /// Pinned ownership, malformed maps, incompatible declarations or unaccepted unknowns reject.
    pub fn set_device_part_state(
        &mut self,
        device: DeviceId,
        state: DevicePartState,
    ) -> Result<DevicePartState, ModelError> {
        self.device(device)
            .ok_or(ModelError::MissingDevice(device))?;
        let old = self.device_part_state(device).cloned().unwrap_or_default();
        if old == state {
            return Ok(old);
        }
        self.ensure_editable(crate::reuse::OwnedObject::Device(device))?;
        let findings = self.part_findings(device, &state)?;
        if findings.iter().any(|f| f.incompatible) {
            return Err(PartError::Incompatible(findings).into());
        }
        if !findings.is_empty()
            && !state
                .assignment
                .as_ref()
                .is_some_and(|a| a.allow_unverified)
        {
            return Err(PartError::Unverified(findings).into());
        }
        if old.assignment.as_ref().map(|a| a.part) == state.assignment.as_ref().map(|a| a.part)
            && let Some(mapping) = self.part_reference_mapping(device)
        {
            for (endpoint, binding) in &mapping.connections {
                if let PartConnectionRef::Terminal(id) = endpoint
                    && state.assignment.as_ref().and_then(|a| a.terminals.get(id))
                        != Some(&binding.terminal)
                {
                    return Err(PartError::Invalid(
                        "Update the reference mapping with this physical assignment".into(),
                    )
                    .into());
                }
            }
        }
        if old.assignment.as_ref().map(|a| a.part) != state.assignment.as_ref().map(|a| a.part) {
            self.part_reference_mappings.remove(&device);
        }
        if state == DevicePartState::default() {
            self.device_part_states.remove(&device);
        } else {
            self.device_part_states.insert(device, state);
        }
        Ok(old)
    }
    /// Evaluate complete declared compatibility without mutation or guessing missing information.
    /// Hard mapping/reference errors are distinct from inspectable role/rating findings.
    /// # Errors
    /// Missing sources/owners, foreign requirement terminals and incomplete/duplicate maps reject.
    pub fn part_findings(
        &self,
        device: DeviceId,
        state: &DevicePartState,
    ) -> Result<Vec<PartFinding>, ModelError> {
        let owner = self
            .device(device)
            .ok_or(ModelError::MissingDevice(device))?;
        if state
            .requirements
            .terminals
            .keys()
            .any(|t| self.terminal_owner(*t) != Some(device))
        {
            return Err(PartError::Invalid(
                "Requirements must address real terminals of this exact occurrence".into(),
            )
            .into());
        }
        if let Some(i) = &state.requirements.interface {
            crate::manufacturer_part::check_part_text(&i.family)?;
            crate::manufacturer_part::check_part_text(&i.keying)?;
            if state.requirements.kind == Some(PartKind::Device) {
                return Err(PartError::Invalid(
                    "Connector requirements cannot declare device classification".into(),
                )
                .into());
            }
        }
        let Some(a) = &state.assignment else {
            return Ok(vec![]);
        };
        let part = self
            .manufacturer_part(a.part)
            .ok_or(PartError::Missing(a.part))?
            .content();
        if a.selection_only {
            if !a.terminals.is_empty() {
                return Err(PartError::Invalid(
                    "A part-only selection has no declared contact mapping".into(),
                )
                .into());
            }
            return Ok(crate::part_compatibility::findings(
                &state.requirements,
                a,
                part,
            ));
        }
        if a.terminals.len() != part.terminals.len()
            || part
                .terminals
                .iter()
                .any(|t| !a.terminals.contains_key(&t.id))
        {
            return Err(PartError::Invalid(
                "Map every exact part terminal, explicitly marking unused part contacts as spare"
                    .into(),
            )
            .into());
        }
        let mut used = BTreeSet::new();
        for t in a.terminals.values().flatten() {
            if self.terminal_owner(*t) != Some(device) || !used.insert(*t) {
                return Err(PartError::Invalid(
                    "Map distinct real terminals of this exact device occurrence".into(),
                )
                .into());
            }
        }
        if !part.terminals.is_empty() && used != owner.terminals().map(Terminal::id).collect() {
            return Err(PartError::Invalid("Map every real device terminal exactly once; changing a part never adds or removes terminals".into()).into());
        }
        let mut findings = crate::part_compatibility::findings(&state.requirements, a, part);
        if part.terminals.is_empty() && owner.terminals().len() > 0 {
            findings.push(PartFinding {
                code: PartFindingCode::ContactsUnknown,
                terminal: None,
                part_terminal: None,
                incompatible: false,
            });
        }
        Ok(findings)
    }
    pub(super) fn validate_parts(&self) -> Result<(), ModelError> {
        for (device, state) in &self.device_part_states {
            let f = self.part_findings(*device, state)?;
            if f.iter().any(|f| f.incompatible) {
                return Err(PartError::Incompatible(f).into());
            }
            if !f.is_empty()
                && !state
                    .assignment
                    .as_ref()
                    .is_some_and(|a| a.allow_unverified)
            {
                return Err(PartError::Unverified(f).into());
            }
        }
        Ok(())
    }
}
