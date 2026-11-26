//! Source-body ownership, remapping, adoption and offline library coverage.
use super::*;
use std::{num::NonZeroUsize, sync::Arc};

fn source(n: u128) -> DefinitionRef {
    DefinitionRef::new(
        DefinitionId::new(1).unwrap(),
        DefinitionRevisionId::new(n).unwrap(),
    )
}
fn revision(n: u128) -> Arc<SubsystemRevision> {
    let root = SubsystemId::new(1).unwrap();
    let mut body = Project::new(ProjectId::new(2).unwrap());
    body.insert_subsystem(Subsystem::new(root, "Module", None).unwrap())
        .unwrap();
    let members = if n == 1 { vec![1, 2] } else { vec![2, 3] };
    body.insert_device(
        device(1, &[1, 2, 3])
            .in_subsystem(root)
            .with_internal_links([link(1, &members)])
            .unwrap(),
    )
    .unwrap();
    Arc::new(SubsystemRevision::new(source(n), root, body).unwrap())
}
fn place(s: &mut Session, n: u128) -> InstanceBinding {
    let ids = RandomIds::instance_ids(
        s.project().definition(source(n)).unwrap(),
        InstanceLimits::default(),
    )
    .unwrap();
    let root = ids.subsystems[&SubsystemId::new(1).unwrap()];
    let commands = instance_commands(
        s.project(),
        source(n),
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
fn repeated_pins_have_independent_scoped_links_and_make_local_rollback_is_exact() {
    let mut p = Project::new(ProjectId::new(1).unwrap());
    p.insert_definition(revision(1)).unwrap();
    let mut s = Session::new(p);
    let a = place(&mut s, 1);
    let b = place(&mut s, 1);
    let da = a.ids().devices[&d(1)];
    let db = b.ids().devices[&d(1)];
    let ta = a.ids().terminals[&t(1)];
    let tb = b.ids().terminals[&t(1)];
    assert_ne!(da, db);
    assert_ne!(ta, tb);
    let report = ContinuityReport::from_session(&s);
    assert_eq!(report.connections().internal_links().len(), 2);
    assert!(!report.connected(ContinuityNode::Terminal(ta), ContinuityNode::Terminal(tb)));
    assert!(report.connected(
        ContinuityNode::Terminal(ta),
        ContinuityNode::Terminal(a.ids().terminals[&t(2)])
    ));
    let before = s.project().clone();
    let rev = s.revision();
    assert!(
        s.execute(
            rev,
            Command::RemoveInternalLink {
                device: da,
                link: l(1)
            }
        )
        .is_err()
    );
    assert!(
        s.execute(
            rev,
            Command::InsertInternalLink {
                device: da,
                link: InternalLink::new(l(2), [ta, a.ids().terminals[&t(3)]]).unwrap()
            }
        )
        .is_err()
    );
    assert_eq!(s.project(), &before);
    assert!(
        s.execute_batch(
            rev,
            vec![
                Command::DetachInstance(a.root()),
                Command::RemoveInternalLink {
                    device: da,
                    link: l(1)
                },
                Command::RemoveDevice(d(999))
            ]
        )
        .is_err()
    );
    assert_eq!(s.project(), &before);
    assert_eq!(s.revision(), rev);
    s.execute_batch(
        rev,
        vec![
            Command::DetachInstance(a.root()),
            Command::RemoveInternalLink {
                device: da,
                link: l(1),
            },
        ],
    )
    .unwrap();
    assert!(s.project().local_origin(a.root()).is_some());
    assert_eq!(s.project().device(db).unwrap().internal_links().len(), 1);
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
    s.redo(s.revision()).unwrap();
    s.project().validate().unwrap();
    assert_eq!(
        decode_project(&encode_project(s.project()).unwrap()).unwrap(),
        *s.project()
    );
    s.execute(s.revision(), Command::ForgetLocalOrigin(a.root()))
        .unwrap();
    s.undo(s.revision()).unwrap();
    assert!(s.project().local_origin(a.root()).is_some());
}

#[test]
fn source_adoption_changes_only_reviewed_occurrence_and_restores_exact_links() {
    let mut p = Project::new(ProjectId::new(1).unwrap());
    p.insert_definition(revision(1)).unwrap();
    p.insert_definition(revision(2)).unwrap();
    let changes = RevisionChanges::between(
        p.definition(source(1)).unwrap(),
        p.definition(source(2)).unwrap(),
    );
    assert!(changes.devices.modified.contains(&d(1)));
    let mut s = Session::new(p);
    let a = place(&mut s, 1);
    let b = place(&mut s, 1);
    let before = s.project().clone();
    let target = InstanceBinding::new(a.root(), source(2), a.ids().clone());
    s.execute(
        s.revision(),
        Command::AdoptInstance {
            expected: a.clone(),
            target,
        },
    )
    .unwrap();
    let report = ContinuityReport::from_session(&s);
    assert!(!report.connected(
        ContinuityNode::Terminal(a.ids().terminals[&t(1)]),
        ContinuityNode::Terminal(a.ids().terminals[&t(2)])
    ));
    assert!(report.connected(
        ContinuityNode::Terminal(a.ids().terminals[&t(2)]),
        ContinuityNode::Terminal(a.ids().terminals[&t(3)])
    ));
    assert_eq!(s.project().instance(b.root()), Some(&b));
    assert_eq!(
        decode_project(&encode_project(s.project()).unwrap()).unwrap(),
        *s.project()
    );
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
    s.redo(s.revision()).unwrap();
    s.project().validate().unwrap();
}

#[test]
fn library_body_versions_are_strict_and_legacy_data_stays_canonical() {
    let mut library = SubsystemLibrary::default();
    library.publish(revision(1)).unwrap();
    let text = encode_library(&library).unwrap();
    let raw: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(raw["schema_version"], 3);
    assert_eq!(raw["revisions"][0]["body"]["schema_version"], 5);
    assert_eq!(
        encode_library(&decode_library(&text).unwrap()).unwrap(),
        text
    );
    for version in [1, 2, 8] {
        let mut bad = raw.clone();
        bad["schema_version"] = json!(version);
        assert!(decode_library(&bad.to_string()).is_err());
    }
    let mut null = raw.clone();
    null["revisions"][0]["body"]["schema_version"] = json!(4);
    null["revisions"][0]["body"]["devices"][0]["internal_links"] = json!(null);
    assert!(decode_library(&null.to_string()).is_err());
    for version in [3, 4, 10] {
        let mut bad = raw.clone();
        bad["revisions"][0]["body"]["schema_version"] = json!(version);
        assert!(decode_library(&bad.to_string()).is_err());
    }
    let source = revision(1);
    let mut p = Project::new(ProjectId::new(1).unwrap());
    p.insert_definition(source.clone()).unwrap();
    let text = encode_project(&p).unwrap();
    let mut raw: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(raw["schema_version"], 23);
    raw["schema_version"] = json!(22);
    assert!(decode_project(&raw.to_string()).is_err());
    assert_eq!(source.object_count(), 6); // root + device + three terminals + fixed link
    let ids = RandomIds::instance_ids(&source, InstanceLimits::default()).unwrap();
    assert!(
        source
            .materialize(
                ids,
                None,
                "Placed",
                InstanceLimits {
                    max_objects: NonZeroUsize::new(5).unwrap()
                }
            )
            .is_err()
    );
    let mut body = source.content().clone();
    body.remove_internal_link(d(1), l(1)).unwrap();
    let legacy = Arc::new(SubsystemRevision::new(source.source(), source.root(), body).unwrap());
    let mut library = SubsystemLibrary::default();
    library.publish(legacy).unwrap();
    let legacy_text = encode_library(&library).unwrap();
    let legacy_raw: Value = serde_json::from_str(&legacy_text).unwrap();
    assert_eq!(legacy_raw["schema_version"], 1);
    assert_eq!(legacy_raw["revisions"][0]["body"]["schema_version"], 3);
    assert_eq!(
        encode_library(&decode_library(&legacy_text).unwrap()).unwrap(),
        legacy_text
    );
}
