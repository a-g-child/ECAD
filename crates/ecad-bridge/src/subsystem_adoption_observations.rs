//! Affected real identities, compatibility and retained/removed occurrence wire numbers.
use crate::{BridgeError, subsystem_adoption_parts::*};
use ecad_domain::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Display,
};

fn mapping<K: Copy + Ord + Display>(
    rows: &mut Vec<String>,
    kind: &str,
    a: &BTreeMap<K, K>,
    b: &BTreeMap<K, K>,
) {
    let mut retained = 0;
    for (local, placed) in b {
        if a.get(local) == Some(placed) {
            retained += 1;
        } else {
            rows.push(format!(
                "Added {kind} identity: source {local} → occurrence {placed}"
            ));
        }
    }
    for (local, placed) in a {
        if !b.contains_key(local) {
            rows.push(format!(
                "Removed {kind} identity: source {local} → occurrence {placed}"
            ));
        }
    }
    rows.push(format!("{kind}: {retained} surviving identities retained"));
}
pub(crate) fn observations(
    before: &Project,
    after: &Project,
    root: SubsystemId,
) -> Result<Vec<String>, BridgeError> {
    let old = before.instance(root).expect("reviewed pin");
    let new = after.instance(root).expect("candidate pin");
    let a = old.ids();
    let b = new.ids();
    let mut rows = vec![
        "Compatibility covers modeled declarations only. Accepted unknowns stay unverified.".into(),
    ];
    mapping(&mut rows, "Subsystem", &a.subsystems, &b.subsystems);
    mapping(&mut rows, "Device", &a.devices, &b.devices);
    mapping(&mut rows, "Terminal", &a.terminals, &b.terminals);
    mapping(&mut rows, "Interface", &a.ports, &b.ports);
    mapping(&mut rows, "Conductor", &a.conductors, &b.conductors);
    mapping(&mut rows, "Cable", &a.cables, &b.cables);
    mapping(
        &mut rows,
        "Installed bridge",
        &a.terminal_bridges,
        &b.terminal_bridges,
    );
    for (p, binding, side) in [(before, old, "Before"), (after, new, "After")] {
        for id in binding.ids().devices.values() {
            rows.push(format!(
                "{side} device {} · {id}",
                p.device(*id).expect("device").designation()
            ));
            if let Some(s) = p.device_part_state(*id) {
                rows.extend(device_state(s));
                let findings = p.part_findings(*id, s).map_err(error)?;
                rows.push(status(s.assignment.is_some(), findings.is_empty()).into());
                for f in findings {
                    let f = crate::manufacturer_part_values::finding(f);
                    rows.push(format!(
                        "{} · terminal {} · contact {}",
                        f.message,
                        f.terminal.as_deref().unwrap_or("—"),
                        f.part_terminal.as_deref().unwrap_or("—")
                    ));
                }
            } else {
                rows.push("Unassigned · no independent requirements".into());
            }
        }
        for id in binding.ids().cables.values() {
            let cable = p.cable(*id).expect("cable");
            rows.push(format!(
                "{side} cable {} · {id} · {} actual cores",
                cable.designation(),
                cable.conductors().len()
            ));
            if let Some(s) = p.cable_part_state(*id) {
                rows.extend(cable_state(s));
                let findings = p.cable_part_findings(*id, s).map_err(error)?;
                rows.push(status(s.assignment.is_some(), findings.is_empty()).into());
                for f in findings {
                    let f = crate::cable_part_values::finding(f);
                    rows.push(format!(
                        "{} · conductor {} · part core {}",
                        f.message,
                        f.conductor.as_deref().unwrap_or("—"),
                        f.part_core.as_deref().unwrap_or("—")
                    ));
                }
            } else {
                rows.push("Unassigned · no independent requirements".into());
            }
        }
    }
    let surviving: BTreeSet<_> = new.ids().conductors.values().collect();
    for id in old.ids().conductors.values() {
        if let Some(number) = before.wire_number(*id) {
            rows.push(format!(
                "Wire number {number} · conductor {id} · {}",
                if surviving.contains(id) {
                    "retained"
                } else {
                    "removed with source conductor; undo restores it"
                }
            ));
        }
    }
    Ok(rows)
}
fn status(assigned: bool, checked: bool) -> &'static str {
    if !assigned {
        "Unassigned"
    } else if checked {
        "Checked declarations"
    } else {
        "Unverified"
    }
}
fn error(e: ModelError) -> BridgeError {
    BridgeError::new("subsystem_adoption", e)
}
