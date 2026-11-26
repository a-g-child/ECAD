//! Source cable-local identities are scoped by independent mapped cable occurrences.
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
    let mut p = fixture();
    p.set_wire_number(c(3), None).unwrap();
    p.insert_subsystem(Subsystem::new(root, "Module", None).unwrap())
        .unwrap();
    for id in 1..=3 {
        p.set_device_subsystem(d(id), Some(root)).unwrap();
    }
    for terminal in [11, 21] {
        if n == 3 && terminal == 11 {
            continue;
        }
        p.insert_port(
            InterfacePort::new(
                InterfacePortId::new(terminal).unwrap(),
                root,
                format!("P{terminal}"),
                t(terminal),
            )
            .unwrap(),
        )
        .unwrap();
    }
    let body = if n == 1 {
        structure()
    } else {
        CableStructure::new(
            [pair(1, 1, 3)],
            [shield(1, &[1, 3]), shield(2, &[2, 3])],
            [bond(1, 1, End::A, 11), bond(2, 1, End::B, 22)],
        )
        .unwrap()
    };
    p.set_cable_structure(cable(1), body).unwrap();
    Arc::new(SubsystemRevision::new(source(n), root, p).unwrap())
}
fn place(s: &mut Session) -> InstanceBinding {
    let ids = RandomIds::instance_ids(
        s.project().definition(source(1)).unwrap(),
        InstanceLimits::default(),
    )
    .unwrap();
    let root = ids.subsystems[&SubsystemId::new(10).unwrap()];
    let cmds = instance_commands(
        s.project(),
        source(1),
        ids,
        None,
        "Placed",
        InstanceLimits::default(),
    )
    .unwrap();
    s.execute_batch(s.revision(), cmds).unwrap();
    s.project().instance(root).unwrap().clone()
}
#[test]
fn repeated_occurrences_are_independent_and_adoption_make_local_and_rollback_are_exact() {
    let mut p = Project::new(ProjectId::new(1).unwrap());
    p.insert_definition(revision(1)).unwrap();
    p.insert_definition(revision(2)).unwrap();
    let mut s = Session::new(p);
    let a = place(&mut s);
    let z = place(&mut s);
    let ca = a.ids().cables[&cable(1)];
    let cz = z.ids().cables[&cable(1)];
    assert_ne!(ca, cz);
    let before = s.project().clone();
    assert!(
        s.execute(
            s.revision(),
            Command::SetCableStructure {
                cable: ca,
                structure: Default::default()
            }
        )
        .is_err()
    );
    assert_eq!(s.project(), &before);
    let report = ContinuityReport::from_session(&s);
    assert!(!report.connected(
        ContinuityNode::ScreenPort {
            cable: ca,
            shield: ShieldId::new(1).unwrap(),
            end: End::A
        },
        ContinuityNode::ScreenPort {
            cable: cz,
            shield: ShieldId::new(1).unwrap(),
            end: End::A
        }
    ));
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
    assert!(plan.changes.cables.modified.contains(&cable(1)));
    s.execute(s.revision(), plan.command).unwrap();
    let actual = s.project().cable(ca).unwrap().structure();
    assert_eq!(actual.pairs().next().unwrap().id(), PairId::new(1).unwrap());
    assert_eq!(
        actual
            .bonds()
            .find(|b| b.end() == End::B)
            .unwrap()
            .terminal(),
        a.ids().terminals[&t(22)]
    );
    assert_eq!(s.project().cable(cz), before.cable(cz));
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
                Command::SetCableStructure {
                    cable: ca,
                    structure: Default::default()
                },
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
            Command::SetCableStructure {
                cable: ca,
                structure: Default::default(),
            },
        ],
    )
    .unwrap();
    assert!(s.project().local_origin(a.root()).is_some());
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
}
#[test]
fn external_bonds_use_exposed_terminals_and_adoption_cannot_hide_them() {
    let mut p = Project::new(ProjectId::new(1).unwrap());
    p.insert_definition(revision(1)).unwrap();
    p.insert_definition(revision(3)).unwrap();
    let mut s = Session::new(p);
    let a = place(&mut s);
    s.execute(
        s.revision(),
        Command::InsertConductor(Conductor::new(c(100), None, None)),
    )
    .unwrap();
    s.execute(
        s.revision(),
        Command::InsertCable(
            Cable::new(
                cable(100),
                "External",
                CableEndpoint::Subsystem(a.root()),
                CableEndpoint::Subsystem(a.root()),
                [c(100)],
            )
            .unwrap(),
        ),
    )
    .unwrap();
    let external = |terminal| {
        CableStructure::new(
            [],
            [shield(100, &[100])],
            [ScreenBond::new(
                ScreenBondId::new(100).unwrap(),
                ShieldId::new(100).unwrap(),
                End::A,
                terminal,
            )],
        )
        .unwrap()
    };
    s.execute(
        s.revision(),
        Command::SetCableStructure {
            cable: cable(100),
            structure: external(a.ids().terminals[&t(11)]),
        },
    )
    .unwrap();
    let before = s.project().clone();
    assert!(
        s.execute(
            s.revision(),
            Command::SetCableStructure {
                cable: cable(100),
                structure: external(a.ids().terminals[&t(12)])
            }
        )
        .is_err()
    );
    assert_eq!(s.project(), &before);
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
    assert_eq!(s.project(), &before);
    // Rebinding must recheck a local bond even after it was legal in a detached occurrence.
    s.execute(s.revision(), Command::DetachInstance(a.root()))
        .unwrap();
    let port = InterfacePort::new(
        InterfacePortId::new(1000).unwrap(),
        a.root(),
        "Private exposed locally",
        a.ids().terminals[&t(12)],
    )
    .unwrap();
    s.execute(s.revision(), Command::InsertPort(port)).unwrap();
    s.execute(
        s.revision(),
        Command::SetCableStructure {
            cable: cable(100),
            structure: external(a.ids().terminals[&t(12)]),
        },
    )
    .unwrap();
    assert!(s.execute(s.revision(), Command::BindInstance(a)).is_err());
}
#[test]
fn body_v8_library_v6_are_strict_immutable_and_old_content_keeps_its_envelope() {
    let mut lib = SubsystemLibrary::default();
    lib.publish(revision(1)).unwrap();
    let text = encode_library(&lib).unwrap();
    let raw: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(raw["schema_version"], 6);
    assert_eq!(raw["revisions"][0]["body"]["schema_version"], 8);
    assert_eq!(
        encode_library(&decode_library(&text).unwrap()).unwrap(),
        text
    );
    for version in [1, 2, 3, 4, 5, 8] {
        let mut bad = raw.clone();
        bad["schema_version"] = json!(version);
        assert!(decode_library(&bad.to_string()).is_err());
    }
    let mut bad = raw.clone();
    bad["revisions"][0]["body"]["schema_version"] = json!(10);
    assert!(decode_library(&bad.to_string()).is_err());
    let r = revision(1);
    let mut old = r.content().clone();
    old.set_cable_structure(cable(1), Default::default())
        .unwrap();
    let mut lib = SubsystemLibrary::default();
    lib.publish(Arc::new(
        SubsystemRevision::new(r.source(), r.root(), old).unwrap(),
    ))
    .unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&encode_library(&lib).unwrap()).unwrap()["schema_version"],
        1
    );
}
