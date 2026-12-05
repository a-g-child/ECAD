//! Floating extension remains local while electrical attachment requires explicit all-view resolution.
use super::*;
fn p(x: i64, y: i64) -> DrawingPoint {
    DrawingPoint { x, y }
}
#[test]
fn another_view_is_preserved_by_floating_extension_and_blocks_implicit_attachment() {
    let wire = ConductorId::new(1).unwrap();
    let first = RouteId::new(1).unwrap();
    let second = RouteId::new(2).unwrap();
    let pin = AnchorId::new(1).unwrap();
    let mut project = Project::new(ProjectId::new(1).unwrap());
    let terminal = TerminalId::new(1).unwrap();
    project
        .insert_device(
            Device::new(
                DeviceId::new(1).unwrap(),
                "-D",
                [Terminal::new(terminal, "1").unwrap()],
            )
            .unwrap(),
        )
        .unwrap();
    project
        .insert_conductor(Conductor::new(wire, None, None))
        .unwrap();
    project.set_wire_number(wire, Some("001".into())).unwrap();
    for n in [1, 2] {
        let view = ViewId::new(n).unwrap();
        project
            .insert_drawing_view(DrawingView {
                id: view,
                name: format!("View {n}"),
                overrides: Default::default(),
            })
            .unwrap();
        project
            .insert_drawing_route(DrawingRoute {
                id: RouteId::new(n).unwrap(),
                view,
                conductor: wire,
                anchors: [None, None],
                points: vec![p(0, 0), p(10, 0)],
                mode: RouteMode::Orthogonal,
                appearance: Default::default(),
            })
            .unwrap();
    }
    project
        .insert_terminal_anchor(TerminalAnchor {
            label_offset: Default::default(),
            id: pin,
            view: ViewId::new(1).unwrap(),
            terminal,
            position: p(20, 0),
        })
        .unwrap();
    let mut session = Session::new(project);
    let before = session.project().clone();
    assert!(
        preview_extend_wire(&session, first, End::B, vec![p(10, 0), p(20, 0)], Some(pin)).is_err()
    );
    assert_eq!(session.project(), &before);
    let preview =
        preview_extend_wire(&session, first, End::B, vec![p(10, 0), p(20, 0)], None).unwrap();
    assert_eq!(preview.existing_conductor(), Some(wire));
    session
        .execute_batch(session.revision(), preview.commands())
        .unwrap();
    assert_eq!(
        session.project().drawing().route(second),
        before.drawing().route(second)
    );
    assert_eq!(session.project().conductor(wire), before.conductor(wire));
    assert_eq!(session.project().wire_number(wire), Some("001"));
    session.undo(session.revision()).unwrap();
    assert_eq!(session.project(), &before);
    // A real-end attachment must use the electrical connection action, even though
    // it retains the conductor identity. CreateRoute rejects a None marker.
    let mut single = before.clone();
    single.remove_drawing_route(second).unwrap();
    let single = Session::new(single);
    let attached =
        preview_extend_wire(&single, first, End::B, vec![p(10, 0), p(20, 0)], Some(pin)).unwrap();
    assert_eq!(attached.existing_conductor(), None);
    assert_eq!(
        attached
            .candidate(&single)
            .unwrap()
            .drawing()
            .route(first)
            .unwrap()
            .conductor,
        wire
    );
}
