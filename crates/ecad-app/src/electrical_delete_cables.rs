//! Retain surviving cable construction while removing actual deleted cores and bonds.
use crate::Command;
use ecad_domain::*;
use std::collections::{BTreeMap, BTreeSet};
pub(super) fn commands(
    project: &Project,
    removed: &BTreeSet<CableId>,
    wires: &BTreeSet<ConductorId>,
    terminals: &BTreeSet<TerminalId>,
) -> Result<Vec<Command>, ModelError> {
    let mut commands = Vec::new();
    let mut replacements = BTreeMap::new();
    let mut states = Vec::new();
    for cable in project.cables() {
        let id = cable.id();
        let changed_cores = cable.conductors().any(|c| wires.contains(&c));
        let changed_bonds = cable
            .structure()
            .bonds()
            .any(|b| terminals.contains(&b.terminal()));
        if !removed.contains(&id) && !changed_cores && !changed_bonds {
            continue;
        }
        if (removed.contains(&id) || changed_cores) && project.cable_part_state(id).is_some() {
            commands.push(Command::CablePartState {
                cable: id,
                state: Default::default(),
            });
        }
        if removed.contains(&id) {
            replacements.insert(id, None);
            continue;
        }
        let pairs = cable
            .structure()
            .pairs()
            .filter(|p| !p.cores().iter().any(|c| wires.contains(c)))
            .cloned();
        let mut shields = Vec::new();
        for shield in cable.structure().shields() {
            let cores: Vec<_> = shield.cores().filter(|c| !wires.contains(c)).collect();
            if !cores.is_empty() {
                shields.push(CableShield::new(shield.id(), cores)?);
            }
        }
        let bonds = cable
            .structure()
            .bonds()
            .filter(|b| {
                !terminals.contains(&b.terminal()) && shields.iter().any(|s| s.id() == b.shield())
            })
            .cloned();
        let structure = CableStructure::new(pairs, shields.clone(), bonds)?;
        let next = Cable::new(
            id,
            cable.designation(),
            cable.endpoint(End::A),
            cable.endpoint(End::B),
            cable.conductors().filter(|c| !wires.contains(c)),
        )?
        .with_class(cable.class().into())?
        .with_connectors([End::A, End::B].map(|e| cable.connector(e)))
        .with_structure(structure)?;
        replacements.insert(id, Some(next));
        if changed_cores && let Some(previous) = project.cable_part_state(id) {
            let mut state = previous.clone();
            state.requirements.retain(|id, _| !wires.contains(id));
            // A declared complete bijection/construction cannot describe removed physical cores/bonds.
            state.assignment = None;
            states.push(Command::CablePartState { cable: id, state });
        }
    }
    if !replacements.is_empty() {
        commands.push(Command::ReplaceCables(replacements));
    }
    commands.extend(states);
    Ok(commands)
}
