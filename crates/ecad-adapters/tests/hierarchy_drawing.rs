//! Coordinated hierarchy overview/detail, exact history, reference guards and project v27.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use serde_json::{Value, json};
#[path = "../../ecad-domain/tests/support/hierarchy_fixture.rs"]
mod fixture;
use fixture::*;
#[test]
fn overview_and_detail_share_actual_cables_and_terminals_without_copying_physical_objects() {
    let mut s = Session::new(fixture());
    let original = s.project().clone();
    let expected = vec![
        point(30000, 32000),
        point(60000, 32000),
        point(120000, 32000),
    ];
    assert_eq!(
        s.project()
            .hierarchy_cable_points(sheet(1), cable(1))
            .unwrap(),
        expected
    );
    s.execute(
        s.revision(),
        Command::SetTermination {
            conductor: wire(2),
            end: End::B,
            terminal: Some(terminal(22)),
        },
    )
    .unwrap();
    assert_eq!(
        s.project().hierarchy_drawings(),
        original.hierarchy_drawings()
    );
    let report = ConnectionReport::from_session(&s);
    assert_eq!(report.conductors().len(), 2);
    assert_eq!(
        report.conductor(wire(2)).unwrap().endpoints[1],
        Some(terminal(22))
    );
    assert_eq!(
        s.project().drawing().routes().cloned().collect::<Vec<_>>(),
        original.drawing().routes().cloned().collect::<Vec<_>>()
    );
    assert_eq!(
        decode_project(&encode_project(s.project()).unwrap()).unwrap(),
        *s.project()
    );
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &original);
    let c = Cable::new(
        cable(1),
        "Renamed cable",
        CableEndpoint::Device(device(1)),
        CableEndpoint::Subsystem(sub(10)),
        [wire(1), wire(2)],
    )
    .unwrap();
    let preview = preview_cable_assignment(&s, c, Default::default()).unwrap();
    assert_eq!(
        preview.candidate().hierarchy_drawings(),
        original.hierarchy_drawings()
    );
    s.execute(
        s.revision(),
        Command::ReplaceCables(
            [(
                cable(1),
                Some(preview.candidate().cable(cable(1)).unwrap().clone()),
            )]
            .into(),
        ),
    )
    .unwrap();
    assert_eq!(s.project().conductors().len(), 2);
    assert_eq!(
        s.project()
            .hierarchy_cable_points(sheet(1), cable(1))
            .unwrap(),
        expected
    );
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &original);
}
#[test]
fn layouts_links_and_electrical_reorganization_reject_dangling_wrong_scope_and_overflow_references()
{
    let mut p = fixture();
    let original = p.clone();
    assert!(p.remove_sheet(sheet(2)).is_err());
    assert!(p.remove_cable(cable(1)).is_err());
    assert!(p.remove_device(device(1)).is_err());
    assert!(p.remove_port(port(1)).is_err());
    assert!(p.set_device_subsystem(device(1), Some(sub(20))).is_err());
    assert_eq!(p, original);
    {
        let mut bad = p.hierarchy_drawings()[&sheet(1)].clone();
        bad.details.insert(sub(10), sheet(3));
        assert!(
            p.replace_hierarchy_drawings([(sheet(1), Some(bad))].into())
                .is_err()
        );
        assert_eq!(p, original);
    }
    let mut bad = p.hierarchy_drawings()[&sheet(1)].clone();
    bad.continuations.get_mut(&port(1)).unwrap().port = port(2);
    assert!(
        p.replace_hierarchy_drawings([(sheet(1), Some(bad))].into())
            .is_err()
    );
    assert_eq!(p, original);
    let mut bad = p.hierarchy_drawings()[&sheet(1)].clone();
    bad.nodes
        .insert(HierarchyNode::Device(device(2)), point(0, 0));
    assert!(
        p.replace_hierarchy_drawings([(sheet(1), Some(bad))].into())
            .is_err()
    );
    let mut bad = p.hierarchy_drawings()[&sheet(1)].clone();
    bad.nodes
        .insert(HierarchyNode::Device(device(1)), point(i64::MAX, 0));
    assert!(
        p.replace_hierarchy_drawings([(sheet(1), Some(bad))].into())
            .is_err()
    );
    assert_eq!(p, original);
    let mut changed = p.sheet(sheet(1)).unwrap().clone();
    changed.kind = SheetKind::Cover;
    changed.placement = None;
    assert!(p.replace_sheet(changed).is_err());
    assert_eq!(p, original);
}
#[test]
fn captured_layout_noops_exact_undo_rollback_and_offline_saved_identity_are_coherent() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("hierarchy.json");
    let mut doc = Document::new(fixture(), JsonFile::new(&path));
    doc.save().unwrap();
    let original = doc.session().project().clone();
    let mut layout = original.hierarchy_drawings()[&sheet(1)].clone();
    layout
        .nodes
        .insert(HierarchyNode::Subsystem(sub(10)), point(150000, 25000));
    let preview = preview_hierarchy(
        doc.session(),
        HierarchyEdit::Drawings([(sheet(1), Some(layout.clone()))].into()),
    )
    .unwrap();
    let apply = |doc: &mut Document<JsonFile>, proposal: HierarchyPreview| {
        ActionDispatcher::default().invoke(
            &ActionRegistry::builtins(),
            ActionInvocation {
                input_id: InputId::new(1).unwrap(),
                action: ActionId::new("project.hierarchy.edit").unwrap(),
                source: InvocationSource::Menu,
                repeat: false,
                context: ActionContext::for_session(doc.session()),
                parameters: ActionParameters::Hierarchy(Box::new(proposal)),
            },
            Some(doc),
        )
    };
    apply(&mut doc, preview).unwrap();
    doc.undo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &original);
    assert!(!doc.session().is_dirty());
    let rev = doc.session().revision();
    let redo = doc.session().redo_len();
    let same = preview_hierarchy(
        doc.session(),
        HierarchyEdit::Drawings(
            [(
                sheet(1),
                Some(original.hierarchy_drawings()[&sheet(1)].clone()),
            )]
            .into(),
        ),
    )
    .unwrap();
    apply(&mut doc, same).unwrap();
    assert_eq!(doc.session().revision(), rev);
    assert_eq!(doc.session().redo_len(), redo);
    let stale = preview_hierarchy(
        doc.session(),
        HierarchyEdit::Drawings([(sheet(1), Some(layout.clone()))].into()),
    )
    .unwrap();
    doc.redo(doc.session().revision()).unwrap();
    doc.undo(doc.session().revision()).unwrap();
    assert!(apply(&mut doc, stale).is_err());
    assert!(
        doc.execute_batch(
            doc.session().revision(),
            vec![
                Command::HierarchyDrawings([(sheet(1), Some(layout))].into()),
                Command::RemoveDevice(device(999))
            ]
        )
        .is_err()
    );
    assert_eq!(doc.session().project(), &original);
    assert_eq!(
        Document::open(JsonFile::new(&path))
            .unwrap()
            .session()
            .project(),
        &original
    );
}
#[test]
fn v27_strict_layouts_keep_old_canonical_electrical_bodies_and_exports() {
    let p = fixture();
    let text = encode_project(&p).unwrap();
    let raw: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(raw["schema_version"], 27);
    assert_eq!(
        encode_project(&decode_project(&text).unwrap()).unwrap(),
        text
    );
    for version in [13, 25, 26, 32] {
        let mut bad = raw.clone();
        bad["schema_version"] = json!(version);
        assert!(decode_project(&bad.to_string()).is_err());
    }
    for value in [
        json!(null),
        json!([{"sheet":sheet(1).to_string(),"scope":null,"nodes":[],"cables":[],"details":[],"continuations":[],"unknown":true}]),
    ] {
        let mut bad = raw.clone();
        bad["hierarchy"] = value;
        assert!(decode_project(&bad.to_string()).is_err());
    }
    let mut duplicate = raw.clone();
    let row = duplicate["hierarchy"][0].clone();
    duplicate["hierarchy"].as_array_mut().unwrap().push(row);
    assert!(decode_project(&duplicate.to_string()).is_err());
    let mut shuffled = raw.clone();
    shuffled["hierarchy"].as_array_mut().unwrap().reverse();
    assert_eq!(
        encode_project(&decode_project(&shuffled.to_string()).unwrap()).unwrap(),
        text
    );
    let mut legacy = p.clone();
    legacy
        .replace_hierarchy_drawings(
            p.hierarchy_drawings()
                .keys()
                .map(|id| (*id, None))
                .collect(),
        )
        .unwrap();
    let old = encode_project(&legacy).unwrap();
    assert!(
        serde_json::from_str::<Value>(&old)
            .unwrap()
            .get("hierarchy")
            .is_none()
    );
    let before = ConnectionReport::from_session(&Session::new(p));
    let after = ConnectionReport::from_session(&Session::new(legacy));
    for kind in [
        ConnectionCsvKind::WireList,
        ConnectionCsvKind::TerminalTable,
        ConnectionCsvKind::CableSchedule,
    ] {
        assert_eq!(
            encode_connection_csv(&before, kind),
            encode_connection_csv(&after, kind)
        );
    }
}
#[path = "hierarchy_drawing/reuse.rs"]
mod reuse;

#[test]
fn classified_overview_cables_round_trip_and_require_a_class_aware_reader() {
    let original = fixture();
    let mut file: Value = serde_json::from_str(&encode_project(&original).unwrap()).unwrap();
    file["cables"][0]["class"] = json!("SDI / Video");
    assert!(decode_project(&file.to_string()).is_err());
    file["schema_version"] = json!(32);
    let project = decode_project(&file.to_string()).unwrap();
    assert_eq!(project.cable(cable(1)).unwrap().class(), "SDI / Video");
    assert_eq!(
        decode_project(&encode_project(&project).unwrap()).unwrap(),
        project
    );
}
