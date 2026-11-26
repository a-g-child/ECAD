//! Physical editing, exact history, strict schemas and independent CSV formats.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use std::collections::BTreeMap;

fn id(n: u128) -> ConductorId {
    ConductorId::new(n).unwrap()
}
fn fixture() -> Project {
    decode_project(include_str!("fixtures/controller-conveyor-v4.json")).unwrap()
}
fn physical(mark: &str) -> ConductorPhysical {
    ConductorPhysical {
        core_mark: Some(CoreMark::new(mark.into()).unwrap()),
        colours: Some(PhysicalColours::new(vec!["green, pale".into(), "yellow Ω".into()]).unwrap()),
        nominal_area: Some(NominalArea::parse_mm2("0.750000").unwrap()),
    }
}
fn fields() -> BTreeMap<PropertyId, PropertyValue> {
    let p = physical("001");
    [
        (
            PropertyId::CoreMark,
            PropertyValue::OptionalText(Some("001".into())),
        ),
        (
            PropertyId::PhysicalColours,
            PropertyValue::PhysicalColours(p.colours),
        ),
        (
            PropertyId::NominalArea,
            PropertyValue::OptionalArea(p.nominal_area),
        ),
    ]
    .into()
}

#[test]
fn physical_properties_edit_real_fields_with_atomic_failures_exact_history_and_no_drawing_changes()
{
    let mut s = Session::new(fixture());
    let before = s.project().clone();
    let plan = property_edit_plan(
        s.project(),
        [
            ObjectRef::Conductor(id(1)),
            ObjectRef::Device(DeviceId::new(1).unwrap()),
        ],
        fields(),
    )
    .unwrap();
    assert_eq!(plan.inapplicable.len(), 3);
    s.execute_batch(s.revision(), plan.commands).unwrap();
    assert_eq!(s.undo_len(), 1);
    let after = s.project().clone();
    assert_eq!(after.conductor(id(1)).unwrap().physical(), &physical("001"));
    assert_eq!(after.drawing(), before.drawing());
    for end in [End::A, End::B] {
        assert_eq!(
            after.conductor(id(1)).unwrap().endpoint(end),
            before.conductor(id(1)).unwrap().endpoint(end)
        );
    }
    assert_eq!(after.conductor_cable(id(1)), before.conductor_cable(id(1)));
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
    s.redo(s.revision()).unwrap();
    assert_eq!(s.project(), &after);
    let revision = s.revision();
    let history = s.undo_len();
    assert!(
        s.execute_batch(
            revision,
            vec![
                Command::SetProperty {
                    target: ObjectRef::Conductor(id(1)),
                    property: PropertyId::NominalArea,
                    value: PropertyValue::OptionalArea(None)
                },
                Command::RemoveConductor(id(999))
            ]
        )
        .is_err()
    );
    assert_eq!(s.project(), &after);
    assert_eq!(s.revision(), revision);
    assert_eq!(s.undo_len(), history);
    let plan = property_edit_plan(s.project(), [ObjectRef::Conductor(id(1))], fields()).unwrap();
    assert!(plan.commands.is_empty());
}

#[test]
fn physical_v22_and_body_v4_are_strict_offline_and_clear_back_to_prior_canonical_content() {
    let mut p = fixture();
    let baseline = encode_project(&p).unwrap();
    p.set_conductor_physical(id(1), physical("001")).unwrap();
    let encoded = encode_project(&p).unwrap();
    let json: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    assert_eq!(json["schema_version"], 22);
    assert_eq!(
        json["conductors"][0]["physical"]["nominal_area_um2"],
        "750000"
    );
    assert_eq!(decode_project(&encoded).unwrap(), p);
    let dir = tempfile::tempdir().unwrap();
    let store = JsonFile::new(dir.path().join("physical.json"));
    let mut s = Session::new(p.clone());
    s.save(&store).unwrap();
    assert_eq!(Session::open(&store).unwrap().project(), &p);
    for kind in 0..8 {
        let mut bad = json.clone();
        match kind {
            0 => bad["schema_version"] = 21.into(),
            1 => bad["conductors"][0]["physical"]["nominal_area_um2"] = "0".into(),
            2 => {
                bad["conductors"][0]["physical"]["nominal_area_um2"] = "18446744073709551616".into()
            }
            3 => bad["conductors"][0]["physical"]["nominal_area_um2"] = 750000.into(),
            4 => bad["conductors"][0]["physical"]["colours"] = serde_json::json!(["red", "red"]),
            5 => bad["conductors"][0]["physical"]["core_mark"] = " 1".into(),
            6 => bad["conductors"][0]["physical"]["unknown"] = true.into(),
            _ => bad["conductors"][0]["physical"]["colours"] = serde_json::json!([]),
        }
        assert!(decode_project(&bad.to_string()).is_err(), "case {kind}");
    }
    let legacy = serde_json::json!({"schema_version":1,"devices":[],"conductors":[{"id":id(800).to_string(),"a":null,"b":null,"physical":null}]});
    assert!(migrate_v1(&legacy.to_string(), ProjectId::new(1).unwrap()).is_err());
    p.set_conductor_physical(id(1), Default::default()).unwrap();
    assert_eq!(encode_project(&p).unwrap(), baseline);
}

#[test]
fn physical_reports_are_explicit_and_preserve_both_existing_csv_formats_and_freshness() {
    let mut s = Session::new(fixture());
    let report = ConnectionReport::from_session(&s);
    let kinds = [
        ConnectionCsvKind::WireList,
        ConnectionCsvKind::TerminalTable,
        ConnectionCsvKind::CableSchedule,
    ];
    let old = kinds.map(|k| {
        (
            encode_connection_csv(&report, k),
            encode_numbered_connection_csv(&report, k),
        )
    });
    let plan = property_edit_plan(s.project(), [ObjectRef::Conductor(id(1))], fields()).unwrap();
    s.execute_batch(s.revision(), plan.commands).unwrap();
    let current = ConnectionReport::from_session(&s);
    assert_eq!(current.conductor(id(1)).unwrap().physical, physical("001"));
    for (i, kind) in kinds.into_iter().enumerate() {
        assert_eq!(encode_connection_csv(&current, kind), old[i].0);
        assert_eq!(encode_numbered_connection_csv(&current, kind), old[i].1);
        let csv = encode_current_physical_connection_csv(&s, &current, kind).unwrap();
        assert!(csv.lines().next().unwrap().ends_with(
            "\"wire_number\",\"core_mark\",\"physical_colours_json\",\"nominal_area_mm2\""
        ));
        assert!(csv.contains("\"001\""));
        assert!(csv.contains("green, pale"));
        assert!(csv.contains("\"0.75\""));
        assert!(encode_current_physical_connection_csv(&s, &report, kind).is_err());
    }
    s.undo(s.revision()).unwrap();
    assert!(
        encode_current_physical_connection_csv(&s, &current, ConnectionCsvKind::WireList).is_err()
    );
}
