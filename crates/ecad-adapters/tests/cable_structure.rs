//! Physical cable construction, explicit screen continuity and exact reviewed history.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use serde_json::{Value, json};
fn c(n: u128) -> ConductorId {
    ConductorId::new(n).unwrap()
}
fn t(n: u128) -> TerminalId {
    TerminalId::new(n).unwrap()
}
fn d(n: u128) -> DeviceId {
    DeviceId::new(n).unwrap()
}
fn cable(n: u128) -> CableId {
    CableId::new(n).unwrap()
}
fn pair(n: u128, a: u128, b: u128) -> CablePair {
    CablePair::new(PairId::new(n).unwrap(), [c(a), c(b)]).unwrap()
}
fn shield(n: u128, cores: &[u128]) -> CableShield {
    CableShield::new(ShieldId::new(n).unwrap(), cores.iter().copied().map(c)).unwrap()
}
fn bond(n: u128, s: u128, end: End, terminal: u128) -> ScreenBond {
    ScreenBond::new(
        ScreenBondId::new(n).unwrap(),
        ShieldId::new(s).unwrap(),
        end,
        t(terminal),
    )
}
fn structure() -> CableStructure {
    CableStructure::new(
        [pair(1, 2, 1)],
        [shield(1, &[1, 2]), shield(2, &[2, 3])],
        [bond(1, 1, End::A, 11), bond(2, 1, End::B, 21)],
    )
    .unwrap()
}
fn fixture() -> Project {
    let mut p = Project::new(ProjectId::new(1).unwrap());
    for n in 1..=3 {
        p.insert_device(
            Device::new(
                d(n),
                format!("D{n}"),
                [
                    Terminal::new(t(n * 10 + 1), "1").unwrap(),
                    Terminal::new(t(n * 10 + 2), "2").unwrap(),
                ],
            )
            .unwrap(),
        )
        .unwrap();
    }
    for n in 1..=3 {
        p.insert_conductor(Conductor::new(
            c(n),
            if n == 3 { Some(t(11)) } else { None },
            None,
        ))
        .unwrap();
    }
    p.set_wire_number(c(3), Some("DRAIN-1".into())).unwrap();
    p.insert_cable(
        Cable::new(
            cable(1),
            "C1",
            CableEndpoint::Device(d(1)),
            CableEndpoint::Device(d(2)),
            [c(1), c(2), c(3)],
        )
        .unwrap(),
    )
    .unwrap();
    p
}
fn commit(
    doc: &mut Document<JsonFile>,
    preview: CablePreview,
) -> Result<ActionOutcome, ActionDispatchError<ProjectFileError>> {
    ActionDispatcher::default().invoke(
        &ActionRegistry::builtins(),
        ActionInvocation {
            input_id: InputId::new(1).unwrap(),
            action: ActionId::new("project.cables.edit").unwrap(),
            source: InvocationSource::Menu,
            repeat: false,
            context: ActionContext::for_session(doc.session()),
            parameters: ActionParameters::Cable(Box::new(preview)),
        },
        Some(doc),
    )
}
#[test]
fn pair_and_coverage_do_not_conduct_but_screen_ports_bonds_and_real_drain_ends_do() {
    let mut s = Session::new(fixture());
    let original = s.project().clone();
    let unbonded = CableStructure::new(
        [pair(1, 1, 2)],
        [shield(1, &[1, 2]), shield(2, &[2, 3])],
        [],
    )
    .unwrap();
    s.execute(
        s.revision(),
        Command::SetCableStructure {
            cable: cable(1),
            structure: unbonded,
        },
    )
    .unwrap();
    let r = ContinuityReport::from_session(&s);
    let port = |screen, end| ContinuityNode::ScreenPort {
        cable: cable(1),
        shield: ShieldId::new(screen).unwrap(),
        end,
    };
    assert!(r.connected(port(1, End::A), port(1, End::B)));
    assert!(!r.connected(port(1, End::A), port(2, End::A)));
    assert!(!r.connected(
        ContinuityNode::Conductor(c(1)),
        ContinuityNode::Conductor(c(2))
    ));
    assert!(!r.connected(port(1, End::A), ContinuityNode::Conductor(c(3))));
    s.execute(
        s.revision(),
        Command::SetCableStructure {
            cable: cable(1),
            structure: structure(),
        },
    )
    .unwrap();
    let r = ContinuityReport::from_session(&s);
    assert!(r.connected(
        ContinuityNode::Terminal(t(11)),
        ContinuityNode::Terminal(t(21))
    ));
    assert!(r.connected(port(1, End::B), ContinuityNode::Conductor(c(3))));
    assert!(!r.connected(port(1, End::A), ContinuityNode::Conductor(c(1))));
    assert_eq!(r.connections().conductors().len(), 3);
    assert_eq!(
        s.project().conductors().cloned().collect::<Vec<_>>(),
        original.conductors().cloned().collect::<Vec<_>>()
    );
    assert_eq!(s.project().drawing(), original.drawing());
    assert_eq!(s.project().wire_number(c(3)), Some("DRAIN-1"));
}
#[test]
fn strict_groups_bonds_and_endpoint_ownership_reject_atomically() {
    assert!(CablePair::new(PairId::new(1).unwrap(), [c(1), c(1)]).is_err());
    assert!(CableShield::new(ShieldId::new(1).unwrap(), []).is_err());
    assert!(CableShield::new(ShieldId::new(1).unwrap(), [c(1), c(1)]).is_err());
    assert!(CableStructure::new([pair(1, 1, 2), pair(2, 2, 3)], [], []).is_err());
    assert!(CableStructure::new([], [], [bond(1, 1, End::A, 11)]).is_err());
    assert!(
        CableStructure::new(
            [],
            [shield(1, &[1])],
            [bond(1, 1, End::A, 11), bond(2, 1, End::A, 11)]
        )
        .is_err()
    );
    assert!(CableStructure::new([], [shield(1, &[1]), shield(1, &[2])], []).is_err());
    let mut p = fixture();
    let before = p.clone();
    for invalid in [
        CableStructure::new([pair(1, 1, 99)], [], []).unwrap(),
        CableStructure::new([], [shield(1, &[99])], []).unwrap(),
        CableStructure::new([], [shield(1, &[1])], [bond(1, 1, End::A, 21)]).unwrap(),
        CableStructure::new([], [shield(1, &[1])], [bond(1, 1, End::B, 999)]).unwrap(),
    ] {
        assert!(p.set_cable_structure(cable(1), invalid).is_err());
        assert_eq!(p, before);
    }
    p.set_cable_structure(
        cable(1),
        CableStructure::new(
            [],
            [shield(1, &[1])],
            [bond(1, 1, End::A, 11), bond(2, 1, End::A, 12)],
        )
        .unwrap(),
    )
    .unwrap();
    p.validate().unwrap();
}
#[test]
fn grouping_transfers_and_overview_changes_retain_or_reject_structure_without_silent_repairs() {
    let mut p = fixture();
    p.set_cable_structure(cable(1), structure()).unwrap();
    p.insert_cable(
        Cable::new(
            cable(2),
            "C2",
            CableEndpoint::Device(d(1)),
            CableEndpoint::Device(d(2)),
            [],
        )
        .unwrap(),
    )
    .unwrap();
    let mut s = Session::new(p);
    let before = s.project().clone();
    let target = Cable::new(
        cable(2),
        "C2",
        CableEndpoint::Device(d(1)),
        CableEndpoint::Device(d(2)),
        [c(2)],
    )
    .unwrap();
    assert!(preview_cable_assignment(&s, target, [c(2)].into()).is_err());
    let released = Cable::new(
        cable(1),
        "C1",
        CableEndpoint::Device(d(1)),
        CableEndpoint::Device(d(2)),
        [c(1), c(3)],
    )
    .unwrap();
    assert!(preview_cable_assignment(&s, released, Default::default()).is_err());
    // The core attachments are free at B; the explicit screen bond still restricts B.
    let moved = Cable::new(
        cable(1),
        "C1",
        CableEndpoint::Device(d(1)),
        CableEndpoint::Device(d(3)),
        [c(1), c(2), c(3)],
    )
    .unwrap();
    assert!(preview_cable_assignment(&s, moved, Default::default()).is_err());
    assert!(preview_cable_removal(&s, cable(1)).is_err());
    assert_eq!(s.project(), &before);
    s.execute_batch(
        s.revision(),
        vec![
            Command::SetCableStructure {
                cable: cable(1),
                structure: Default::default(),
            },
            Command::RemoveCable(cable(1)),
        ],
    )
    .unwrap();
    assert_eq!(s.project().conductors().len(), 3);
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
}
#[test]
fn closed_reviews_preserve_exact_history_noops_checkpoints_rollback_and_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("structure.json");
    let mut doc = Document::new(fixture(), JsonFile::new(&path));
    doc.save().unwrap();
    let before = doc.session().project().clone();
    let p = preview_cable_structure(doc.session(), cable(1), structure()).unwrap();
    assert_eq!(doc.session().project(), &before);
    commit(&mut doc, p).unwrap();
    doc.save().unwrap();
    let installed = doc.session().project().clone();
    doc.execute(
        doc.session().revision(),
        Command::SetProperty {
            target: ObjectRef::Cable(cable(1)),
            property: PropertyId::Designation,
            value: PropertyValue::Text("Renamed cable".into()),
        },
    )
    .unwrap();
    assert_eq!(
        doc.session().project().cable(cable(1)).unwrap().structure(),
        &structure()
    );
    doc.undo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &installed);

    let remove = preview_cable_structure(doc.session(), cable(1), Default::default()).unwrap();
    commit(&mut doc, remove).unwrap();
    doc.undo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &installed);
    assert!(!doc.session().is_dirty());
    let rev = doc.session().revision();
    let redo = doc.session().redo_len();
    let same = preview_cable_structure(doc.session(), cable(1), structure()).unwrap();
    commit(&mut doc, same).unwrap();
    assert_eq!(doc.session().revision(), rev);
    assert_eq!(doc.session().redo_len(), redo);
    let stale = preview_cable_structure(doc.session(), cable(1), Default::default()).unwrap();
    doc.redo(doc.session().revision()).unwrap();
    doc.undo(doc.session().revision()).unwrap();
    assert!(commit(&mut doc, stale).is_err());
    assert!(
        doc.execute_batch(
            doc.session().revision(),
            vec![
                Command::SetCableStructure {
                    cable: cable(1),
                    structure: Default::default()
                },
                Command::RemoveDevice(d(999))
            ]
        )
        .is_err()
    );
    assert_eq!(doc.session().project(), &installed);
    assert_eq!(
        Document::open(JsonFile::new(&path))
            .unwrap()
            .session()
            .project(),
        &installed
    );
}
#[test]
fn v26_storage_and_explicit_structure_csv_keep_legacy_bytes_and_strict_capabilities() {
    let mut p = fixture();
    let legacy = encode_project(&p).unwrap();
    let old_report = ConnectionReport::from_session(&Session::new(p.clone()));
    p.set_cable_structure(cable(1), structure()).unwrap();
    let text = encode_project(&p).unwrap();
    let raw: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(raw["schema_version"], 26);
    assert_eq!(decode_project(&text).unwrap(), p);
    assert_eq!(
        encode_project(&decode_project(&text).unwrap()).unwrap(),
        text
    );
    for version in [3, 4, 13, 25, 32] {
        let mut bad = raw.clone();
        bad["schema_version"] = json!(version);
        assert!(decode_project(&bad.to_string()).is_err());
    }
    for bad_structure in [
        json!(null),
        json!({"pairs":[],"shields":[],"bonds":[],"unknown":true}),
        json!({"pairs":[],"shields":[{"id":format!("{:032x}",1),"cores":[]}],"bonds":[]}),
    ] {
        let mut bad = raw.clone();
        bad["cables"][0]["structure"] = bad_structure;
        assert!(decode_project(&bad.to_string()).is_err());
    }
    let mut bad = raw.clone();
    bad["cables"][0]["structure"]["bonds"][0]["end"] = json!("c");
    assert!(decode_project(&bad.to_string()).is_err());
    let mut shuffled = raw.clone();
    shuffled["cables"][0]["structure"]["pairs"][0]["cores"]
        .as_array_mut()
        .unwrap()
        .reverse();
    shuffled["cables"][0]["structure"]["shields"]
        .as_array_mut()
        .unwrap()
        .reverse();
    assert_eq!(
        encode_project(&decode_project(&shuffled.to_string()).unwrap()).unwrap(),
        text
    );
    let mut s = Session::new(p);
    let report = ConnectionReport::from_session(&s);
    let csv = encode_current_cable_structure_csv(&s, &report).unwrap();
    assert_eq!(csv.lines().count(), 13);
    assert!(csv.contains("\"screen_port\""));
    assert!(csv.contains("\"screen_bond\""));
    assert!(csv.contains("\"pair_member\""));
    for kind in [
        ConnectionCsvKind::WireList,
        ConnectionCsvKind::TerminalTable,
        ConnectionCsvKind::CableSchedule,
    ] {
        assert_eq!(
            encode_connection_csv(&report, kind),
            encode_connection_csv(&old_report, kind)
        );
    }
    s.execute(
        s.revision(),
        Command::SetCableStructure {
            cable: cable(1),
            structure: Default::default(),
        },
    )
    .unwrap();
    assert!(encode_current_cable_structure_csv(&s, &report).is_err());
    assert_eq!(encode_cable_structure_csv(&report), csv);
    assert_eq!(encode_project(s.project()).unwrap(), legacy);
}
#[path = "cable_structure/reuse.rs"]
mod reuse;
