//! Project-owned labels target exact pinned occurrences and block invalid source adoption.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use std::sync::Arc;
#[path = "support/connection_label_fixture.rs"]
mod fixture;
use fixture::*;
fn source(n: u128) -> DefinitionRef {
    DefinitionRef::new(
        DefinitionId::new(1).unwrap(),
        DefinitionRevisionId::new(n).unwrap(),
    )
}
fn revision(n: u128, count: u128) -> Arc<SubsystemRevision> {
    let root = SubsystemId::new(1).unwrap();
    let mut p = Project::new(ProjectId::new(5).unwrap());
    p.insert_subsystem(Subsystem::new(root, "Connector module", None).unwrap())
        .unwrap();
    p.insert_device(
        Device::new(
            DeviceId::new(1).unwrap(),
            format!("-X{n}"),
            (1..=count).map(|n| Terminal::new(terminal(n), n.to_string()).unwrap()),
        )
        .unwrap()
        .in_subsystem(root),
    )
    .unwrap();
    Arc::new(SubsystemRevision::new(source(n), root, p).unwrap())
}
fn place(s: &mut Session) -> InstanceBinding {
    let ids = RandomIds::instance_ids(
        s.project().definition(source(1)).unwrap(),
        InstanceLimits::default(),
    )
    .unwrap();
    let root = ids.subsystems[&SubsystemId::new(1).unwrap()];
    let cmds = instance_commands(
        s.project(),
        source(1),
        ids,
        None,
        "Module",
        InstanceLimits::default(),
    )
    .unwrap();
    s.execute_batch(s.revision(), cmds).unwrap();
    s.project().instance(root).unwrap().clone()
}
#[test]
fn repeated_occurrences_map_by_identity_and_adoption_cannot_remove_mapped_terminals() {
    let mut base = fixture();
    base.remove_connection_label(label_id()).unwrap();
    for n in 1..=3 {
        base.remove_conductor(ConductorId::new(n).unwrap()).unwrap();
    }
    base.remove_device(DeviceId::new(1).unwrap()).unwrap();
    base.remove_device(DeviceId::new(2).unwrap()).unwrap();
    for (n, count) in [(1, 7), (2, 7), (3, 6)] {
        base.insert_definition(revision(n, count)).unwrap();
    }
    let mut s = Session::new(base);
    let a = place(&mut s);
    let b = place(&mut s);
    let mut p = s.project().clone();
    let mut l = label();
    l.device = a.ids().devices[&DeviceId::new(1).unwrap()];
    l.mapping = (1..=7)
        .map(|n| (contact(n), Some(a.ids().terminals[&terminal(n)])))
        .collect();
    p.upsert_connection_label(l.clone()).unwrap();
    let before = p.clone();
    l.mapping
        .insert(contact(1), Some(b.ids().terminals[&terminal(1)]));
    assert!(p.upsert_connection_label(l).is_err());
    assert_eq!(p, before);
    // Retain exact surviving local-to-placed correspondence, including removed maps only when present.
    let next = InstanceBinding::new(a.root(), source(2), a.ids().clone());
    p.adopt_instance(&a, &next).unwrap();
    assert_eq!(
        p.connection_label(label_id()).unwrap(),
        before.connection_label(label_id()).unwrap()
    );
    assert_eq!(p.instance(b.root()), Some(&b));
    let mut ids = a.ids().clone();
    ids.terminals.remove(&terminal(7));
    let remove = InstanceBinding::new(a.root(), source(3), ids);
    let before = p.clone();
    assert!(p.adopt_instance(&next, &remove).is_err());
    assert_eq!(p, before);
    let report = ConnectionLabelReport::from_session(&Session::new(p), label_id()).unwrap();
    assert_eq!(report.device.designation, "-X2");
    assert_eq!(report.contacts.len(), 7);
}
