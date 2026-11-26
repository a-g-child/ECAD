//! Real installed connections, scope/ref guards, exact history and versioned physical output.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use serde_json::{Value, json};
#[path = "terminal_bridges/reuse.rs"]
mod reuse;
fn d(n: u128) -> DeviceId {
    DeviceId::new(n).unwrap()
}
fn t(n: u128) -> TerminalId {
    TerminalId::new(n).unwrap()
}
fn b(n: u128) -> TerminalBridgeId {
    TerminalBridgeId::new(n).unwrap()
}
fn body(n: u128, members: &[u128]) -> TerminalBridge {
    TerminalBridge::new(b(n), None, members.iter().copied().map(t)).unwrap()
}
fn fixture() -> Project {
    let mut p = Project::new(ProjectId::new(1).unwrap());
    for n in 1..=3 {
        p.insert_device(
            Device::new(d(n), format!("D{n}"), [Terminal::new(t(n), "1").unwrap()]).unwrap(),
        )
        .unwrap();
    }
    p.insert_conductor(Conductor::new(
        ConductorId::new(1).unwrap(),
        Some(t(1)),
        None,
    ))
    .unwrap();
    p.set_wire_number(ConductorId::new(1).unwrap(), Some("W001".into()))
        .unwrap();
    p
}
fn commit(
    doc: &mut Document<JsonFile>,
    proposal: TerminalBridgePreview,
) -> Result<ActionOutcome, ActionDispatchError<ProjectFileError>> {
    ActionDispatcher::default().invoke(
        &ActionRegistry::builtins(),
        ActionInvocation {
            input_id: InputId::new(1).unwrap(),
            action: ActionId::new("project.terminal_bridges.edit").unwrap(),
            source: InvocationSource::Menu,
            repeat: false,
            context: ActionContext::for_session(doc.session()),
            parameters: ActionParameters::TerminalBridge(Box::new(proposal)),
        },
        Some(doc),
    )
}
#[test]
fn installed_groups_do_not_create_wires_and_redundant_bridges_retain_independent_identities() {
    let mut s = Session::new(fixture());
    let before = s.project().clone();
    s.execute(
        s.revision(),
        Command::InsertTerminalBridge(body(1, &[2, 1])),
    )
    .unwrap();
    let report = ContinuityReport::from_session(&s);
    assert!(report.connected(
        ContinuityNode::Terminal(t(1)),
        ContinuityNode::Terminal(t(2))
    ));
    assert!(!report.connected(
        ContinuityNode::Terminal(t(1)),
        ContinuityNode::Terminal(t(3))
    ));
    assert_eq!(report.connections().terminal_bridges().len(), 1);
    assert_eq!(
        s.project().conductors().cloned().collect::<Vec<_>>(),
        before.conductors().cloned().collect::<Vec<_>>()
    );
    assert_eq!(s.project().drawing(), before.drawing());
    assert_eq!(
        s.project().wire_number(ConductorId::new(1).unwrap()),
        Some("W001")
    );
    s.execute(
        s.revision(),
        Command::InsertTerminalBridge(body(2, &[1, 2])),
    )
    .unwrap();
    s.execute(s.revision(), Command::RemoveTerminalBridge(b(1)))
        .unwrap();
    assert!(ContinuityReport::from_session(&s).connected(
        ContinuityNode::Terminal(t(1)),
        ContinuityNode::Terminal(t(2))
    ));
    s.execute(s.revision(), Command::RemoveTerminalBridge(b(2)))
        .unwrap();
    assert_eq!(s.project(), &before);
    assert!(!report.is_current(&s));
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project().terminal_bridge(b(2)), Some(&body(2, &[1, 2])));
}
#[test]
fn scope_changes_and_referenced_deletion_fail_atomically_and_members_are_strict() {
    assert!(TerminalBridge::new(b(1), None, []).is_err());
    assert!(TerminalBridge::new(b(1), None, [t(1)]).is_err());
    assert!(TerminalBridge::new(b(1), None, [t(1), t(1)]).is_err());
    let mut p = fixture();
    p.insert_terminal_bridge(body(1, &[1, 2])).unwrap();
    let before = p.clone();
    assert!(p.insert_terminal_bridge(body(1, &[1, 3])).is_err());
    assert!(p.insert_terminal_bridge(body(2, &[1, 99])).is_err());
    assert!(p.remove_device(d(2)).is_err());
    assert_eq!(p, before);
    let scope = SubsystemId::new(5).unwrap();
    p.insert_subsystem(Subsystem::new(scope, "Nested", None).unwrap())
        .unwrap();
    let before = p.clone();
    assert!(p.set_device_subsystem(d(2), Some(scope)).is_err());
    assert_eq!(p, before);
    assert!(
        p.replace_terminal_bridge(TerminalBridge::new(b(1), Some(scope), [t(1), t(2)]).unwrap())
            .is_err()
    );
    assert_eq!(p, before);
    p.remove_terminal_bridge(b(1)).unwrap();
    p.set_device_subsystem(d(2), Some(scope)).unwrap();
    let before = p.clone();
    assert!(p.insert_terminal_bridge(body(2, &[1, 2])).is_err());
    assert_eq!(p, before);
}
#[test]
fn captured_create_replace_remove_roundtrip_with_exact_noop_undo_and_stale_guards() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bridges.json");
    let mut doc = Document::new(fixture(), JsonFile::new(&path));
    doc.save().unwrap();
    let original = doc.session().project().clone();
    let proposal =
        preview_terminal_bridge(doc.session(), TerminalBridgeEdit::Insert(body(1, &[1, 2])))
            .unwrap();
    assert_eq!(doc.session().project(), &original);
    commit(&mut doc, proposal).unwrap();
    let installed = doc.session().project().clone();
    doc.save().unwrap();
    let proposal =
        preview_terminal_bridge(doc.session(), TerminalBridgeEdit::Replace(body(1, &[2, 3])))
            .unwrap();
    commit(&mut doc, proposal).unwrap();
    doc.undo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &installed);
    assert!(!doc.session().is_dirty());
    let rev = doc.session().revision();
    let redo = doc.session().redo_len();
    let proposal =
        preview_terminal_bridge(doc.session(), TerminalBridgeEdit::Replace(body(1, &[1, 2])))
            .unwrap();
    commit(&mut doc, proposal).unwrap();
    assert_eq!(doc.session().revision(), rev);
    assert_eq!(doc.session().redo_len(), redo);
    let stale = preview_terminal_bridge(doc.session(), TerminalBridgeEdit::Remove(b(1))).unwrap();
    doc.redo(doc.session().revision()).unwrap();
    doc.undo(doc.session().revision()).unwrap();
    assert!(commit(&mut doc, stale).is_err());
    assert!(
        doc.execute_batch(
            doc.session().revision(),
            vec![
                Command::ReplaceTerminalBridge(body(1, &[1, 3])),
                Command::RemoveDevice(d(999))
            ]
        )
        .is_err()
    );
    assert_eq!(doc.session().project(), &installed);
    let proposal =
        preview_terminal_bridge(doc.session(), TerminalBridgeEdit::Remove(b(1))).unwrap();
    commit(&mut doc, proposal).unwrap();
    assert_eq!(doc.session().project(), &original);
    doc.undo(doc.session().revision()).unwrap();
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
fn strict_v25_and_explicit_bridge_csv_preserve_old_canonical_formats() {
    let mut p = fixture();
    let old = encode_project(&p).unwrap();
    let old_report = ConnectionReport::from_session(&Session::new(p.clone()));
    p.insert_terminal_bridge(body(1, &[2, 1, 3])).unwrap();
    let text = encode_project(&p).unwrap();
    let raw: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(raw["schema_version"], 25);
    assert_eq!(decode_project(&text).unwrap(), p);
    for version in [3, 4, 13, 24, 32] {
        let mut bad = raw.clone();
        bad["schema_version"] = json!(version);
        assert!(decode_project(&bad.to_string()).is_err());
    }
    for members in [
        json!([]),
        json!([t(1).to_string()]),
        json!([t(1).to_string(), t(1).to_string()]),
        json!([t(1).to_string(), t(99).to_string()]),
    ] {
        let mut bad = raw.clone();
        bad["terminal_bridges"][0]["terminals"] = members;
        assert!(decode_project(&bad.to_string()).is_err());
    }
    let mut bad = raw.clone();
    bad["terminal_bridges"] = json!(null);
    assert!(decode_project(&bad.to_string()).is_err());
    let mut bad = raw.clone();
    let duplicate = bad["terminal_bridges"][0].clone();
    bad["terminal_bridges"]
        .as_array_mut()
        .unwrap()
        .push(duplicate);
    assert!(decode_project(&bad.to_string()).is_err());
    let mut shuffled = raw.clone();
    shuffled["terminal_bridges"][0]["terminals"]
        .as_array_mut()
        .unwrap()
        .reverse();
    assert_eq!(
        encode_project(&decode_project(&shuffled.to_string()).unwrap()).unwrap(),
        text
    );
    let mut s = Session::new(p.clone());
    let report = ConnectionReport::from_session(&s);
    let csv = encode_current_terminal_bridges_csv(&s, &report).unwrap();
    assert_eq!(csv.lines().count(), 4);
    assert!(csv.starts_with("\"format_version\",\"project_id\",\"terminal_bridge_id\""));
    assert!(csv.contains(&b(1).to_string()));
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
    s.execute(s.revision(), Command::RemoveTerminalBridge(b(1)))
        .unwrap();
    s.undo(s.revision()).unwrap();
    assert!(encode_current_terminal_bridges_csv(&s, &report).is_err());
    assert_eq!(encode_terminal_bridges_csv(&report), csv);
    p.remove_terminal_bridge(b(1)).unwrap();
    assert_eq!(encode_project(&p).unwrap(), old);
}
