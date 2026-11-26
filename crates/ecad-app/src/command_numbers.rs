//! Localized occurrence-number and introduced-catalogue history across revision adoption.
use super::Command;
use ecad_domain::{ConductorId, InstanceBinding, ModelError, Project};
use std::collections::BTreeMap;

pub(super) fn adopt(
    project: &mut Project,
    expected: &InstanceBinding,
    target: &InstanceBinding,
    restore: Option<&BTreeMap<ConductorId, String>>,
    remove: (
        &[ecad_domain::ManufacturerPartRef],
        &[ecad_domain::ManufacturerPartRef],
    ),
) -> Result<Command, ModelError> {
    let numbers = expected
        .ids()
        .conductors
        .values()
        .filter_map(|id| {
            project
                .wire_number(*id)
                .map(|value| (*id, value.to_owned()))
        })
        .collect();
    let mut candidate = project.clone();
    candidate.adopt_instance(expected, target)?;
    let remove_parts = candidate
        .manufacturer_parts()
        .filter(|p| project.manufacturer_part(p.reference()).is_none())
        .map(|p| p.reference())
        .collect();
    let remove_cable_parts = candidate
        .cable_parts()
        .filter(|p| project.cable_part(p.reference()).is_none())
        .map(|p| p.reference())
        .collect();
    for r in remove.0 {
        candidate.remove_manufacturer_part(*r)?;
    }
    for r in remove.1 {
        candidate.remove_cable_part(*r)?;
    }
    if let Some(restore) = restore {
        // Clear the target occurrence first, then restore its complete observed map.
        // This permits exact restoration without sequential duplicate collisions.
        for id in target.ids().conductors.values() {
            candidate.set_wire_number(*id, None)?;
        }
        for (id, number) in restore {
            candidate.set_wire_number(*id, Some(number.clone()))?;
        }
    }
    candidate.validate()?;
    *project = candidate;
    Ok(Command::RestoreNumberedAdoption {
        expected: target.clone(),
        target: expected.clone(),
        numbers,
        remove_parts,
        remove_cable_parts,
    })
}
