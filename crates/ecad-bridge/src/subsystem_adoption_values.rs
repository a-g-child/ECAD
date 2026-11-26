//! Read-only source differences and affected occurrence compatibility; never persistence DTOs.
use crate::subsystem_adoption_parts::*;
use crate::subsystem_adoption_rows::ChangeRow;
use ecad_domain::*;
use std::fmt::Debug;

fn append<K: Copy + Ord + Debug>(
    rows: &mut Vec<ChangeRow>,
    kind: &str,
    changes: &ObjectChanges<K>,
    label: impl Fn(K) -> String,
    before: impl Fn(K) -> Vec<String>,
    after: impl Fn(K) -> Vec<String>,
) {
    for (operation, ids) in [
        ("Added", &changes.added),
        ("Removed", &changes.removed),
        ("Modified", &changes.modified),
    ] {
        for id in ids {
            rows.push(ChangeRow {
                kind: kind.into(),
                id: label(*id),
                operation: operation.into(),
                before: if operation == "Added" {
                    vec![]
                } else {
                    before(*id)
                },
                after: if operation == "Removed" {
                    vec![]
                } else {
                    after(*id)
                },
            });
        }
    }
}
pub(crate) fn changes(before: &SubsystemRevision, after: &SubsystemRevision) -> Vec<ChangeRow> {
    let c = RevisionChanges::between(before, after);
    let a = before.content();
    let b = after.content();
    let mut rows = vec![];
    append(
        &mut rows,
        "Device part declaration",
        &c.manufacturer_parts,
        reference,
        |id| device_source(a.manufacturer_part(id).expect("source")),
        |id| device_source(b.manufacturer_part(id).expect("source")),
    );
    append(
        &mut rows,
        "Cable part declaration",
        &c.cable_parts,
        reference,
        |id| cable_source(a.cable_part(id).expect("source")),
        |id| cable_source(b.cable_part(id).expect("source")),
    );
    append(
        &mut rows,
        "Device requirements and mapping",
        &c.device_part_states,
        |id| id.to_string(),
        |id| device_state(a.device_part_state(id).expect("state")),
        |id| device_state(b.device_part_state(id).expect("state")),
    );
    append(
        &mut rows,
        "Cable requirements and mapping",
        &c.cable_part_states,
        |id| id.to_string(),
        |id| cable_state(a.cable_part_state(id).expect("state")),
        |id| cable_state(b.cable_part_state(id).expect("state")),
    );
    append(
        &mut rows,
        "Subsystem",
        &c.subsystems,
        |id| id.to_string(),
        |id| subsystem(a, id),
        |id| subsystem(b, id),
    );
    append(
        &mut rows,
        "Device",
        &c.devices,
        |id| id.to_string(),
        |id| device(a, id),
        |id| device(b, id),
    );
    append(
        &mut rows,
        "Terminal",
        &c.terminals,
        |id| id.to_string(),
        |id| terminal(a, id),
        |id| terminal(b, id),
    );
    append(
        &mut rows,
        "Interface",
        &c.ports,
        |id| id.to_string(),
        |id| port(a, id),
        |id| port(b, id),
    );
    append(
        &mut rows,
        "Conductor",
        &c.conductors,
        |id| id.to_string(),
        |id| conductor(a, id),
        |id| conductor(b, id),
    );
    append(
        &mut rows,
        "Cable",
        &c.cables,
        |id| id.to_string(),
        |id| cable(a, id),
        |id| cable(b, id),
    );
    append(
        &mut rows,
        "Installed bridge",
        &c.terminal_bridges,
        |id| id.to_string(),
        |id| bridge(a, id),
        |id| bridge(b, id),
    );
    rows
}
fn subsystem(p: &Project, id: SubsystemId) -> Vec<String> {
    let s = p.subsystem(id).expect("source");
    vec![
        s.name().into(),
        format!(
            "Parent: {}",
            s.parent()
                .map(|p| p.to_string())
                .unwrap_or_else(|| "Root".into())
        ),
    ]
}
fn device(p: &Project, id: DeviceId) -> Vec<String> {
    let d = p.device(id).expect("source");
    let mut rows = vec![format!(
        "{} · {:?} · scope {}",
        d.designation(),
        d.kind(),
        d.subsystem().expect("source scope")
    )];
    for t in d.terminals() {
        rows.push(format!("Terminal {} · {}", t.number(), t.id()));
    }
    for l in d.internal_links() {
        rows.push(format!(
            "Internal link {}: {}",
            l.id(),
            l.terminals()
                .map(|t| t.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    rows
}
fn terminal(p: &Project, id: TerminalId) -> Vec<String> {
    let d = p
        .device(p.terminal_owner(id).expect("owner"))
        .expect("device");
    let t = d.terminals().find(|t| t.id() == id).expect("terminal");
    vec![format!(
        "{}:{} · owner {}",
        d.designation(),
        t.number(),
        d.id()
    )]
}
fn port(p: &Project, id: InterfacePortId) -> Vec<String> {
    let v = p.port(id).expect("source");
    vec![format!(
        "{} · scope {} · terminal {}",
        v.name(),
        v.subsystem(),
        v.terminal()
    )]
}
fn conductor(p: &Project, id: ConductorId) -> Vec<String> {
    let v = p.conductor(id).expect("source");
    let f = v.physical();
    vec![
        format!(
            "A: {} → B: {}",
            v.endpoint(End::A)
                .map(|t| t.to_string())
                .unwrap_or_else(|| "Free".into()),
            v.endpoint(End::B)
                .map(|t| t.to_string())
                .unwrap_or_else(|| "Free".into())
        ),
        format!(
            "Mark: {} · colours: {} · area: {} mm²",
            f.core_mark
                .as_ref()
                .map(|s| s.as_str())
                .unwrap_or("unknown"),
            f.colours
                .as_ref()
                .map(|c| c.descriptions().join(" / "))
                .unwrap_or_else(|| "unknown".into()),
            f.nominal_area
                .map(|a| a.format_mm2())
                .unwrap_or_else(|| "unknown".into())
        ),
    ]
}
fn cable(p: &Project, id: CableId) -> Vec<String> {
    let v = p.cable(id).expect("source");
    let mut rows = vec![
        format!(
            "{} · A {:?} → B {:?}",
            v.designation(),
            v.endpoint(End::A),
            v.endpoint(End::B)
        ),
        format!(
            "Actual members: {}",
            v.conductors()
                .map(|c| c.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    ];
    for pair in v.structure().pairs() {
        rows.push(format!(
            "Pair {}: {} ↔ {}",
            pair.id(),
            pair.cores()[0],
            pair.cores()[1]
        ));
    }
    for screen in v.structure().shields() {
        rows.push(format!(
            "Screen {}: {}",
            screen.id(),
            screen
                .cores()
                .map(|id| id.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    for bond in v.structure().bonds() {
        rows.push(format!(
            "Bond {} · screen {} · end {:?} · terminal {}",
            bond.id(),
            bond.shield(),
            bond.end(),
            bond.terminal()
        ));
    }
    rows
}
fn bridge(p: &Project, id: TerminalBridgeId) -> Vec<String> {
    let v = p.terminal_bridge(id).expect("source");
    vec![format!(
        "Scope {} · terminals {}",
        v.subsystem()
            .map(|id| id.to_string())
            .unwrap_or_else(|| "Project".into()),
        v.terminals()
            .map(|id| id.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    )]
}
