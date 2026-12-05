//! Electrical cut regressions: topology, exact geometry, cable membership and transactional history.
use super::*;
use crate::{ContinuityNode, ContinuityReport};
fn p(x: i64, y: i64) -> DrawingPoint {
    DrawingPoint { x, y }
}
fn wire(n: u128) -> ConductorId {
    ConductorId::new(n).unwrap()
}
fn route(n: u128) -> RouteId {
    RouteId::new(n).unwrap()
}
fn setup(cabled: bool, other_view: bool) -> Session {
    let mut project = Project::new(ProjectId::new(1).unwrap());
    for n in [1, 2] {
        project
            .insert_device(
                Device::new(
                    DeviceId::new(n).unwrap(),
                    format!("-D{n}"),
                    [Terminal::new(TerminalId::new(n).unwrap(), "1").unwrap()],
                )
                .unwrap(),
            )
            .unwrap();
    }
    project
        .insert_conductor(Conductor::new(
            wire(1),
            Some(TerminalId::new(1).unwrap()),
            Some(TerminalId::new(2).unwrap()),
        ))
        .unwrap();
    project
        .set_wire_number(wire(1), Some("001".into()))
        .unwrap();
    if cabled {
        project
            .insert_cable(
                Cable::new(
                    CableId::new(1).unwrap(),
                    "-C1",
                    CableEndpoint::Device(DeviceId::new(1).unwrap()),
                    CableEndpoint::Device(DeviceId::new(2).unwrap()),
                    [wire(1)],
                )
                .unwrap(),
            )
            .unwrap();
    }
    for v in 1..=if other_view { 2 } else { 1 } {
        let view = ViewId::new(v).unwrap();
        project
            .insert_drawing_view(DrawingView {
                id: view,
                name: format!("View {v}"),
                overrides: Default::default(),
            })
            .unwrap();
        for (n, position) in [(1, p(0, 0)), (2, p(30, 0))] {
            project
                .insert_terminal_anchor(TerminalAnchor {
                    label_offset: Default::default(),
                    id: AnchorId::new(v * 10 + n).unwrap(),
                    view,
                    terminal: TerminalId::new(n).unwrap(),
                    position,
                })
                .unwrap();
        }
        project
            .insert_drawing_route(DrawingRoute {
                id: route(v),
                view,
                conductor: wire(1),
                anchors: [
                    Some(AnchorId::new(v * 10 + 1).unwrap()),
                    Some(AnchorId::new(v * 10 + 2).unwrap()),
                ],
                points: if v == 1 {
                    vec![p(0, 0), p(10, 0), p(10, 10), p(30, 10), p(30, 0)]
                } else {
                    vec![p(0, 0), p(30, 0)]
                },
                mode: RouteMode::Orthogonal,
                appearance: Default::default(),
            })
            .unwrap();
    }
    Session::new(project)
}
#[test]
fn interior_cut_removes_continuity_preserves_cable_and_exact_undo() {
    let mut session = setup(true, true);
    let before = session.project().clone();
    let preview =
        preview_route_cut(&session, route(1), 2, wire(2), route(3), [route(2)].into()).unwrap();
    assert_eq!(session.project(), &before);
    assert_eq!(
        preview
            .candidate()
            .drawing()
            .route(route(1))
            .unwrap()
            .points,
        [p(0, 0), p(10, 0), p(10, 10)]
    );
    assert_eq!(
        preview
            .candidate()
            .drawing()
            .route(route(3))
            .unwrap()
            .points,
        [p(30, 10), p(30, 0)]
    );
    assert!(preview.candidate().drawing().route(route(2)).is_none());
    assert_eq!(
        preview
            .candidate()
            .conductor(wire(1))
            .unwrap()
            .endpoint(End::B),
        None
    );
    assert_eq!(
        preview
            .candidate()
            .conductor(wire(2))
            .unwrap()
            .endpoint(End::A),
        None
    );
    assert_eq!(
        preview
            .candidate()
            .conductor(wire(2))
            .unwrap()
            .endpoint(End::B),
        before.conductor(wire(1)).unwrap().endpoint(End::B)
    );
    assert_eq!(
        preview.candidate().conductor_cable(wire(1)),
        Some(CableId::new(1).unwrap())
    );
    assert_eq!(preview.candidate().conductor_cable(wire(2)), None);
    assert_eq!(preview.candidate().wire_number(wire(1)), Some("001"));
    assert_eq!(preview.candidate().wire_number(wire(2)), None);
    session
        .execute_batch(session.revision(), preview.commands())
        .unwrap();
    let after = session.project().clone();
    let report = ContinuityReport::from_session(&session);
    let group = report
        .group(ContinuityNode::Terminal(TerminalId::new(1).unwrap()))
        .unwrap();
    assert!(
        !group
            .members()
            .any(|n| n == ContinuityNode::Terminal(TerminalId::new(2).unwrap()))
    );
    assert_eq!(session.undo_len(), 1);
    session.undo(session.revision()).unwrap();
    assert_eq!(session.project(), &before);
    session.redo(session.revision()).unwrap();
    assert_eq!(session.project(), &after);
}
#[test]
fn end_sections_trim_without_moving_other_vertices_and_bad_approvals_are_atomic() {
    for index in [0, 3] {
        let mut session = setup(false, false);
        let before = session.project().clone();
        let preview = preview_route_cut(
            &session,
            route(1),
            index,
            wire(2),
            route(2),
            BTreeSet::new(),
        )
        .unwrap();
        assert_eq!(preview.candidate().conductors().len(), 1);
        let points = &preview
            .candidate()
            .drawing()
            .route(route(1))
            .unwrap()
            .points;
        assert_eq!(
            points,
            if index == 0 {
                &before.drawing().route(route(1)).unwrap().points[1..]
            } else {
                &before.drawing().route(route(1)).unwrap().points[..4]
            }
        );
        session
            .execute_batch(session.revision(), preview.commands())
            .unwrap();
        session.undo(session.revision()).unwrap();
        assert_eq!(session.project(), &before);
    }
    let session = setup(false, true);
    assert!(preview_route_cut(&session, route(1), 2, wire(2), route(3), BTreeSet::new()).is_err());
    assert!(
        preview_route_cut(
            &session,
            route(1),
            usize::MAX,
            wire(2),
            route(3),
            [route(2)].into()
        )
        .is_err()
    );
    assert!(
        preview_route_cut(&session, route(1), 2, wire(1), route(3), [route(2)].into()).is_err()
    );
    assert_eq!(session.undo_len(), 0);
}
#[test]
fn sole_section_removes_standalone_wire_but_preserves_allocated_cable_spare() {
    for cabled in [false, true] {
        let mut session = setup(cabled, true);
        let before = session.project().clone();
        let preview =
            preview_route_cut(&session, route(2), 0, wire(2), route(3), [route(1)].into()).unwrap();
        assert_eq!(preview.candidate().conductors().len(), usize::from(cabled));
        assert_eq!(preview.candidate().drawing().routes().len(), 0);
        if cabled {
            let spare = preview.candidate().conductor(wire(1)).unwrap();
            assert_eq!(
                [spare.endpoint(End::A), spare.endpoint(End::B)],
                [None, None]
            );
        }
        session
            .execute_batch(session.revision(), preview.commands())
            .unwrap();
        session.undo(session.revision()).unwrap();
        assert_eq!(session.project(), &before);
    }
}
