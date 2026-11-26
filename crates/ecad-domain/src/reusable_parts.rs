//! Source-owned part state remapping and immutable catalogue consistency.
use crate::*;
use std::{collections::BTreeMap, sync::Arc};

/// Part declarations and occurrence states carried by one electrical materialization.
/// Part-local contact/core identities and exact source revisions remain unchanged;
/// only real electrical identities are mapped into the new occurrence.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InstanceParts {
    /// Offline immutable device/connector declarations, including unused bodies.
    pub devices: Vec<Arc<ManufacturerPart>>,
    /// Offline immutable cable declarations, including unused bodies.
    pub cables: Vec<Arc<CablePart>>,
    /// Independent requirements and selections addressed to placed devices/terminals.
    pub device_states: BTreeMap<DeviceId, DevicePartState>,
    /// Independent requirements and selections addressed to placed cables/conductors.
    pub cable_states: BTreeMap<CableId, CablePartState>,
}
impl InstanceParts {
    /// Called only after the complete electrical identity maps have been validated.
    pub(crate) fn remap(p: &Project, ids: &InstanceIds) -> Self {
        Self {
            devices: p.manufacturer_parts().cloned().collect(),
            cables: p.cable_parts().cloned().collect(),
            device_states: p
                .device_part_states()
                .map(|(id, s)| {
                    let mut s = s.clone();
                    s.requirements.terminals = s
                        .requirements
                        .terminals
                        .into_iter()
                        .map(|(t, r)| (ids.terminals[&t], r))
                        .collect();
                    if let Some(a) = &mut s.assignment {
                        for t in a.terminals.values_mut().flatten() {
                            *t = ids.terminals[t];
                        }
                    }
                    (ids.devices[id], s)
                })
                .collect(),
            cable_states: p
                .cable_part_states()
                .map(|(id, s)| {
                    let mut s = s.clone();
                    s.requirements = s
                        .requirements
                        .into_iter()
                        .map(|(c, r)| (ids.conductors[&c], r))
                        .collect();
                    if let Some(a) = &mut s.assignment {
                        for c in a.cores.values_mut() {
                            *c = ids.conductors[c];
                        }
                    }
                    (ids.cables[id], s)
                })
                .collect(),
        }
    }

    /// Install into an unbound adoption candidate; its caller owns atomicity.
    pub(crate) fn install(self, p: &mut Project) -> Result<(), ModelError> {
        for part in self.devices {
            p.insert_manufacturer_part(part)?;
        }
        for part in self.cables {
            p.insert_cable_part(part)?;
        }
        for (id, state) in self.device_states {
            p.set_device_part_state(id, state)?;
        }
        for (id, state) in self.cable_states {
            p.set_cable_part_state(id, state)?;
        }
        Ok(())
    }
}

impl Project {
    /// Validate catalogue identity across standalone bodies, without copying sources.
    pub(crate) fn check_part_catalogue(&self, other: &Project) -> Result<(), PartError> {
        for p in other.manufacturer_parts() {
            self.check_device_part_source(p)?;
        }
        for p in other.cable_parts() {
            self.check_cable_part_source(p)?;
        }
        Ok(())
    }

    pub(crate) fn check_device_part_source(&self, p: &ManufacturerPart) -> Result<(), PartError> {
        for body in std::iter::once(self).chain(self.definitions().map(SubsystemRevision::content))
        {
            if body.cable_part(p.reference()).is_some()
                || body
                    .manufacturer_part(p.reference())
                    .is_some_and(|old| old.as_ref() != p)
            {
                return Err(PartError::Conflict(p.reference()));
            }
        }
        Ok(())
    }

    pub(crate) fn check_cable_part_source(&self, p: &CablePart) -> Result<(), PartError> {
        for body in std::iter::once(self).chain(self.definitions().map(SubsystemRevision::content))
        {
            if body.manufacturer_part(p.reference()).is_some()
                || body
                    .cable_part(p.reference())
                    .is_some_and(|old| old.as_ref() != p)
            {
                return Err(PartError::Conflict(p.reference()));
            }
        }
        Ok(())
    }
}

/// Include copied catalogue/state entries in the existing expansion budget.
pub(crate) fn object_count(p: &Project) -> usize {
    p.manufacturer_parts()
        .map(|p| 1 + p.content().terminals.len())
        .sum::<usize>()
        + p.cable_parts()
            .map(|p| {
                let c = p.content();
                1 + c.cores.len()
                    + c.construction.as_ref().map_or(0, |c| {
                        c.pairs.len() + c.screens.iter().map(|s| 1 + s.len()).sum::<usize>()
                    })
            })
            .sum::<usize>()
        + p.device_part_states()
            .map(|(_, s)| {
                1 + s.requirements.terminals.len()
                    + s.assignment.as_ref().map_or(0, |a| a.terminals.len())
            })
            .sum::<usize>()
        + p.cable_part_states()
            .map(|(_, s)| {
                1 + s.requirements.len() + s.assignment.as_ref().map_or(0, |a| a.cores.len())
            })
            .sum::<usize>()
}
