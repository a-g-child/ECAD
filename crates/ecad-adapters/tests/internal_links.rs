//! Fixed terminal relations, exact command history and explicit topology observations.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use serde_json::{Value, json};

#[path = "internal_links/reuse.rs"]
mod reuse;

fn d(id: u128) -> DeviceId {
    DeviceId::new(id).unwrap()
}
fn t(id: u128) -> TerminalId {
    TerminalId::new(id).unwrap()
}
fn w(id: u128) -> ConductorId {
    ConductorId::new(id).unwrap()
}
fn l(id: u128) -> InternalLinkId {
    InternalLinkId::new(id).unwrap()
}
fn link(id: u128, terminals: &[u128]) -> InternalLink {
    InternalLink::new(l(id), terminals.iter().copied().map(t)).unwrap()
}
fn device(id: u128, terminals: &[u128]) -> Device {
    Device::new(
        d(id),
        format!("D{id}"),
        terminals
            .iter()
            .map(|id| Terminal::new(t(*id), id.to_string()).unwrap()),
    )
    .unwrap()
}
fn project() -> Project {
    let mut p = Project::new(ProjectId::new(1).unwrap());
    p.insert_device(device(1, &[1, 2, 3])).unwrap();
    p.insert_device(device(2, &[4, 5])).unwrap();
    for (id, a, b) in [
        (1, Some(t(1)), Some(t(4))),
        (2, Some(t(2)), None),
        (3, None, None),
        (4, Some(t(1)), Some(t(1))),
    ] {
        p.insert_conductor(Conductor::new(w(id), a, b)).unwrap();
    }
    p.set_wire_number(w(1), Some("W001".into())).unwrap();
    p
}
fn insert(device: u128, link: InternalLink) -> Command {
    Command::InsertInternalLink {
        device: d(device),
        link,
    }
}
fn remove(device: u128, id: u128) -> Command {
    Command::RemoveInternalLink {
        device: d(device),
        link: l(id),
    }
}
fn terminal(id: u128) -> ContinuityNode {
    ContinuityNode::Terminal(t(id))
}

#[test]
fn constructors_and_mutators_reject_invalid_relations_without_mutation() {
    assert!(InternalLink::new(l(1), []).is_err());
    assert!(InternalLink::new(l(1), [t(1)]).is_err());
    assert!(InternalLink::new(l(1), [t(1), t(2), t(1)]).is_err());
    assert!(
        device(1, &[1, 2])
            .with_internal_links([link(1, &[1, 3])])
            .is_err()
    );
    assert!(
        device(1, &[1, 2])
            .with_internal_links([link(1, &[1, 2]), link(1, &[2, 1])])
            .is_err()
    );
    let mut p = project();
    let before = p.clone();
    assert!(p.insert_internal_link(d(1), link(1, &[1, 4])).is_err());
    assert!(p.insert_internal_link(d(99), link(1, &[1, 2])).is_err());
    assert!(p.remove_internal_link(d(1), l(99)).is_err());
    assert_eq!(p, before);
    p.insert_internal_link(d(1), link(1, &[1, 2])).unwrap();
    let before = p.clone();
    assert!(p.insert_internal_link(d(1), link(1, &[2, 3])).is_err());
    assert_eq!(p, before);
    // The same local identity on another device is a distinct project reference.
    p.insert_internal_link(d(2), link(1, &[4, 5])).unwrap();
    p.validate().unwrap();
}

#[test]
fn continuity_keeps_actual_ends_spares_isolation_and_redundant_relations() {
    let mut s = Session::new(project());
    let initial = ContinuityReport::from_session(&s);
    assert_eq!(initial.groups().len(), 5);
    assert!(initial.connected(terminal(1), terminal(4)));
    assert!(!initial.connected(terminal(1), terminal(2)));
    assert!(!initial.connected(terminal(1), terminal(3)));
    assert!(!initial.connected(terminal(99), terminal(99)));
    assert_eq!(
        initial
            .group(ContinuityNode::Conductor(w(3)))
            .unwrap()
            .members()
            .count(),
        1
    );
    assert_eq!(
        initial
            .connections()
            .terminal(t(1))
            .unwrap()
            .connections
            .len(),
        3
    );
    let original_wire = initial.connections().conductor(w(1)).unwrap().clone();
    s.execute_batch(
        s.revision(),
        vec![insert(1, link(1, &[1, 2])), insert(1, link(2, &[2, 1]))],
    )
    .unwrap();
    let report = ContinuityReport::from_session(&s);
    assert_eq!(report.groups().len(), 4);
    assert!(report.connected(terminal(4), terminal(2)));
    assert!(!report.connected(terminal(1), terminal(3)));
    assert_eq!(
        report.connections().conductor(w(1)).unwrap(),
        &original_wire
    );
    assert_eq!(report.connections().conductors().len(), 4);
    assert_eq!(report.connections().internal_links().len(), 2);
    assert!(!initial.is_current(&s));
    s.execute(s.revision(), remove(1, 1)).unwrap();
    assert!(ContinuityReport::from_session(&s).connected(terminal(1), terminal(2)));
    s.execute(s.revision(), remove(1, 2)).unwrap();
    assert!(!ContinuityReport::from_session(&s).connected(terminal(1), terminal(2)));
    s.undo(s.revision()).unwrap();
    assert!(ContinuityReport::from_session(&s).connected(terminal(1), terminal(2)));
}

#[test]
fn failed_batches_restore_exact_values_revision_checkpoint_and_redo() {
    let dir = tempfile::tempdir().unwrap();
    let store = JsonFile::new(dir.path().join("links.json"));
    let mut s = Session::new(project());
    s.execute(s.revision(), insert(1, link(1, &[1, 2])))
        .unwrap();
    s.save(&store).unwrap();
    let linked = s.project().clone();
    s.execute(s.revision(), remove(1, 1)).unwrap();
    s.undo(s.revision()).unwrap();
    assert!(!s.is_dirty());
    let revision = s.revision();
    let (undo, redo) = (s.undo_len(), s.redo_len());
    assert!(
        s.execute_batch(revision, vec![remove(1, 1), insert(1, link(2, &[2, 4]))])
            .is_err()
    );
    assert_eq!(s.project(), &linked);
    assert_eq!(s.revision(), revision);
    assert_eq!((s.undo_len(), s.redo_len()), (undo, redo));
    assert!(!s.is_dirty());
    assert!(
        s.execute_batch(
            revision,
            vec![insert(1, link(2, &[2, 3])), Command::RemoveDevice(d(99))]
        )
        .is_err()
    );
    assert_eq!(s.project(), &linked);
    s.redo(s.revision()).unwrap();
    assert_eq!(s.project().device(d(1)).unwrap().internal_links().len(), 0);
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &linked);
    let reopened = Session::open(&store).unwrap();
    assert_eq!(reopened.project(), &linked);
    assert!(!ContinuityReport::from_session(&s).is_current(&reopened));
}

#[test]
fn device_body_removal_undo_and_label_edits_preserve_links() {
    let dev = device(3, &[6, 7])
        .with_internal_links([link(8, &[6, 7])])
        .unwrap();
    let mut s = Session::new(project());
    s.execute(s.revision(), Command::InsertDevice(dev.clone()))
        .unwrap();
    s.undo(s.revision()).unwrap();
    assert!(s.project().device(d(3)).is_none());
    s.redo(s.revision()).unwrap();
    assert_eq!(s.project().device(d(3)), Some(&dev));
    // Exercise the registered label reconstruction paths, which must retain structure.
    s.execute(
        s.revision(),
        Command::SetProperty {
            target: ObjectRef::Device(d(3)),
            property: PropertyId::Designation,
            value: PropertyValue::Text("renamed".into()),
        },
    )
    .unwrap();
    s.execute(
        s.revision(),
        Command::SetProperty {
            target: ObjectRef::Terminal(t(6)),
            property: PropertyId::TerminalNumber,
            value: PropertyValue::Text("X".into()),
        },
    )
    .unwrap();
    assert_eq!(
        s.project().device(d(3)).unwrap().internal_links().next(),
        dev.internal_links().next()
    );
    s.execute(s.revision(), Command::RemoveDevice(d(3)))
        .unwrap();
    s.undo(s.revision()).unwrap();
    assert_eq!(
        s.project().device(d(3)).unwrap().internal_links().next(),
        dev.internal_links().next()
    );
}

#[test]
fn project_schema_is_strict_canonical_and_capability_selected() {
    let mut p = project();
    let old = encode_project(&p).unwrap();
    let mut raw: Value = serde_json::from_str(&old).unwrap();
    assert_eq!(raw["schema_version"], 21);
    p.insert_internal_link(d(1), link(2, &[2, 3])).unwrap();
    p.insert_internal_link(d(1), link(1, &[2, 1])).unwrap();
    let text = encode_project(&p).unwrap();
    raw = serde_json::from_str(&text).unwrap();
    assert_eq!(raw["schema_version"], 23);
    assert_eq!(decode_project(&text).unwrap(), p);
    raw["devices"][0]["internal_links"]
        .as_array_mut()
        .unwrap()
        .reverse();
    raw["devices"][0]["internal_links"][0]["terminals"]
        .as_array_mut()
        .unwrap()
        .reverse();
    assert_eq!(
        encode_project(&decode_project(&raw.to_string()).unwrap()).unwrap(),
        text
    );
    for version in [3, 4, 13, 21, 22, 32] {
        let mut bad = raw.clone();
        bad["schema_version"] = json!(version);
        assert!(
            decode_project(&bad.to_string()).is_err(),
            "version {version}"
        );
    }
    for terminals in [
        json!([]),
        json!([t(1).to_string()]),
        json!([t(1).to_string(), t(1).to_string()]),
        json!([t(1).to_string(), t(4).to_string()]),
        json!([t(1).to_string(), t(99).to_string()]),
    ] {
        let mut bad = raw.clone();
        bad["devices"][0]["internal_links"][0]["terminals"] = terminals;
        assert!(decode_project(&bad.to_string()).is_err());
    }
    let mut bad = raw.clone();
    let duplicate = bad["devices"][0]["internal_links"][0].clone();
    bad["devices"][0]["internal_links"]
        .as_array_mut()
        .unwrap()
        .push(duplicate);
    assert!(decode_project(&bad.to_string()).is_err());
    let mut bad = raw.clone();
    bad["devices"][0]["internal_links"][0]["unknown"] = json!(true);
    assert!(decode_project(&bad.to_string()).is_err());
    let mut bad = raw.clone();
    bad["schema_version"] = json!(22);
    bad["devices"][0]["internal_links"] = json!(null);
    assert!(decode_project(&bad.to_string()).is_err());
    p.remove_internal_link(d(1), l(1)).unwrap();
    p.remove_internal_link(d(1), l(2)).unwrap();
    assert_eq!(encode_project(&p).unwrap(), old);
}

#[test]
fn explicit_link_csv_and_current_value_guard_leave_legacy_formats_unchanged() {
    let mut s = Session::new(project());
    let before = ConnectionReport::from_session(&s);
    let kinds = [
        ConnectionCsvKind::WireList,
        ConnectionCsvKind::TerminalTable,
        ConnectionCsvKind::CableSchedule,
    ];
    let old: Vec<_> = kinds
        .iter()
        .map(|k| encode_connection_csv(&before, *k))
        .collect();
    s.execute(s.revision(), insert(1, link(1, &[2, 1])))
        .unwrap();
    let report = ConnectionReport::from_session(&s);
    for (i, k) in kinds.iter().enumerate() {
        assert_eq!(encode_connection_csv(&report, *k), old[i]);
    }
    let header =
        "\"format_version\",\"project_id\",\"device_id\",\"internal_link_id\",\"terminal_id\"\n";
    let expected = format!(
        "{header}\"1\",\"{}\",\"{}\",\"{}\",\"{}\"\n\"1\",\"{}\",\"{}\",\"{}\",\"{}\"\n",
        s.project().id(),
        d(1),
        l(1),
        t(1),
        s.project().id(),
        d(1),
        l(1),
        t(2)
    );
    assert_eq!(
        encode_current_internal_links_csv(&s, &report).unwrap(),
        expected
    );
    assert_eq!(encode_internal_links_csv(&before), header);
    s.undo(s.revision()).unwrap();
    assert!(encode_current_internal_links_csv(&s, &report).is_err());
    s.redo(s.revision()).unwrap();
    assert!(encode_current_internal_links_csv(&s, &report).is_err());
    assert_eq!(encode_internal_links_csv(&report), expected);
    assert!(
        encode_current_internal_links_csv(&Session::new(s.project().clone()), &report).is_err()
    );
}

#[test]
fn cable_grouping_is_not_continuity_and_higher_degree_links_are_explicit() {
    let mut p = project();
    p.insert_cable(
        Cable::new(
            CableId::new(1).unwrap(),
            "C1",
            CableEndpoint::Device(d(1)),
            CableEndpoint::Device(d(2)),
            [w(1), w(2)],
        )
        .unwrap(),
    )
    .unwrap();
    p.insert_cable(
        Cable::new(
            CableId::new(2).unwrap(),
            "Empty",
            CableEndpoint::Device(d(1)),
            CableEndpoint::Device(d(2)),
            [],
        )
        .unwrap(),
    )
    .unwrap();
    let mut s = Session::new(p);
    let before = ContinuityReport::from_session(&s);
    assert!(!before.connected(terminal(1), terminal(2)));
    assert_eq!(before.connections().cables().len(), 2);
    assert_eq!(
        before
            .connections()
            .cable(CableId::new(2).unwrap())
            .unwrap()
            .conductors
            .len(),
        0
    );
    s.execute(s.revision(), insert(1, link(1, &[3, 1, 2])))
        .unwrap();
    let after = ContinuityReport::from_session(&s);
    assert!(after.connected(terminal(3), terminal(4)));
    assert!(!after.connected(terminal(3), terminal(5)));
    assert_eq!(
        after
            .connections()
            .internal_link(d(1), l(1))
            .unwrap()
            .terminals,
        vec![t(1), t(2), t(3)]
    );
    assert_eq!(
        after.connections().cables().cloned().collect::<Vec<_>>(),
        before.connections().cables().cloned().collect::<Vec<_>>()
    );
    let rebuilt = ContinuityReport::from_session(&s);
    assert_eq!(after, rebuilt);
}

#[test]
fn symbols_coexist_with_numbering_and_links_in_newer_project_envelopes() {
    let mut p = project();
    p.insert_symbol_revision(std::sync::Arc::new(
        SymbolRevision::generic_two_pin(
            SymbolRef {
                definition: SymbolDefinitionId::new(1).unwrap(),
                revision: SymbolRevisionId::new(1).unwrap(),
            },
            [SymbolPinId::new(1).unwrap(), SymbolPinId::new(2).unwrap()],
        )
        .unwrap(),
    ))
    .unwrap();
    for outer in [21, 22, 23, 24, 25, 26, 27] {
        if outer == 23 {
            p.insert_internal_link(d(1), link(1, &[1, 2])).unwrap();
        }
        let mut raw: Value = serde_json::from_str(&encode_project(&p).unwrap()).unwrap();
        raw["schema_version"] = json!(outer);
        for nested in 1..=3 {
            raw["symbols"]["schema_version"] = json!(nested);
            assert_eq!(
                decode_project(&raw.to_string()).unwrap(),
                p,
                "outer {outer}, symbols {nested}"
            );
        }
        raw["symbols"]["schema_version"] = json!(4);
        assert!(decode_project(&raw.to_string()).is_err());
    }
}
