//! Project-owned numbering: strict input, exact history, offline storage and explicit CSV formats.
use ecad_adapters::*;
use ecad_app::{
    Command, ConnectionReport, SelectionValue, Session, inspect_properties, property_edit_plan,
};
use ecad_domain::*;
use std::collections::BTreeMap;

fn id(n: u128) -> ConductorId {
    ConductorId::new(n).unwrap()
}
fn fixture() -> Project {
    let mut p = decode_project(include_str!("fixtures/controller-conveyor-v4.json")).unwrap();
    for n in [800, 801] {
        p.insert_conductor(Conductor::new(id(n), None, None))
            .unwrap();
    }
    p
}
fn set(n: u128, number: Option<&str>) -> Command {
    Command::SetProperty {
        target: ObjectRef::Conductor(id(n)),
        property: PropertyId::WireNumber,
        value: PropertyValue::OptionalText(number.map(str::to_owned)),
    }
}

#[test]
fn optional_numbers_are_unique_exact_and_atomic_with_mixed_inspection_and_history() {
    let mut s = Session::new(fixture());
    let initial = s.project().clone();
    let free = [ObjectRef::Conductor(id(800)), ObjectRef::Conductor(id(801))];
    assert_eq!(
        inspect_properties(s.project(), free).unwrap().properties[&PropertyId::WireNumber].value,
        SelectionValue::Uniform(PropertyValue::OptionalText(None))
    );
    s.execute(s.revision(), set(800, Some("W001"))).unwrap();
    assert_eq!(
        inspect_properties(s.project(), free).unwrap().properties[&PropertyId::WireNumber].value,
        SelectionValue::Mixed
    );
    let before = s.project().clone();
    let revision = s.revision();
    let history = s.undo_len();
    assert!(s.execute(revision, set(801, Some("W001"))).is_err());
    assert_eq!(s.project(), &before);
    assert_eq!(s.revision(), revision);
    assert_eq!(s.undo_len(), history);
    // A failure after a successful prefix restores the exact preceding map.
    assert!(
        s.execute_batch(revision, vec![set(801, Some("W1")), set(800, Some("W1"))])
            .is_err()
    );
    assert_eq!(s.project(), &before);
    s.execute(revision, set(801, Some("w001"))).unwrap();
    s.undo(s.revision()).unwrap();
    let redo = s.redo_len();
    assert!(!s.execute(s.revision(), set(800, Some("W001"))).unwrap());
    assert_eq!(s.redo_len(), redo);
    let plan = property_edit_plan(
        s.project(),
        [free[1], ObjectRef::Device(DeviceId::new(1).unwrap())],
        BTreeMap::from([(
            PropertyId::WireNumber,
            PropertyValue::OptionalText(Some("W1".into())),
        )]),
    )
    .unwrap();
    assert_eq!(plan.inapplicable.len(), 1);
    s.execute_batch(s.revision(), plan.commands).unwrap();
    s.execute(s.revision(), set(800, None)).unwrap();
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project().wire_number(id(800)), Some("W001"));
    // Number editing changes only project parameters, not conductor bodies or drawing geometry.
    assert_eq!(
        s.project().conductors().collect::<Vec<_>>(),
        initial.conductors().collect::<Vec<_>>()
    );
    assert_eq!(s.project().drawing(), initial.drawing());
    assert!(s.execute(revision, set(800, Some("stale"))).is_err());
}

#[test]
fn text_validation_and_numbered_conductor_removal_restore_exactly() {
    let mut s = Session::new(fixture());
    for value in [
        "",
        " ",
        " W1",
        "W1 ",
        "W\n1",
        "W\r1",
        "W\t1",
        "W\u{0}1",
        "\u{2003}W1",
    ] {
        let before = s.project().clone();
        assert!(
            s.execute(s.revision(), set(800, Some(value))).is_err(),
            "{value:?}"
        );
        assert_eq!(s.project(), &before);
    }
    assert!(
        s.execute(s.revision(), set(800, Some(&"é".repeat(129))))
            .is_err()
    );
    s.execute(s.revision(), set(800, Some(&"é".repeat(128))))
        .unwrap();
    let before = s.project().clone();
    s.execute(s.revision(), Command::RemoveConductor(id(800)))
        .unwrap();
    assert_eq!(s.project().wire_number(id(800)), None);
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
    s.redo(s.revision()).unwrap();
    assert!(s.project().wire_numbers().next().is_none());
    assert!(
        s.project()
            .property(ObjectRef::Conductor(id(999)), PropertyId::WireNumber)
            .is_err()
    );
}

#[test]
fn v21_is_strict_offline_and_absence_retains_legacy_canonical_envelopes() {
    let mut p = fixture();
    let original = encode_project(&p).unwrap();
    p.set_wire_number(id(800), Some("W001 Ω,\"A\"".into()))
        .unwrap();
    let encoded = encode_project(&p).unwrap();
    let value: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    assert_eq!(value["schema_version"], 21);
    assert_eq!(decode_project(&encoded).unwrap(), p);
    let dir = tempfile::tempdir().unwrap();
    let store = JsonFile::new(dir.path().join("wire numbers.json"));
    let mut s = Session::new(p.clone());
    s.save(&store).unwrap();
    assert_eq!(Session::open(&store).unwrap().project(), &p);
    for mutation in [0, 1, 2, 3, 4, 5] {
        let mut bad = value.clone();
        match mutation {
            0 => bad["wire_numbers"][0]["conductor"] = id(999).to_string().into(),
            1 => {
                let row = bad["wire_numbers"][0].clone();
                bad["wire_numbers"].as_array_mut().unwrap().push(row);
            }
            2 => {
                let mut row = bad["wire_numbers"][0].clone();
                row["conductor"] = id(801).to_string().into();
                bad["wire_numbers"].as_array_mut().unwrap().push(row);
            }
            3 => bad["wire_numbers"][0]["number"] = " bad".into(),
            4 => bad["schema_version"] = 20.into(),
            _ => bad["wire_numbers"][0]["future"] = true.into(),
        }
        assert!(
            decode_project(&bad.to_string()).is_err(),
            "mutation {mutation}"
        );
    }
    p.set_wire_number(id(800), None).unwrap();
    assert_eq!(encode_project(&p).unwrap(), original);
}

#[test]
fn extended_reports_preserve_legacy_bytes_and_reject_stale_observations() {
    let mut s = Session::new(fixture());
    let before = ConnectionReport::from_session(&s);
    let kinds = [
        ConnectionCsvKind::WireList,
        ConnectionCsvKind::TerminalTable,
        ConnectionCsvKind::CableSchedule,
    ];
    let legacy = kinds.map(|k| encode_connection_csv(&before, k));
    // Include an attached cable core as well as an entirely free conductor.
    s.execute(s.revision(), set(1, Some("W001 Ω,\"A\"")))
        .unwrap();
    s.execute(s.revision(), set(800, Some("Spare"))).unwrap();
    let current = ConnectionReport::from_session(&s);
    assert_eq!(
        current.conductor(id(800)).unwrap().wire_number.as_deref(),
        Some("Spare")
    );
    for (i, kind) in kinds.into_iter().enumerate() {
        assert_eq!(encode_connection_csv(&current, kind), legacy[i]);
        let extended = encode_current_numbered_connection_csv(&s, &current, kind).unwrap();
        assert!(
            extended
                .lines()
                .next()
                .unwrap()
                .ends_with(",\"wire_number\"")
        );
        assert!(extended.contains("\"W001 Ω,\"\"A\"\"\""));
        assert!(encode_current_numbered_connection_csv(&s, &before, kind).is_err());
    }
    s.undo(s.revision()).unwrap();
    assert!(
        encode_current_numbered_connection_csv(&s, &current, ConnectionCsvKind::WireList).is_err()
    );
}
