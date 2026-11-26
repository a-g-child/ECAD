//! Classification mapping, pins and cable/boundary validation.
use super::*;
use std::sync::Arc;
fn source(n: u128) -> DefinitionRef {
    DefinitionRef::new(
        DefinitionId::new(10).unwrap(),
        DefinitionRevisionId::new(n).unwrap(),
    )
}
fn revision(n: u128) -> Arc<SubsystemRevision> {
    let root = SubsystemId::new(10).unwrap();
    let mut p = Project::new(ProjectId::new(10).unwrap());
    p.insert_subsystem(Subsystem::new(root, "Assembly", None).unwrap())
        .unwrap();
    p.insert_device(
        connection(if n == 1 {
            DeviceKind::Junction
        } else {
            DeviceKind::Splice
        })
        .in_subsystem(root),
    )
    .unwrap();
    p.insert_conductor(Conductor::new(c(1), None, None))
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
    s.execute_batch(
        s.revision(),
        instance_commands(
            s.project(),
            source(1),
            ids,
            None,
            "Placed",
            InstanceLimits::default(),
        )
        .unwrap(),
    )
    .unwrap();
    s.project().instance(root).unwrap().clone()
}
#[test]
fn classified_source_bodies_adopt_explicitly_and_pins_block_authoring_without_mutation() {
    let mut p = Project::new(ProjectId::new(1).unwrap());
    p.insert_definition(revision(1)).unwrap();
    p.insert_definition(revision(2)).unwrap();
    let mut s = Session::new(p);
    let first = place(&mut s);
    let second = place(&mut s);
    let before = s.project().clone();
    let owner = first.ids().devices[&d(200)];
    assert_eq!(
        s.project().device(owner).unwrap().kind(),
        DeviceKind::Junction
    );
    let new = Device::new(d(201), "New", [Terminal::new(t(201), "1").unwrap()])
        .unwrap()
        .with_kind(DeviceKind::Splice);
    assert!(
        preview_junction(
            &s,
            new.clone(),
            vec![ConductorEnd {
                conductor: first.ids().conductors[&c(1)],
                end: End::A
            }],
            BTreeSet::new()
        )
        .is_err()
    );
    assert!(preview_junction(&s, new.in_subsystem(first.root()), vec![], BTreeSet::new()).is_err());
    assert_eq!(s.project(), &before);
    let target = InstanceBinding::new(first.root(), source(2), first.ids().clone());
    s.execute(
        s.revision(),
        Command::AdoptInstance {
            expected: first.clone(),
            target,
        },
    )
    .unwrap();
    assert_eq!(
        s.project().device(owner).unwrap().kind(),
        DeviceKind::Splice
    );
    assert_eq!(
        s.project()
            .device(second.ids().devices[&d(200)])
            .unwrap()
            .kind(),
        DeviceKind::Junction
    );
    assert_eq!(
        decode_project(&encode_project(s.project()).unwrap()).unwrap(),
        *s.project()
    );
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
    s.execute(s.revision(), Command::DetachInstance(first.root()))
        .unwrap();
    let proposal = preview_junction(
        &s,
        Device::new(d(201), "New", [Terminal::new(t(201), "1").unwrap()])
            .unwrap()
            .with_kind(DeviceKind::Junction)
            .in_subsystem(first.root()),
        vec![ConductorEnd {
            conductor: first.ids().conductors[&c(1)],
            end: End::A,
        }],
        BTreeSet::new(),
    )
    .unwrap();
    assert_eq!(proposal.device().subsystem(), Some(first.root()));
}
#[test]
fn library_v4_body_v6_and_old_envelopes_are_strict_without_rewriting_published_bodies() {
    let mut library = SubsystemLibrary::default();
    library.publish(revision(1)).unwrap();
    let text = encode_library(&library).unwrap();
    let raw: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(raw["schema_version"], 4);
    assert_eq!(raw["revisions"][0]["body"]["schema_version"], 6);
    assert_eq!(
        encode_library(&decode_library(&text).unwrap()).unwrap(),
        text
    );
    for version in [1, 2, 3, 8] {
        let mut bad = raw.clone();
        bad["schema_version"] = json!(version);
        assert!(decode_library(&bad.to_string()).is_err());
    }
    for version in [3, 4, 5, 10] {
        let mut bad = raw.clone();
        bad["revisions"][0]["body"]["schema_version"] = json!(version);
        assert!(decode_library(&bad.to_string()).is_err());
    }
    let mut bad = raw.clone();
    bad["revisions"][0]["body"]["devices"][0]["kind"] = json!(null);
    assert!(decode_library(&bad.to_string()).is_err());
    let mut host = Project::new(ProjectId::new(1).unwrap());
    host.insert_definition(revision(1)).unwrap();
    let mut bad: Value = serde_json::from_str(&encode_project(&host).unwrap()).unwrap();
    bad["schema_version"] = json!(23);
    assert!(decode_project(&bad.to_string()).is_err());
    assert_eq!(encode_library(&library).unwrap(), text);
}
#[test]
fn cable_and_hierarchy_constraints_are_not_bypassed_by_new_connection_classification() {
    let mut p = fixture();
    p.insert_cable(
        Cable::new(
            CableId::new(1).unwrap(),
            "C1",
            CableEndpoint::Device(d(1)),
            CableEndpoint::Device(d(1)),
            [c(3)],
        )
        .unwrap(),
    )
    .unwrap();
    let s = Session::new(p);
    assert!(
        preview_junction(
            &s,
            connection(DeviceKind::Junction),
            vec![end(3, End::A)],
            BTreeSet::new()
        )
        .is_err()
    );
    let mut p = fixture();
    let scope = SubsystemId::new(5).unwrap();
    p.insert_subsystem(Subsystem::new(scope, "Nested", None).unwrap())
        .unwrap();
    let s = Session::new(p);
    assert!(
        preview_junction(
            &s,
            connection(DeviceKind::Splice).in_subsystem(scope),
            vec![end(2, End::B)],
            BTreeSet::new()
        )
        .is_err()
    );
}
