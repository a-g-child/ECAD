//! Independent bridge mappings, exposure policy, adoption and rollback with exact ancestry.
use super::*;
use std::sync::Arc;
fn source(n: u128) -> DefinitionRef {
    DefinitionRef::new(
        DefinitionId::new(1).unwrap(),
        DefinitionRevisionId::new(n).unwrap(),
    )
}
fn revision(n: u128) -> Arc<SubsystemRevision> {
    let root = SubsystemId::new(10).unwrap();
    let mut p = Project::new(ProjectId::new(2).unwrap());
    p.insert_subsystem(Subsystem::new(root, "Module", None).unwrap())
        .unwrap();
    for id in 1..=3 {
        p.insert_device(
            Device::new(
                d(id),
                format!("D{id}"),
                [Terminal::new(t(id), "1").unwrap()],
            )
            .unwrap()
            .in_subsystem(root),
        )
        .unwrap();
    }
    for id in (1..=2).filter(|id| n != 3 || *id != 1) {
        p.insert_port(
            InterfacePort::new(
                InterfacePortId::new(id).unwrap(),
                root,
                format!("P{id}"),
                t(id),
            )
            .unwrap(),
        )
        .unwrap();
    }
    p.insert_terminal_bridge(
        TerminalBridge::new(
            b(1),
            Some(root),
            if n == 1 {
                vec![t(1), t(3)]
            } else {
                vec![t(2), t(3)]
            },
        )
        .unwrap(),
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
    let root = ids.subsystems[&SubsystemId::new(10).unwrap()];
    let commands = instance_commands(
        s.project(),
        source(1),
        ids,
        None,
        "Placed",
        InstanceLimits::default(),
    )
    .unwrap();
    s.execute_batch(s.revision(), commands).unwrap();
    s.project().instance(root).unwrap().clone()
}
#[test]
fn source_bridges_get_independent_ids_and_only_selected_occurrences_adopt() {
    let mut p = Project::new(ProjectId::new(1).unwrap());
    p.insert_definition(revision(1)).unwrap();
    p.insert_definition(revision(2)).unwrap();
    let mut s = Session::new(p);
    let a = place(&mut s);
    let z = place(&mut s);
    let ba = a.ids().terminal_bridges[&b(1)];
    let bz = z.ids().terminal_bridges[&b(1)];
    assert_ne!(ba, bz);
    let before = s.project().clone();
    assert!(
        s.execute(s.revision(), Command::RemoveTerminalBridge(ba))
            .is_err()
    );
    assert_eq!(s.project(), &before);
    let ids = RandomIds::instance_ids(
        s.project().definition(source(2)).unwrap(),
        InstanceLimits::default(),
    )
    .unwrap();
    let plan = adoption_plan(
        s.project(),
        a.root(),
        source(2),
        ids,
        InstanceLimits::default(),
    )
    .unwrap();
    assert!(plan.changes.terminal_bridges.modified.contains(&b(1)));
    s.execute(s.revision(), plan.command).unwrap();
    assert_eq!(
        s.project()
            .terminal_bridge(ba)
            .unwrap()
            .terminals()
            .collect::<Vec<_>>(),
        [a.ids().terminals[&t(2)], a.ids().terminals[&t(3)]]
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
    );
    assert_eq!(s.project().instance(z.root()), Some(&z));
    assert_eq!(s.project().terminal_bridge(bz), before.terminal_bridge(bz));
    assert_eq!(
        decode_project(&encode_project(s.project()).unwrap()).unwrap(),
        *s.project()
    );
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
    assert!(
        s.execute_batch(
            s.revision(),
            vec![
                Command::DetachInstance(a.root()),
                Command::RemoveTerminalBridge(ba),
                Command::RemoveDevice(d(999))
            ]
        )
        .is_err()
    );
    assert_eq!(s.project(), &before);
    s.execute_batch(
        s.revision(),
        vec![
            Command::DetachInstance(a.root()),
            Command::RemoveTerminalBridge(ba),
        ],
    )
    .unwrap();
    assert!(s.project().local_origin(a.root()).is_some());
    assert_eq!(
        decode_project(&encode_project(s.project()).unwrap()).unwrap(),
        *s.project()
    );
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
}
#[test]
fn local_bridges_only_use_exposed_pinned_terminals_and_rebinding_rechecks_private_uses() {
    let mut p = Project::new(ProjectId::new(1).unwrap());
    p.insert_definition(revision(1)).unwrap();
    let mut s = Session::new(p);
    let a = place(&mut s);
    let external = TerminalBridge::new(
        b(100),
        Some(a.root()),
        [a.ids().terminals[&t(1)], a.ids().terminals[&t(2)]],
    )
    .unwrap();
    s.execute(s.revision(), Command::InsertTerminalBridge(external))
        .unwrap();
    s.execute(s.revision(), Command::InsertDefinition(revision(3)))
        .unwrap();
    let before_adoption = s.project().clone();
    let ids = RandomIds::instance_ids(
        s.project().definition(source(3)).unwrap(),
        InstanceLimits::default(),
    )
    .unwrap();
    assert!(
        adoption_plan(
            s.project(),
            a.root(),
            source(3),
            ids,
            InstanceLimits::default()
        )
        .is_err()
    );
    assert_eq!(s.project(), &before_adoption);
    let private = TerminalBridge::new(
        b(101),
        Some(a.root()),
        [a.ids().terminals[&t(1)], a.ids().terminals[&t(3)]],
    )
    .unwrap();
    assert!(
        s.execute(s.revision(), Command::InsertTerminalBridge(private.clone()))
            .is_err()
    );
    s.project().validate().unwrap();
    assert_eq!(
        decode_project(&encode_project(s.project()).unwrap()).unwrap(),
        *s.project()
    );
    s.execute(s.revision(), Command::DetachInstance(a.root()))
        .unwrap();
    s.execute(s.revision(), Command::InsertTerminalBridge(private))
        .unwrap();
    let before = s.project().clone();
    assert!(
        s.execute(s.revision(), Command::BindInstance(a.clone()))
            .is_err()
    );
    assert_eq!(s.project(), &before);
    s.undo(s.revision()).unwrap();
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project().instance(a.root()), Some(&a));
}
#[test]
fn library_v5_body_v7_and_bridge_mappings_are_strict_and_old_bodies_stay_canonical() {
    let mut lib = SubsystemLibrary::default();
    lib.publish(revision(1)).unwrap();
    let text = encode_library(&lib).unwrap();
    let raw: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(raw["schema_version"], 5);
    assert_eq!(raw["revisions"][0]["body"]["schema_version"], 7);
    assert_eq!(
        encode_library(&decode_library(&text).unwrap()).unwrap(),
        text
    );
    for version in [1, 2, 3, 4, 8] {
        let mut bad = raw.clone();
        bad["schema_version"] = json!(version);
        assert!(decode_library(&bad.to_string()).is_err());
    }
    let mut p = Project::new(ProjectId::new(1).unwrap());
    p.insert_definition(revision(1)).unwrap();
    let mut s = Session::new(p);
    place(&mut s);
    let raw: Value = serde_json::from_str(&encode_project(s.project()).unwrap()).unwrap();
    let mut bad = raw.clone();
    bad["instances"][0]["ids"]["terminal_bridges"] = json!([]);
    assert!(decode_project(&bad.to_string()).is_err());
    let mut bad = raw.clone();
    let pair = bad["instances"][0]["ids"]["terminal_bridges"][0].clone();
    bad["instances"][0]["ids"]["terminal_bridges"]
        .as_array_mut()
        .unwrap()
        .push(pair);
    assert!(decode_project(&bad.to_string()).is_err());
    let mut bad = raw;
    bad["schema_version"] = json!(24);
    assert!(decode_project(&bad.to_string()).is_err());
    let source = revision(1);
    let mut old = source.content().clone();
    old.remove_terminal_bridge(b(1)).unwrap();
    let old = Arc::new(SubsystemRevision::new(source.source(), source.root(), old).unwrap());
    let mut lib = SubsystemLibrary::default();
    lib.publish(old).unwrap();
    let text = encode_library(&lib).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&text).unwrap()["schema_version"],
        1
    );
    assert_eq!(
        encode_library(&decode_library(&text).unwrap()).unwrap(),
        text
    );
}
