//! Indexed ownership, explicit real-core membership and invariant guards for selected cable parts.
use super::Project;
use crate::*;
use std::{collections::BTreeSet, sync::Arc};
impl Project {
    /// Immutable cable declarations in exact revision order; no physical objects are added.
    pub fn cable_parts(&self) -> impl ExactSizeIterator<Item = &Arc<CablePart>> {
        self.cable_parts.values()
    }
    /// One exact offline cable declaration.
    pub fn cable_part(&self, r: ManufacturerPartRef) -> Option<&Arc<CablePart>> {
        self.cable_parts.get(&r)
    }
    /// Nondefault real-cable requirements/selections in identity order.
    pub fn cable_part_states(&self) -> impl ExactSizeIterator<Item = (&CableId, &CablePartState)> {
        self.cable_part_states.iter()
    }
    /// Inspect one real cable's state; absence means wholly generic.
    pub fn cable_part_state(&self, id: CableId) -> Option<&CablePartState> {
        self.cable_part_states.get(&id)
    }
    /// Bundle an immutable cable source without shared publication or automatic adoption.
    /// # Errors
    /// Different content or a device declaration at the same exact reference rejects.
    pub fn insert_cable_part(&mut self, p: Arc<CablePart>) -> Result<bool, ModelError> {
        self.check_cable_part_source(&p)?;
        if self.manufacturer_part(p.reference()).is_some() {
            return Err(PartError::Conflict(p.reference()).into());
        }
        if let Some(old) = self.cable_part(p.reference()) {
            if old == &p {
                return Ok(false);
            }
            return Err(PartError::Conflict(p.reference()).into());
        }
        self.cable_parts.insert(p.reference(), p);
        Ok(true)
    }
    /// Remove only an unused source, retaining its exact body for undo.
    /// # Errors
    /// Missing or selected references reject without mutation.
    pub fn remove_cable_part(
        &mut self,
        r: ManufacturerPartRef,
    ) -> Result<Arc<CablePart>, ModelError> {
        if self
            .cable_part_states
            .values()
            .any(|s| s.assignment.as_ref().is_some_and(|a| a.part == r))
        {
            return Err(PartError::InUse(r).into());
        }
        self.cable_parts
            .remove(&r)
            .ok_or(PartError::Missing(r).into())
    }
    /// Replace requirements/selection atomically without copying physical attributes or altering wiring.
    /// # Errors
    /// Missing/pinned cable, malformed maps, incompatible or unaccepted unknown data reject.
    pub fn set_cable_part_state(
        &mut self,
        id: CableId,
        state: CablePartState,
    ) -> Result<CablePartState, ModelError> {
        self.cable(id).ok_or(ModelError::MissingCable(id))?;
        let old = self.cable_part_state(id).cloned().unwrap_or_default();
        if old == state {
            return Ok(old);
        }
        self.ensure_editable(crate::reuse::OwnedObject::Cable(id))?;
        let findings = self.cable_part_findings(id, &state)?;
        accept(&state, findings)?;
        if state == CablePartState::default() {
            self.cable_part_states.remove(&id);
        } else {
            self.cable_part_states.insert(id, state);
        }
        Ok(old)
    }
    /// Evaluate independent declared compatibility. Free-ended spares remain actual conductors.
    /// # Errors
    /// Foreign requirements, missing sources and incomplete/non-bijective maps reject structurally.
    pub fn cable_part_findings(
        &self,
        id: CableId,
        state: &CablePartState,
    ) -> Result<Vec<CablePartFinding>, ModelError> {
        let cable = self.cable(id).ok_or(ModelError::MissingCable(id))?;
        self.cable_part_findings_for(cable, state, None)
    }
    fn cable_part_findings_for(
        &self,
        cable: &Cable,
        state: &CablePartState,
        area: Option<(ConductorId, Option<NominalArea>)>,
    ) -> Result<Vec<CablePartFinding>, ModelError> {
        let members = cable.conductors().collect::<BTreeSet<_>>();
        if state.requirements.keys().any(|id| !members.contains(id)) {
            return Err(PartError::Invalid(
                "Requirements must address actual cores of this exact cable".into(),
            )
            .into());
        }
        let Some(a) = &state.assignment else {
            return Ok(vec![]);
        };
        let part = self
            .cable_part(a.part)
            .ok_or(PartError::Missing(a.part))?
            .content();
        if a.cores.len() != part.cores.len()
            || part.cores.iter().any(|c| !a.cores.contains_key(&c.id))
        {
            return Err(PartError::Invalid(
                "Map every exact physical cable-part core explicitly".into(),
            )
            .into());
        }
        let mapped = a.cores.values().copied().collect::<BTreeSet<_>>();
        if mapped.len() != a.cores.len() || mapped != members {
            return Err(PartError::Invalid("Map every physical core bijectively to an actual cable conductor, including spare cores; selection never creates conductors".into()).into());
        }
        for id in mapped {
            self.conductor(id).ok_or(ModelError::MissingConductor(id))?;
        }
        Ok(crate::cable_part_compatibility::findings(
            self, cable, state, part, area,
        ))
    }
    pub(super) fn validate_cable_parts(&self) -> Result<(), ModelError> {
        for (id, state) in &self.cable_part_states {
            accept(state, self.cable_part_findings(*id, state)?)?;
        }
        Ok(())
    }
    /// Validate a complete cable replacement before insertion; membership and construction are intent.
    pub(super) fn check_cable_part_body(&self, cable: &Cable) -> Result<(), ModelError> {
        if let Some(state) = self.cable_part_state(cable.id()) {
            accept(state, self.cable_part_findings_for(cable, state, None)?)?;
        }
        Ok(())
    }
    /// Area is a real physical field: edits cannot invalidate an accepted selection.
    pub(super) fn check_cable_part_area(
        &self,
        id: ConductorId,
        area: Option<NominalArea>,
    ) -> Result<(), ModelError> {
        if let Some(cable) = self.conductor_cable(id).and_then(|id| self.cable(id))
            && let Some(state) = self.cable_part_state(cable.id())
        {
            accept(
                state,
                self.cable_part_findings_for(cable, state, Some((id, area)))?,
            )?;
        }
        Ok(())
    }
}
fn accept(s: &CablePartState, f: Vec<CablePartFinding>) -> Result<(), ModelError> {
    if f.iter().any(|f| f.incompatible) {
        return Err(CablePartError::Incompatible(f).into());
    }
    if !f.is_empty() && !s.assignment.as_ref().is_some_and(|a| a.allow_unverified) {
        return Err(CablePartError::Unverified(f).into());
    }
    Ok(())
}
