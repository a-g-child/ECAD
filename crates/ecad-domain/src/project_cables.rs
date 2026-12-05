//! Cable membership ownership and consistency between overview ends and core wiring.

use super::Project;
use crate::reuse::OwnedObject;
use crate::{Cable, CableEndpoint, CableId, Conductor, ConductorId, End, ModelError};

impl Project {
    /// Iterate cable assemblies in stable identity order.
    pub fn cables(&self) -> impl ExactSizeIterator<Item = &Cable> {
        self.cables.values()
    }
    /// Find an overview cable and its core identities.
    pub fn cable(&self, id: CableId) -> Option<&Cable> {
        self.cables.get(&id)
    }
    /// Find the unique owning cable, if the conductor is a cable core.
    pub fn conductor_cable(&self, id: ConductorId) -> Option<CableId> {
        self.conductor_cables.get(&id).copied()
    }

    /// Group existing conductors without copying their electrical state.
    /// # Errors
    /// Rejects duplicates, nonexistent endpoints/cores, reused cores, or mismatched wiring.
    pub fn insert_cable(&mut self, cable: Cable) -> Result<(), ModelError> {
        if self.cables.contains_key(&cable.id()) {
            return Err(ModelError::DuplicateCable(cable.id()));
        }
        self.check_cable(&cable)?;
        for conductor in cable.conductors() {
            self.conductor_cables.insert(conductor, cable.id());
        }
        for end in [End::A, End::B] {
            if let Some(group) = cable.connector(end) {
                self.connector_cables.insert(group, (cable.id(), end));
            }
        }
        self.cables.insert(cable.id(), cable);
        Ok(())
    }

    /// Ungroup an assembly, preserving its individual conductors and terminations.
    /// # Errors
    /// Returns a missing-cable error without mutation when absent.
    pub fn remove_cable(&mut self, id: CableId) -> Result<Cable, ModelError> {
        if self.cable_part_states.contains_key(&id) {
            return Err(crate::PartError::Invalid(
                "Clear cable part requirements and selection before ungrouping this cable".into(),
            )
            .into());
        }
        if self.symbol_cable_links().any(|l| l.cable == id) {
            return Err(crate::ConnectorError(
                "Remove cable depictions before ungrouping their actual cable".into(),
            )
            .into());
        }
        if self
            .hierarchy_drawings()
            .values()
            .any(|h| h.cables.contains_key(&id))
        {
            return Err(crate::HierarchyDrawingError(
                "Remove the cable's overview representations before removing its grouping".into(),
            )
            .into());
        }
        self.ensure_editable(OwnedObject::Cable(id))?;
        let cable = self
            .cables
            .remove(&id)
            .ok_or(ModelError::MissingCable(id))?;
        for end in [End::A, End::B] {
            if let Some(group) = cable.connector(end) {
                self.connector_cables.remove(&group);
            }
        }
        for conductor in cable.conductors() {
            self.conductor_cables.remove(&conductor);
        }
        Ok(cable)
    }

    /// Replace addressed complete cable bodies together, retaining exact old bodies.
    /// # Errors
    /// Pinned bodies, mismatched map identities, invalid wiring/core membership or
    /// invalidated hierarchy representations reject without exposing intermediate removals.
    pub fn replace_cables(
        &mut self,
        changes: std::collections::BTreeMap<CableId, Option<Cable>>,
    ) -> Result<std::collections::BTreeMap<CableId, Option<Cable>>, ModelError> {
        let previous = changes
            .keys()
            .map(|id| (*id, self.cable(*id).cloned()))
            .collect();
        let mut candidate = self.clone();
        for (id, value) in &changes {
            self.ensure_editable(OwnedObject::Cable(*id))?;
            if value.as_ref().is_some_and(|c| c.id() != *id) {
                return Err(crate::HierarchyDrawingError(
                    "Cable replacement key differs from its identity".into(),
                )
                .into());
            }
            if let Some(old) = candidate.cables.remove(id) {
                for end in [End::A, End::B] {
                    if let Some(group) = old.connector(end) {
                        candidate.connector_cables.remove(&group);
                    }
                }
                for core in old.conductors() {
                    candidate.conductor_cables.remove(&core);
                }
            }
        }
        for cable in changes.into_values().flatten() {
            candidate.insert_cable(cable)?;
        }
        candidate.validate()?;
        *self = candidate;
        Ok(previous)
    }

    /// Replace only source-owned construction records, returning the exact prior value.
    /// # Errors
    /// Missing/pinned cable, foreign cores or incompatible bond targets reject atomically.
    pub fn set_cable_structure(
        &mut self,
        id: CableId,
        structure: crate::CableStructure,
    ) -> Result<crate::CableStructure, ModelError> {
        self.ensure_editable(OwnedObject::Cable(id))?;
        let old = self.cable(id).ok_or(ModelError::MissingCable(id))?;
        let candidate = old.clone().with_structure(structure)?;
        self.check_cable(&candidate)?;
        let previous = old.structure().clone();
        self.cables.insert(id, candidate);
        Ok(previous)
    }

    pub(super) fn check_cable(&self, cable: &Cable) -> Result<(), ModelError> {
        self.check_instance_cable(cable)?;
        let mut groups = std::collections::BTreeSet::new();
        for end in [End::A, End::B] {
            if let Some(r) = cable.connector(end) {
                let connector = self.connector(r).ok_or_else(|| {
                    crate::ConnectorError("Choose an existing real connector".into())
                })?;
                if !groups.insert(r)
                    || self
                        .connector_cable(r)
                        .is_some_and(|(id, e)| id != cable.id() || e != end)
                {
                    return Err(crate::ConnectorError(
                        "This connector already has an attached cable end".into(),
                    )
                    .into());
                }
                let matches = match cable.endpoint(end) {
                    CableEndpoint::Device(d) => d == r.device,
                    CableEndpoint::Subsystem(s) => connector
                        .contacts
                        .keys()
                        .all(|t| self.exposes_terminal(s, *t)),
                };
                if !matches {
                    return Err(crate::ConnectorError("The cable end must address its connector's actual owner or exposed interface".into()).into());
                }
            }
        }

        for end in [End::A, End::B] {
            match cable.endpoint(end) {
                CableEndpoint::Device(id) if !self.devices.contains_key(&id) => {
                    return Err(ModelError::MissingDevice(id));
                }
                CableEndpoint::Subsystem(id) => self.require_subsystem(Some(id))?,
                _ => {}
            }
        }
        for bond in cable.structure().bonds() {
            self.check_connector_terminal(bond.terminal())?;
            if cable.connector(bond.end()).is_some_and(|r| {
                self.connector(r)
                    .is_none_or(|g| !g.contacts.contains_key(&bond.terminal()))
            }) {
                return Err(crate::ConnectorError(
                    "The screen bond must use a contact of the attached connector".into(),
                )
                .into());
            }
            self.check_terminal(Some(bond.terminal()))?;
            let matches = match cable.endpoint(bond.end()) {
                CableEndpoint::Device(d) => self.terminal_owner(bond.terminal()) == Some(d),
                CableEndpoint::Subsystem(s) => self.exposes_terminal(s, bond.terminal()),
            };
            if !matches {
                return Err(crate::CableStructureError::BondEndpoint(
                    cable.id(),
                    bond.id(),
                    bond.terminal(),
                )
                .into());
            }
        }
        let mut marks = std::collections::BTreeMap::new();
        for id in cable.conductors() {
            if self
                .conductor_cables
                .get(&id)
                .is_some_and(|owner| *owner != cable.id())
            {
                return Err(ModelError::ConductorInCable(id));
            }
            let conductor = self
                .conductors
                .get(&id)
                .ok_or(ModelError::MissingConductor(id))?;
            if let Some(mark) = &conductor.physical().core_mark
                && let Some(existing) = marks.insert(mark.as_str(), id)
            {
                return Err(crate::ConductorPhysicalError::DuplicateCoreMark {
                    cable: cable.id(),
                    existing,
                    proposed: id,
                }
                .into());
            }
            self.check_core_endpoints(cable, conductor)?;
        }
        self.check_cable_part_body(cable)?;
        Ok(())
    }

    pub(super) fn check_core_endpoints(
        &self,
        cable: &Cable,
        conductor: &Conductor,
    ) -> Result<(), ModelError> {
        for end in [End::A, End::B] {
            let Some(terminal) = conductor.endpoint(end) else {
                continue;
            };
            let matches = match cable.endpoint(end) {
                CableEndpoint::Device(id) => self.terminal_owner(terminal) == Some(id),
                CableEndpoint::Subsystem(id) => self.exposes_terminal(id, terminal),
            };
            let matches = matches
                && cable.connector(end).is_none_or(|r| {
                    self.connector(r)
                        .is_some_and(|g| g.contacts.contains_key(&terminal))
                });
            if !matches {
                return Err(ModelError::CableEndpointMismatch(
                    cable.id(),
                    conductor.id(),
                    end,
                ));
            }
        }
        Ok(())
    }
}
