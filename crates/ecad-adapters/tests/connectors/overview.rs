//! A three-pin XLR detail and independent one-contact overview share explicit assignments.
use super::*;

#[test]
fn single_contact_xlr_overview_accepts_mismatch_and_round_trips_conversions() {
    let mut p = support::project();
    let terminal = |n| TerminalId::new(n).unwrap();
    let device = |n| DeviceId::new(n).unwrap();
    for n in 1..=4 {
        let count = if n <= 2 { 3 } else { 1 };
        p.insert_device(
            Device::new(
                device(n),
                format!("X{n}"),
                (1..=count).map(|i| Terminal::new(terminal(10 * n + i), i.to_string()).unwrap()),
            )
            .unwrap(),
        )
        .unwrap();
    }
    let pin = SymbolPinId::new(1).unwrap();
    let pos = DrawingPoint { x: 5000, y: 3000 };
    p.insert_symbol_revision(Arc::new(
        SymbolRevision::new(
            support::pin(),
            "Single contact".into(),
            vec![vec![Default::default(), pos]],
            vec![SymbolPin {
                id: pin,
                label: "1".into(),
                position: pos,
            }],
        )
        .unwrap(),
    ))
    .unwrap();
    for n in [3, 4] {
        let mut s = support::representation(
            n,
            n,
            DrawingPoint {
                x: n as i64 * 25000,
                y: 0,
            },
        );
        s.pins.retain(|id, _| *id == pin);
        p.insert_symbol_representation(s).unwrap();
    }
    let dir = tempfile::tempdir().unwrap();
    let mut d = Document::new(p, JsonFile::new(dir.path().join("overview.json")));
    let ends = [sid(3), sid(4)];
    let points = ends
        .map(|s| d.session().project().cable_attachment_position(s).unwrap())
        .to_vec();
    preview_overview_cable(d.session(), view(1), ends, cable(), "W1".into(), None)
        .unwrap()
        .with_cable_path(d.session(), ends[0], points.clone())
        .unwrap()
        .commit(&mut d)
        .unwrap();
    // A cable can be the grabbed member of a group only when both endpoint symbols travel.
    let cable_target = ObjectRef::Cable(cable());
    let dest = points[0]
        .translated(DrawingPoint { x: 1000, y: 2000 })
        .unwrap();
    let placement = MovePlacement::Exact(dest);
    assert!(matches!(
        preview_move(d.session(), [cable_target, ObjectRef::Symbol(ends[0])], cable_target, placement),
        Err(MovePreviewError::Layout(LayoutError::UncarriedCable(id))) if id == cable()
    ));
    preview_move(
        d.session(),
        [
            cable_target,
            ObjectRef::Symbol(ends[0]),
            ObjectRef::Symbol(ends[1]),
        ],
        cable_target,
        placement,
    )
    .unwrap();
    let unassigned = d.session().project().clone();
    assert_eq!(unassigned.conductors().len(), 0);
    let issues = |d: &Document<JsonFile>| {
        ProjectDiagnostics::from_session(d.session())
            .drafts
            .into_iter()
            .filter(|r| r.kind == DraftDiagnosticKind::OverviewMismatch)
            .count()
    };
    assert_eq!(issues(&d), 2);
    for (symbol, actual) in [(3, 1), (4, 2)] {
        preview_overview_assignment(d.session(), view(1), sid(symbol), Some(device(actual)))
            .unwrap()
            .commit(&mut d)
            .unwrap();
    }
    assert_eq!(
        d.session()
            .project()
            .object_label_text(ObjectLabelOwner::Symbol(sid(3)))
            .unwrap(),
        "X1"
    );
    assert_eq!(
        d.session()
            .project()
            .cable(cable())
            .unwrap()
            .endpoint(End::B),
        CableEndpoint::Device(device(2))
    );
    assert_eq!(issues(&d), 6);
    let incomplete = d.session().project();
    assert_eq!(
        decode_project(&encode_project(incomplete).unwrap()).unwrap(),
        *incomplete
    );
    for i in 1..=3 {
        d.execute(
            d.session().revision(),
            Command::InsertConductor(Conductor::new(
                ConductorId::new(i).unwrap(),
                Some(terminal(10 + i)),
                Some(terminal(20 + 4 - i)),
            )),
        )
        .unwrap();
    }
    assert_eq!(issues(&d), 0);
    let assigned = d.session().project().clone();
    let json = encode_project(&assigned).unwrap();
    assert_eq!(decode_project(&json).unwrap(), assigned);
    let mut old: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(old["schema_version"], 41);
    old["schema_version"] = 40.into();
    assert!(decode_project(&old.to_string()).is_err());
    let route = RouteId::new(42).unwrap();
    let wire = ConductorId::new(42).unwrap();
    preview_overview_wire(d.session(), view(1), cable(), route, wire)
        .unwrap()
        .commit(&mut d)
        .unwrap();
    let converted = d.session().project().clone();
    assert_eq!(converted.drawing().route(route).unwrap().points, points);
    assert_eq!(
        converted.conductor(wire).unwrap().endpoint(End::A),
        Some(terminal(31))
    );
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &assigned);
    d.redo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &converted);
    preview_overview_cable(
        d.session(),
        view(1),
        ends,
        cable(),
        "W2".into(),
        Some(route),
    )
    .unwrap()
    .commit(&mut d)
    .unwrap();
    assert_eq!(d.session().project().conductor_cable(wire), Some(cable()));
    assert_eq!(
        d.session()
            .project()
            .symbol_cable_link(view(1), cable())
            .unwrap()
            .points,
        points
    );
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &converted);
}
