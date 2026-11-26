//! Captured classified terminal creation, all-view removal approvals and exact offline history.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use serde_json::{Value, json};
use std::collections::BTreeSet;
#[path = "junctions/reuse.rs"]
mod reuse;
fn d(n: u128) -> DeviceId {
    DeviceId::new(n).unwrap()
}
fn t(n: u128) -> TerminalId {
    TerminalId::new(n).unwrap()
}
fn c(n: u128) -> ConductorId {
    ConductorId::new(n).unwrap()
}
fn r(n: u128) -> RouteId {
    RouteId::new(n).unwrap()
}
fn end(n: u128, end: End) -> ConductorEnd {
    ConductorEnd {
        conductor: c(n),
        end,
    }
}
fn connection(kind: DeviceKind) -> Device {
    Device::new(d(200), "-J1", [Terminal::new(t(200), "1").unwrap()])
        .unwrap()
        .with_kind(kind)
}
fn fixture() -> Project {
    let mut p = Project::new(ProjectId::new(1).unwrap());
    p.insert_device(Device::new(d(1), "D1", [Terminal::new(t(1), "1").unwrap()]).unwrap())
        .unwrap();
    p.insert_conductor(Conductor::new(c(1), None, None))
        .unwrap();
    p.insert_conductor(Conductor::new(c(2), Some(t(1)), None))
        .unwrap();
    p.insert_conductor(Conductor::new(c(3), None, None))
        .unwrap();
    p.set_wire_number(c(1), Some("W001".into())).unwrap();
    for n in 1..=2 {
        let view = ViewId::new(n).unwrap();
        p.insert_drawing_view(DrawingView {
            id: view,
            name: format!("View {n}"),
            overrides: Default::default(),
        })
        .unwrap();
        p.insert_drawing_route(DrawingRoute {
            id: r(n),
            view,
            conductor: c(1),
            anchors: [None, None],
            points: vec![
                DrawingPoint { x: 0, y: 1000 },
                DrawingPoint { x: 20_000, y: 1000 },
            ],
            mode: RouteMode::Orthogonal,
            appearance: Default::default(),
        })
        .unwrap();
    }
    p
}
fn commit(
    doc: &mut Document<JsonFile>,
    preview: JunctionPreview,
) -> Result<ActionOutcome, ActionDispatchError<ProjectFileError>> {
    ActionDispatcher::default().invoke(
        &ActionRegistry::builtins(),
        ActionInvocation {
            input_id: InputId::new(1).unwrap(),
            action: ActionId::new("project.junctions.create").unwrap(),
            source: InvocationSource::Menu,
            repeat: false,
            context: ActionContext::for_session(doc.session()),
            parameters: ActionParameters::Junction(Box::new(preview)),
        },
        Some(doc),
    )
}
#[test]
fn reviewed_fanout_retains_wires_numbers_and_exact_all_view_undo_offline() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("junction.json");
    let mut doc = Document::new(fixture(), JsonFile::new(&path));
    doc.save().unwrap();
    let before = doc.session().project().clone();
    let preview = preview_junction(
        doc.session(),
        connection(DeviceKind::Splice),
        vec![end(2, End::B), end(1, End::A)],
        [r(1), r(2)].into(),
    )
    .unwrap();
    assert_eq!(doc.session().project(), &before);
    assert!(!doc.session().is_dirty());
    assert_eq!(preview.ends(), &[end(1, End::A), end(2, End::B)]);
    commit(&mut doc, preview).unwrap();
    assert_eq!(doc.session().undo_len(), 1);
    let after = doc.session().project().clone();
    assert_eq!(after.device(d(200)).unwrap().kind(), DeviceKind::Splice);
    assert_eq!(
        after.conductor(c(1)).unwrap().endpoint(End::A),
        Some(t(200))
    );
    assert_eq!(after.conductor(c(1)).unwrap().endpoint(End::B), None);
    assert_eq!(
        after.conductor(c(2)).unwrap().endpoint(End::B),
        Some(t(200))
    );
    assert_eq!(after.conductor(c(3)), before.conductor(c(3)));
    assert_eq!(after.conductors().len(), before.conductors().len());
    assert_eq!(after.wire_number(c(1)), Some("W001"));
    assert_eq!(after.drawing().routes().len(), 0);
    let report = ContinuityReport::from_session(doc.session());
    assert!(report.connected(
        ContinuityNode::Conductor(c(1)),
        ContinuityNode::Conductor(c(2))
    ));
    assert_eq!(
        report.connections().device(d(200)).unwrap().kind,
        DeviceKind::Splice
    );
    assert_eq!(
        report
            .connections()
            .terminal(t(200))
            .unwrap()
            .connections
            .len(),
        2
    );
    doc.save().unwrap();
    assert_eq!(
        Document::open(JsonFile::new(&path))
            .unwrap()
            .session()
            .project(),
        &after
    );
    doc.undo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &before);
    assert_eq!(doc.session().project().drawing(), before.drawing());
    doc.redo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &after);
    assert!(!doc.session().is_dirty());
}
#[test]
fn occupied_duplicate_missing_ends_and_incomplete_or_foreign_route_approvals_reject() {
    let s = Session::new(fixture());
    let before = s.project().clone();
    let rev = s.revision();
    for (ends, routes) in [
        (vec![end(2, End::A)], BTreeSet::new()),
        (vec![end(1, End::A), end(1, End::A)], [r(1), r(2)].into()),
        (vec![end(999, End::A)], BTreeSet::new()),
        (vec![end(1, End::A)], [r(1)].into()),
        (vec![end(1, End::A)], [r(1), r(2), r(999)].into()),
        (vec![], [r(1)].into()),
        (vec![end(3, End::A); MAX_JUNCTION_ENDS + 1], BTreeSet::new()),
    ] {
        assert!(preview_junction(&s, connection(DeviceKind::Junction), ends, routes).is_err());
    }
    assert!(
        preview_junction(
            &s,
            connection(DeviceKind::Equipment),
            vec![],
            BTreeSet::new()
        )
        .is_err()
    );
    let many = Device::new(
        d(200),
        "Multi",
        [
            Terminal::new(t(200), "1").unwrap(),
            Terminal::new(t(201), "2").unwrap(),
        ],
    )
    .unwrap()
    .with_kind(DeviceKind::Junction);
    assert!(preview_junction(&s, many, vec![], BTreeSet::new()).is_err());
    assert_eq!(s.project(), &before);
    assert_eq!(s.revision(), rev);
}
#[test]
fn both_free_ends_remain_distinct_and_empty_drafts_are_explicit() {
    let dir = tempfile::tempdir().unwrap();
    let mut doc = Document::new(fixture(), JsonFile::new(dir.path().join("p.json")));
    let proposal = preview_junction(
        doc.session(),
        connection(DeviceKind::Junction),
        vec![end(3, End::B), end(3, End::A)],
        BTreeSet::new(),
    )
    .unwrap();
    commit(&mut doc, proposal).unwrap();
    let report = ConnectionReport::from_session(doc.session());
    let attached = &report.terminal(t(200)).unwrap().connections;
    assert_eq!(attached, &vec![end(3, End::A), end(3, End::B)]);
    assert_eq!(doc.session().project().drawing().routes().len(), 2);
    doc.undo(doc.session().revision()).unwrap();
    let proposal = preview_junction(
        doc.session(),
        connection(DeviceKind::Splice),
        vec![],
        BTreeSet::new(),
    )
    .unwrap();
    commit(&mut doc, proposal).unwrap();
    assert_eq!(
        ConnectionReport::from_session(doc.session())
            .terminal(t(200))
            .unwrap()
            .connections
            .len(),
        0
    );
}
#[test]
fn stale_proposals_and_late_failures_preserve_exact_checkpoint_and_redo() {
    let dir = tempfile::tempdir().unwrap();
    let mut doc = Document::new(fixture(), JsonFile::new(dir.path().join("p.json")));
    doc.save().unwrap();
    let proposal = preview_junction(
        doc.session(),
        connection(DeviceKind::Junction),
        vec![end(3, End::A)],
        BTreeSet::new(),
    )
    .unwrap();
    doc.execute(
        doc.session().revision(),
        Command::InsertConductor(Conductor::new(c(99), None, None)),
    )
    .unwrap();
    doc.undo(doc.session().revision()).unwrap();
    let before = doc.session().project().clone();
    let rev = doc.session().revision();
    let redo = doc.session().redo_len();
    assert!(commit(&mut doc, proposal).is_err());
    assert!(
        doc.execute_batch(
            rev,
            vec![
                Command::InsertDevice(connection(DeviceKind::Splice)),
                Command::SetTermination {
                    conductor: c(3),
                    end: End::A,
                    terminal: Some(t(200))
                },
                Command::RemoveDevice(d(999))
            ]
        )
        .is_err()
    );
    assert_eq!(doc.session().project(), &before);
    assert_eq!(doc.session().revision(), rev);
    assert_eq!(doc.session().redo_len(), redo);
    assert!(!doc.session().is_dirty());
    doc.redo(rev).unwrap();
    assert!(doc.session().project().conductor(c(99)).is_some());
}
#[test]
fn classification_never_shorts_terminals_and_survives_registered_label_edits() {
    let mut p = fixture();
    p.insert_device(
        Device::new(
            d(200),
            "S1",
            [
                Terminal::new(t(200), "1").unwrap(),
                Terminal::new(t(201), "2").unwrap(),
            ],
        )
        .unwrap()
        .with_kind(DeviceKind::Splice),
    )
    .unwrap();
    let mut s = Session::new(p);
    let before = ContinuityReport::from_session(&s);
    assert!(!before.connected(
        ContinuityNode::Terminal(t(200)),
        ContinuityNode::Terminal(t(201))
    ));
    for (target, property, value) in [
        (ObjectRef::Device(d(200)), PropertyId::Designation, "Rename"),
        (ObjectRef::Terminal(t(200)), PropertyId::TerminalNumber, "X"),
    ] {
        s.execute(
            s.revision(),
            Command::SetProperty {
                target,
                property,
                value: PropertyValue::Text(value.into()),
            },
        )
        .unwrap();
        assert_eq!(
            s.project().device(d(200)).unwrap().kind(),
            DeviceKind::Splice
        );
    }
    s.undo(s.revision()).unwrap();
    s.undo(s.revision()).unwrap();
    assert_eq!(
        s.project().device(d(200)).unwrap().kind(),
        DeviceKind::Splice
    );
}
#[test]
fn strict_classification_capabilities_and_explicit_inventory_preserve_legacy_outputs() {
    let mut p = fixture();
    let old = encode_project(&p).unwrap();
    assert!(p.devices().all(|d| d.kind() == DeviceKind::Equipment));
    p.insert_device(connection(DeviceKind::Junction)).unwrap();
    let text = encode_project(&p).unwrap();
    let raw: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(raw["schema_version"], 24);
    assert_eq!(decode_project(&text).unwrap(), p);
    let index = raw["devices"]
        .as_array()
        .unwrap()
        .iter()
        .position(|v| v["id"] == d(200).to_string())
        .unwrap();
    for version in [3, 4, 13, 21, 22, 23, 32] {
        let mut bad = raw.clone();
        bad["schema_version"] = json!(version);
        assert!(decode_project(&bad.to_string()).is_err());
    }
    for value in [json!(null), json!("dot"), json!({}), json!(3)] {
        let mut bad = raw.clone();
        bad["devices"][index]["kind"] = value;
        assert!(decode_project(&bad.to_string()).is_err());
    }
    let s = Session::new(p.clone());
    let report = ConnectionReport::from_session(&s);
    let csv = encode_current_device_inventory_csv(&s, &report).unwrap();
    assert!(csv.starts_with("\"format_version\",\"project_id\",\"device_id\",\"device_kind\",\"designation\",\"terminal_id\",\"terminal_number\"\n"));
    assert!(csv.contains("\"junction\",\"-J1\""));
    assert_eq!(csv.lines().count(), 3);
    assert!(encode_current_device_inventory_csv(&Session::new(p.clone()), &report).is_err());
    assert_eq!(encode_device_inventory_csv(&report), csv);
    p.remove_device(d(200)).unwrap();
    assert_eq!(encode_project(&p).unwrap(), old);
    p.insert_device(connection(DeviceKind::Equipment)).unwrap();
    let before = ConnectionReport::from_session(&Session::new(p));
    for kind in [
        ConnectionCsvKind::WireList,
        ConnectionCsvKind::TerminalTable,
        ConnectionCsvKind::CableSchedule,
    ] {
        assert_eq!(
            encode_connection_csv(&report, kind),
            encode_connection_csv(&before, kind)
        );
    }
}
