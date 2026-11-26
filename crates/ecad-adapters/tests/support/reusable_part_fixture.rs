//! Two independently identified occurrences with asymmetric maps and real spare cores.
#[allow(dead_code)]
#[path = "cable_part_fixture.rs"]
pub mod cable;
#[allow(dead_code)]
#[path = "manufacturer_part_fixture.rs"]
pub mod device;
use ecad_adapters::RandomIds;
use ecad_app::{Session, instance_commands};
use ecad_domain::*;
use std::sync::Arc;

pub fn root() -> SubsystemId {
    SubsystemId::new(10).unwrap()
}
pub fn source(n: u128) -> DefinitionRef {
    DefinitionRef::new(
        DefinitionId::new(1).unwrap(),
        DefinitionRevisionId::new(n).unwrap(),
    )
}
pub fn body(n: u128, selected: bool) -> Project {
    let original = cable::project();
    let mut p = Project::new(ProjectId::new(10).unwrap());
    p.insert_subsystem(Subsystem::new(root(), "Assembly", None).unwrap())
        .unwrap();
    for d in original.devices() {
        p.insert_device(d.clone().in_subsystem(root())).unwrap();
    }
    for c in original.conductors() {
        p.insert_conductor(c.clone()).unwrap();
    }
    for c in original.cables() {
        p.insert_cable(c.clone()).unwrap();
    }
    if !selected {
        return p;
    }
    let mut dc = device::part().content().clone();
    dc.reference.revision = ManufacturerPartRevisionId::new(n).unwrap();
    dc.description = format!("Device declaration {n}");
    dc.terminals.push(PartTerminal {
        id: device::contact(104),
        designation: "Spare".into(),
        roles: [TerminalRole::Signal].into(),
        max_voltage_mv: None,
        max_current_ma: None,
    });
    let dr = dc.reference;
    p.insert_manufacturer_part(Arc::new(ManufacturerPart::new(dc).unwrap()))
        .unwrap();
    let mut ds = device::state();
    ds.requirements.terminals = (11..=13)
        .map(|id| {
            (
                cable::terminal(id),
                TerminalRequirement {
                    role: Some(TerminalRole::Signal),
                    voltage_mv: Some(24000),
                    current_ma: Some(if n == 1 { 1000 } else { 500 }),
                },
            )
        })
        .collect();
    ds.assignment.as_mut().unwrap().part = dr;
    ds.assignment.as_mut().unwrap().terminals = [
        (101, Some(12)),
        (102, Some(11)),
        (103, Some(13)),
        (104, None),
    ]
    .into_iter()
    .map(|(a, b)| (device::contact(a), b.map(cable::terminal)))
    .collect();
    p.set_device_part_state(DeviceId::new(1).unwrap(), ds)
        .unwrap();
    let mut cc = cable::part().content().clone();
    cc.reference.revision = ManufacturerPartRevisionId::new(n).unwrap();
    cc.description = format!("Cable declaration {n}");
    let cr = cc.reference;
    p.insert_cable_part(Arc::new(CablePart::new(cc).unwrap()))
        .unwrap();
    let mut cs = cable::state();
    cs.assignment.as_mut().unwrap().part = cr;
    p.set_cable_part_state(cable::cable(1), cs).unwrap();
    p
}
pub fn revision(n: u128, selected: bool) -> Arc<SubsystemRevision> {
    Arc::new(SubsystemRevision::new(source(n), root(), body(n, selected)).unwrap())
}
pub fn place(s: &mut Session, r: DefinitionRef, name: &str) -> InstanceBinding {
    let ids = RandomIds::instance_ids(
        s.project().definition(r).unwrap(),
        InstanceLimits::default(),
    )
    .unwrap();
    let placed = ids.subsystems[&root()];
    let commands =
        instance_commands(s.project(), r, ids, None, name, InstanceLimits::default()).unwrap();
    s.execute_batch(s.revision(), commands).unwrap();
    s.project().instance(placed).unwrap().clone()
}
pub fn setup() -> (Session, InstanceBinding, InstanceBinding) {
    let mut p = Project::new(ProjectId::new(99).unwrap());
    p.insert_definition(revision(1, true)).unwrap();
    p.insert_definition(revision(2, true)).unwrap();
    p.insert_definition(revision(3, false)).unwrap();
    let mut s = Session::new(p);
    let a = place(&mut s, source(1), "Left");
    let b = place(&mut s, source(1), "Right");
    (s, a, b)
}
pub fn plan(s: &Session, b: &InstanceBinding, n: u128) -> ecad_app::AdoptionPlan {
    let ids = RandomIds::instance_ids(
        s.project().definition(source(n)).unwrap(),
        InstanceLimits::default(),
    )
    .unwrap();
    ecad_app::adoption_plan(
        s.project(),
        b.root(),
        source(n),
        ids,
        InstanceLimits::default(),
    )
    .unwrap()
}
