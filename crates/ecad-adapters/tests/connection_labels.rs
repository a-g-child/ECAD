//! Live generic seven-contact labels, exact history, strict v28 storage and reviewed imports.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use serde_json::{Value, json};
use std::sync::Arc;
#[path = "support/connection_label_fixture.rs"]
mod fixture;
use fixture::*;
#[test]
fn seven_contacts_keep_all_ends_unconnected_and_unmapped_rows_without_counting_drawing_copies() {
    let mut s = Session::new(fixture());
    let p = s.project().clone();
    let r = ConnectionLabelReport::from_session(&s, label_id()).unwrap();
    assert_eq!(r.contacts.len(), 7);
    assert_eq!(r.contacts[0].connections.len(), 2);
    assert_eq!(
        r.contacts[0].connections[0]
            .conductor
            .wire_number
            .as_deref(),
        Some("W1")
    );
    assert_eq!(
        r.contacts[0].connections[0]
            .destination
            .as_ref()
            .unwrap()
            .id,
        terminal(20)
    );
    assert!(r.contacts[0].connections[1].destination.is_none());
    assert_eq!(
        r.contacts[1]
            .connections
            .iter()
            .map(|a| a.attached.end)
            .collect::<Vec<_>>(),
        [End::A, End::B]
    );
    assert!(r.contacts[6].connections.is_empty());
    assert!(r.contacts[6].terminal.is_some());
    let mut l = label();
    l.id = ConnectionLabelId::new(2).unwrap();
    l.mapping.insert(contact(7), None);
    s.execute(
        s.revision(),
        Command::ConnectionLabel {
            id: l.id,
            label: Some(l.clone()),
        },
    )
    .unwrap();
    let second = ConnectionLabelReport::from_session(&s, l.id).unwrap();
    assert_eq!(second.contacts.len(), 7);
    assert!(second.contacts[6].terminal.is_none());
    assert_eq!(ConnectionReport::from_session(&s).devices().len(), 2);
    assert_eq!(ConnectionReport::from_session(&s).conductors().len(), 3);
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &p);
    assert!(!r.is_current(&s));
    s.execute(
        s.revision(),
        Command::SetTermination {
            conductor: ConductorId::new(2).unwrap(),
            end: End::A,
            terminal: Some(terminal(3)),
        },
    )
    .unwrap();
    let next = ConnectionLabelReport::from_session(&s, label_id()).unwrap();
    assert_eq!(next.contacts[0].connections.len(), 1);
    assert_eq!(next.contacts[2].connections.len(), 1);
}
#[test]
fn orientation_and_explicit_equal_style_intent_restore_exactly_and_reopen_offline() {
    let p = fixture();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("project.json");
    let mut doc = Document::new(p.clone(), JsonFile::new(&path));
    let mut l = label();
    l.face = ConnectionLabelFace::Opposite;
    l.quarter_turns = 1;
    l.scale_percent = 150;
    let height = p
        .connection_label_property(label_id(), PropertyId::TextHeight, true)
        .unwrap()
        .value;
    l.text_appearance.overrides.text_height = match height {
        PropertyValue::Length(n) => Some(n),
        _ => panic!("length"),
    };
    let preview =
        preview_connection_label(doc.session(), ConnectionLabelEdit::Label(l.clone())).unwrap();
    assert_eq!(doc.session().project(), &p);
    preview.commit(&mut doc).unwrap();
    assert_eq!(
        doc.session()
            .project()
            .connection_label(label_id())
            .unwrap()
            .mapping,
        label().mapping
    );
    assert_eq!(
        doc.session()
            .project()
            .connection_label_property(label_id(), PropertyId::TextHeight, true)
            .unwrap()
            .origin,
        Some(PropertyOrigin::Object)
    );
    let candidate = doc.session().project().clone();
    doc.save().unwrap();
    assert_eq!(
        Document::open(JsonFile::new(&path))
            .unwrap()
            .session()
            .project(),
        &candidate
    );
    doc.undo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &p);
    doc.redo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &candidate);
}
#[test]
fn immutable_profile_copy_is_explicit_and_existing_labels_remain_pinned() {
    let mut s = Session::new(fixture());
    let old = s.project().clone();
    let mut content = profile().content().clone();
    content.contacts[0].identifier = "Changed".into();
    assert!(
        s.execute(
            s.revision(),
            Command::InsertConnectorProfile(Arc::new(
                ConnectorProfile::new(content.clone()).unwrap()
            ))
        )
        .is_err()
    );
    assert_eq!(s.project(), &old);
    content.reference = reference(2);
    let copy = Arc::new(ConnectorProfile::new(content).unwrap());
    s.execute(s.revision(), Command::InsertConnectorProfile(copy))
        .unwrap();
    assert_eq!(
        s.project().connection_label(label_id()).unwrap().profile,
        reference(1)
    );
    let mut changed = label();
    changed.profile = reference(2);
    s.execute(
        s.revision(),
        Command::ConnectionLabel {
            id: label_id(),
            label: Some(changed),
        },
    )
    .unwrap();
    assert_eq!(
        ConnectionLabelReport::from_session(&s, label_id())
            .unwrap()
            .contacts[0]
            .identifier,
        "Changed"
    );
    s.undo(s.revision()).unwrap();
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &old);
}
#[test]
fn invalid_mapping_face_overflow_and_referenced_deletion_preserve_project_history() {
    let mut s = Session::new(fixture());
    let clean_dir = tempfile::tempdir().unwrap();
    s.save(&JsonFile::new(clean_dir.path().join("clean.json")))
        .unwrap();
    let p = s.project().clone();
    let revision = s.revision();
    let mut cases = vec![];
    let mut l = label();
    l.mapping.remove(&contact(7));
    cases.push(l);
    let mut l = label();
    l.mapping.insert(contact(7), Some(terminal(20)));
    cases.push(l);
    let mut l = label();
    l.mapping.insert(contact(7), Some(terminal(1)));
    cases.push(l);
    let mut l = label();
    l.quarter_turns = 4;
    cases.push(l);
    let mut l = label();
    l.origin.x = i64::MAX;
    cases.push(l);
    let mut l = label();
    l.scale_percent = 0;
    cases.push(l);
    for l in cases {
        assert!(
            s.execute(
                revision,
                Command::ConnectionLabel {
                    id: label_id(),
                    label: Some(l)
                }
            )
            .is_err()
        );
        assert_eq!(s.project(), &p);
    }
    assert!(
        s.execute(revision, Command::RemoveConnectorProfile(reference(1)))
            .is_err()
    );
    assert!(
        s.execute(revision, Command::RemoveDevice(DeviceId::new(1).unwrap()))
            .is_err()
    );
    let mut direct = p.clone();
    assert!(direct.remove_sheet(SheetId::new(1).unwrap()).is_err());
    assert_eq!(direct, p);
    assert_eq!(s.revision(), revision);
    assert_eq!(s.undo_len(), 0);
    assert!(!s.is_dirty());
    let mut content = profile().content().clone();
    content.reference = reference(2);
    content.opposite = None;
    s.execute(
        revision,
        Command::InsertConnectorProfile(Arc::new(ConnectorProfile::new(content).unwrap())),
    )
    .unwrap();
    let before = s.project().clone();
    let mut l = label();
    l.profile = reference(2);
    l.face = ConnectionLabelFace::Opposite;
    assert!(
        s.execute(
            s.revision(),
            Command::ConnectionLabel {
                id: label_id(),
                label: Some(l)
            }
        )
        .is_err()
    );
    assert_eq!(s.project(), &before);
}
#[test]
fn stale_closed_proposals_and_failed_batch_restore_exact_profile_and_label_state() {
    let p = fixture();
    let dir = tempfile::tempdir().unwrap();
    let mut doc = Document::new(p.clone(), JsonFile::new(dir.path().join("p.json")));
    let preview =
        preview_connection_label(doc.session(), ConnectionLabelEdit::Remove(label_id())).unwrap();
    doc.execute(
        doc.session().revision(),
        Command::ReplaceWireNumbers([(ConductorId::new(2).unwrap(), Some("W2".into()))].into()),
    )
    .unwrap();
    let current = doc.session().project().clone();
    assert!(preview.commit(&mut doc).is_err());
    assert_eq!(doc.session().project(), &current);
    let mut s = Session::new(p.clone());
    let mut content = profile().content().clone();
    content.reference = reference(2);
    let copy = Arc::new(ConnectorProfile::new(content).unwrap());
    assert!(
        s.execute_batch(
            s.revision(),
            vec![
                Command::ConnectionLabel {
                    id: label_id(),
                    label: None
                },
                Command::RemoveConnectorProfile(reference(1)),
                Command::InsertConnectorProfile(copy),
                Command::ConnectionLabel {
                    id: label_id(),
                    label: Some(label())
                }
            ]
        )
        .is_err()
    );
    assert_eq!(s.project(), &p);
    assert_eq!(s.undo_len(), 0);
    assert!(s.is_dirty());
}
#[test]
fn v28_rejects_old_envelopes_unknown_null_duplicate_and_dangling_values() {
    let p = fixture();
    let text = encode_project(&p).unwrap();
    let raw: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(raw["schema_version"], 28);
    assert_eq!(
        encode_project(&decode_project(&text).unwrap()).unwrap(),
        text
    );
    for version in [13, 20, 26, 27, 32] {
        let mut bad = raw.clone();
        bad["schema_version"] = json!(version);
        assert!(decode_project(&bad.to_string()).is_err());
    }
    for (path, value) in [
        ("connection_labels", json!(null)),
        (
            "connection_labels",
            json!({"profiles":[],"labels":[],"unknown":true}),
        ),
    ] {
        let mut bad = raw.clone();
        bad[path] = value;
        assert!(decode_project(&bad.to_string()).is_err());
    }
    for field in ["profiles", "labels"] {
        let mut bad = raw.clone();
        let row = bad["connection_labels"][field][0].clone();
        bad["connection_labels"][field]
            .as_array_mut()
            .unwrap()
            .push(row);
        assert!(decode_project(&bad.to_string()).is_err());
    }
    let mut bad = raw.clone();
    let m = bad["connection_labels"]["labels"][0]["mapping"][0].clone();
    bad["connection_labels"]["labels"][0]["mapping"]
        .as_array_mut()
        .unwrap()
        .push(m);
    assert!(decode_project(&bad.to_string()).is_err());
    let mut bad = raw.clone();
    bad["connection_labels"]["profiles"] = json!([]);
    assert!(decode_project(&bad.to_string()).is_err());
    let mut legacy = p;
    legacy.remove_connection_label(label_id()).unwrap();
    legacy.remove_connector_profile(reference(1)).unwrap();
    let old = encode_project(&legacy).unwrap();
    assert!(!old.contains("connection_labels"));
    assert_eq!(encode_project(&decode_project(&old).unwrap()).unwrap(), old);
}
#[test]
fn profile_only_source_bodies_reject_and_foreign_drawing_replacement_is_atomic() {
    let mut p = Project::new(ProjectId::new(10).unwrap());
    let root = SubsystemId::new(10).unwrap();
    p.insert_subsystem(Subsystem::new(root, "Reusable", None).unwrap())
        .unwrap();
    p.insert_connector_profile(profile()).unwrap();
    assert!(
        SubsystemRevision::new(
            DefinitionRef::new(
                DefinitionId::new(10).unwrap(),
                DefinitionRevisionId::new(10).unwrap()
            ),
            root,
            p
        )
        .is_err()
    );
    let p = fixture();
    let mut foreign = p.clone();
    foreign.remove_connection_label(label_id()).unwrap();
    foreign
        .remove_conductor(ConductorId::new(1).unwrap())
        .unwrap();
    foreign
        .remove_conductor(ConductorId::new(2).unwrap())
        .unwrap();
    foreign
        .remove_conductor(ConductorId::new(3).unwrap())
        .unwrap();
    foreign.remove_device(DeviceId::new(1).unwrap()).unwrap();
    let before = foreign.clone();
    assert!(foreign.replace_drawing(p.drawing().clone()).is_err());
    assert_eq!(foreign, before);
}
#[test]
fn face_geometry_uses_checked_integer_rotation_and_rounding_without_changing_bindings() {
    let mut l = label();
    l.origin = point(1, 2);
    l.scale_percent = 150;
    assert_eq!(
        connection_label_point(&l, point(-1, 1)).unwrap(),
        point(-1, 4)
    );
    l.quarter_turns = 1;
    assert_eq!(
        connection_label_point(&l, point(-1, 1)).unwrap(),
        point(-1, 0)
    );
    l.quarter_turns = 2;
    assert_eq!(
        connection_label_point(&l, point(-1, 1)).unwrap(),
        point(3, 0)
    );
    l.quarter_turns = 3;
    assert_eq!(
        connection_label_point(&l, point(-1, 1)).unwrap(),
        point(3, 4)
    );
    assert_eq!(l.mapping, label().mapping);
}
