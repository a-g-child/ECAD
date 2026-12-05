//! Real topology, A/B orientation, cable identity, physical intent and exact history for wire joins.
use super::*;
fn p(x: i64, y: i64) -> DrawingPoint {
    DrawingPoint { x, y }
}
fn ids() -> WireJoinIds {
    WireJoinIds {
        device: DeviceId::new(10).unwrap(),
        terminal: TerminalId::new(10).unwrap(),
        anchor: AnchorId::new(10).unwrap(),
        conductor: ConductorId::new(3).unwrap(),
        route: RouteId::new(3).unwrap(),
    }
}
fn rid(n: u128) -> RouteId {
    RouteId::new(n).unwrap()
}
fn cid(n: u128) -> ConductorId {
    ConductorId::new(n).unwrap()
}
fn fixture(a: End, b: End, cable: Option<usize>) -> Session {
    let mut project = Project::new(ProjectId::new(1).unwrap());
    let view = ViewId::new(1).unwrap();
    project
        .insert_drawing_view(DrawingView {
            id: view,
            name: "Sheet".into(),
            overrides: Default::default(),
        })
        .unwrap();
    for (n, x) in [(1, 0), (2, 30)] {
        let terminal = TerminalId::new(n).unwrap();
        project
            .insert_device(
                Device::new(
                    DeviceId::new(n).unwrap(),
                    format!("-D{n}"),
                    [Terminal::new(terminal, "1").unwrap()],
                )
                .unwrap(),
            )
            .unwrap();
        project
            .insert_terminal_anchor(TerminalAnchor {
                label_offset: Default::default(),
                id: AnchorId::new(n).unwrap(),
                view,
                terminal,
                position: p(x, 0),
            })
            .unwrap();
    }
    for (n, e, far, near) in [(1, a, p(0, 0), p(10, 0)), (2, b, p(30, 0), p(20, 0))] {
        let terminal = TerminalId::new(n).unwrap();
        let anchor = AnchorId::new(n).unwrap();
        let (ends, anchors, points) = if e == End::A {
            (
                [None, Some(terminal)],
                [None, Some(anchor)],
                vec![near, far],
            )
        } else {
            (
                [Some(terminal), None],
                [Some(anchor), None],
                vec![far, near],
            )
        };
        project
            .insert_conductor(Conductor::new(cid(n), ends[0], ends[1]))
            .unwrap();
        project
            .insert_drawing_route(DrawingRoute {
                id: rid(n),
                view,
                conductor: cid(n),
                anchors,
                points,
                mode: RouteMode::Orthogonal,
                appearance: Default::default(),
            })
            .unwrap();
    }
    if let Some(n) = cable {
        let joining = if n == 1 { a } else { b };
        let (far, other) = if n == 1 { (1, 2) } else { (2, 1) };
        let devices = if joining == End::A {
            [other, far]
        } else {
            [far, other]
        };
        project
            .insert_cable(
                Cable::new(
                    CableId::new(1).unwrap(),
                    "-C1",
                    CableEndpoint::Device(DeviceId::new(devices[0]).unwrap()),
                    CableEndpoint::Device(DeviceId::new(devices[1]).unwrap()),
                    [cid(n as u128)],
                )
                .unwrap(),
            )
            .unwrap();
    }
    Session::new(project)
}
#[test]
fn all_end_orientations_merge_to_one_wire_and_preserve_exact_history() {
    for a in [End::A, End::B] {
        for b in [End::A, End::B] {
            for cable in [None, Some(1), Some(2)] {
                let mut s = fixture(a, b, cable);
                let before = s.project().clone();
                let base =
                    preview_extend_wire(&s, rid(1), a, vec![p(10, 0), p(20, 0)], None).unwrap();
                let join = preview_wire_join(
                    &s,
                    base,
                    a,
                    WireJoinTarget::FreeEnd {
                        route: rid(2),
                        end: b,
                    },
                    ids(),
                )
                .unwrap()
                .into_connection();
                assert!(
                    join.existing_conductor().is_none(),
                    "Merge changes physical identity, so geometry-only routing must reject it"
                );
                let kept = if cable == Some(2) { 2 } else { 1 };
                let candidate = join.candidate(&s).unwrap();
                assert_eq!(candidate.conductors().len(), 1);
                assert_eq!(
                    candidate.devices().len(),
                    2,
                    "No junction for an ordinary end join"
                );
                assert_eq!(candidate.drawing().routes().len(), 1);
                assert_eq!(
                    candidate.drawing().route(rid(kept)).unwrap().points.len(),
                    2,
                    "Inline elbows collapse"
                );
                if cable.is_some() {
                    assert_eq!(
                        candidate.cable(CableId::new(1).unwrap()),
                        before.cable(CableId::new(1).unwrap())
                    );
                }
                s.execute_batch(s.revision(), join.commands()).unwrap();
                assert_eq!(s.project(), &candidate);
                s.undo(s.revision()).unwrap();
                assert_eq!(s.project(), &before);
                s.redo(s.revision()).unwrap();
                assert_eq!(s.project(), &candidate);
            }
        }
    }
}
#[test]
fn branching_creates_a_real_three_way_junction_and_splits_numbering_without_duplication() {
    let mut s = fixture(End::B, End::A, None);
    let mut project = s.project().clone();
    project.remove_drawing_route(rid(2)).unwrap();
    project.set_termination(cid(2), End::B, None).unwrap();
    project
        .insert_drawing_route(DrawingRoute {
            id: rid(2),
            view: ViewId::new(1).unwrap(),
            conductor: cid(2),
            anchors: [None, None],
            points: vec![p(0, 10), p(40, 10)],
            mode: RouteMode::Orthogonal,
            appearance: Default::default(),
        })
        .unwrap();
    project.set_wire_number(cid(2), Some("007".into())).unwrap();
    s = Session::new(project);
    let before = s.project().clone();
    let base = preview_extend_wire(
        &s,
        rid(1),
        End::B,
        vec![p(10, 0), p(20, 0), p(20, 10)],
        None,
    )
    .unwrap();
    let preview = preview_wire_join(
        &s,
        base,
        End::B,
        WireJoinTarget::Section {
            route: rid(2),
            index: 0,
            point: p(20, 10),
        },
        ids(),
    )
    .unwrap();
    assert!(!preview.notices().is_empty());
    let join = preview.into_connection();
    let candidate = join.candidate(&s).unwrap();
    assert_eq!(
        candidate.device(ids().device).unwrap().kind(),
        DeviceKind::Junction
    );
    assert_eq!(
        candidate
            .conductors()
            .filter(|w| w.endpoint(End::A) == Some(ids().terminal)
                || w.endpoint(End::B) == Some(ids().terminal))
            .count(),
        3
    );
    assert_eq!(
        candidate.drawing().route(rid(2)).unwrap().points,
        vec![p(0, 10), p(20, 10)]
    );
    assert_eq!(
        candidate.drawing().route(rid(3)).unwrap().points,
        vec![p(20, 10), p(40, 10)]
    );
    assert_eq!(candidate.wire_number(cid(2)), Some("007"));
    assert_eq!(candidate.wire_number(cid(3)), None);
    s.execute_batch(s.revision(), join.commands()).unwrap();
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
    s.redo(s.revision()).unwrap();
    assert_eq!(s.project(), &candidate);
}
#[test]
fn new_draft_finishing_at_a_free_end_extends_the_existing_wire_instead_of_duplicating_it() {
    let mut s = fixture(End::B, End::A, None);
    let before = s.project().clone();
    let view = ViewId::new(1).unwrap();
    let base = preview_open_wire(
        &s,
        view,
        [None, None],
        vec![p(20, 20), p(20, 0)],
        rid(4),
        cid(4),
    )
    .unwrap();
    let join = preview_wire_join(
        &s,
        base,
        End::B,
        WireJoinTarget::FreeEnd {
            route: rid(2),
            end: End::A,
        },
        ids(),
    )
    .unwrap()
    .into_connection();
    let candidate = join.candidate(&s).unwrap();
    assert_eq!(candidate.conductors().len(), before.conductors().len());
    assert!(candidate.conductor(cid(4)).is_none());
    assert_eq!(join.route(), rid(2));
    s.execute_batch(s.revision(), join.commands()).unwrap();
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
}
#[test]
fn self_joins_stale_proposals_and_conflicting_numbers_reject_without_mutation() {
    let mut s = fixture(End::B, End::A, None);
    let mut project = s.project().clone();
    project.set_wire_number(cid(1), Some("1".into())).unwrap();
    project.set_wire_number(cid(2), Some("2".into())).unwrap();
    s = Session::new(project);
    let before = s.project().clone();
    let make = |s: &Session| {
        preview_extend_wire(s, rid(1), End::B, vec![p(10, 0), p(20, 0)], None).unwrap()
    };
    assert!(
        preview_wire_join(
            &s,
            make(&s),
            End::B,
            WireJoinTarget::FreeEnd {
                route: rid(2),
                end: End::A
            },
            ids()
        )
        .is_err()
    );
    assert!(
        preview_wire_join(
            &s,
            make(&s),
            End::B,
            WireJoinTarget::FreeEnd {
                route: rid(1),
                end: End::A
            },
            ids()
        )
        .is_err()
    );
    assert_eq!(s.project(), &before);
    assert_eq!(s.undo_len(), 0);
    let old = make(&s);
    s.execute(
        s.revision(),
        Command::ReplaceWireNumbers([(cid(1), None)].into()),
    )
    .unwrap();
    assert!(
        preview_wire_join(
            &s,
            old,
            End::B,
            WireJoinTarget::FreeEnd {
                route: rid(2),
                end: End::A
            },
            ids()
        )
        .is_err()
    );
}

#[test]
fn merge_transfers_one_number_and_compatible_physical_values_and_rejects_conflicts() {
    let mut project = fixture(End::B, End::A, None).project().clone();
    let physical = ConductorPhysical {
        colours: Some(PhysicalColours::new(vec!["red".into()]).unwrap()),
        nominal_area: Some(NominalArea::new(1_500_000).unwrap()),
        ..Default::default()
    };
    project
        .set_conductor_physical(cid(2), physical.clone())
        .unwrap();
    project.set_wire_number(cid(2), Some("007".into())).unwrap();
    let mut s = Session::new(project);
    let before = s.project().clone();
    let base = preview_extend_wire(&s, rid(1), End::B, vec![p(10, 0), p(20, 0)], None).unwrap();
    let join = preview_wire_join(
        &s,
        base,
        End::B,
        WireJoinTarget::FreeEnd {
            route: rid(2),
            end: End::A,
        },
        ids(),
    )
    .unwrap()
    .into_connection();
    s.execute_batch(s.revision(), join.commands()).unwrap();
    assert_eq!(s.project().wire_number(cid(1)), Some("007"));
    assert_eq!(s.project().conductor(cid(1)).unwrap().physical(), &physical);
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
    let mut conflict = before.clone();
    conflict
        .set_conductor_physical(
            cid(1),
            ConductorPhysical {
                colours: Some(PhysicalColours::new(vec!["blue".into()]).unwrap()),
                ..Default::default()
            },
        )
        .unwrap();
    let conflict = Session::new(conflict);
    let base =
        preview_extend_wire(&conflict, rid(1), End::B, vec![p(10, 0), p(20, 0)], None).unwrap();
    assert!(
        preview_wire_join(
            &conflict,
            base,
            End::B,
            WireJoinTarget::FreeEnd {
                route: rid(2),
                end: End::A
            },
            ids()
        )
        .is_err()
    );
}
#[test]
fn joins_reject_unreviewed_other_views_and_allocated_midspan_taps() {
    let mut project = fixture(End::B, End::A, None).project().clone();
    let view = ViewId::new(2).unwrap();
    project
        .insert_drawing_view(DrawingView {
            id: view,
            name: "Other".into(),
            overrides: Default::default(),
        })
        .unwrap();
    project
        .insert_terminal_anchor(TerminalAnchor {
            label_offset: Default::default(),
            id: AnchorId::new(4).unwrap(),
            view,
            terminal: TerminalId::new(2).unwrap(),
            position: p(30, 0),
        })
        .unwrap();
    let mut copy = project.drawing().route(rid(2)).unwrap().clone();
    copy.id = rid(4);
    copy.view = view;
    copy.anchors[1] = Some(AnchorId::new(4).unwrap());
    project.insert_drawing_route(copy).unwrap();
    let s = Session::new(project);
    let base = preview_extend_wire(&s, rid(1), End::B, vec![p(10, 0), p(20, 0)], None).unwrap();
    assert!(
        preview_wire_join(
            &s,
            base,
            End::B,
            WireJoinTarget::FreeEnd {
                route: rid(2),
                end: End::A
            },
            ids()
        )
        .is_err()
    );
    assert_eq!(s.undo_len(), 0);
    let s = fixture(End::B, End::A, Some(1));
    let base = preview_extend_wire(&s, rid(1), End::B, vec![p(10, 0), p(25, 0)], None).unwrap();
    assert!(
        preview_wire_join(
            &s,
            base,
            End::B,
            WireJoinTarget::Section {
                route: rid(2),
                index: 0,
                point: p(25, 0)
            },
            ids()
        )
        .is_err()
    );
    let mut project = fixture(End::B, End::A, Some(1)).project().clone();
    project
        .insert_cable(
            Cable::new(
                CableId::new(2).unwrap(),
                "-C2",
                CableEndpoint::Device(DeviceId::new(1).unwrap()),
                CableEndpoint::Device(DeviceId::new(2).unwrap()),
                [cid(2)],
            )
            .unwrap(),
        )
        .unwrap();
    let s = Session::new(project);
    let base = preview_extend_wire(&s, rid(1), End::B, vec![p(10, 0), p(20, 0)], None).unwrap();
    assert!(
        preview_wire_join(
            &s,
            base,
            End::B,
            WireJoinTarget::FreeEnd {
                route: rid(2),
                end: End::A
            },
            ids()
        )
        .is_err()
    );
}
#[test]
fn merging_a_diagonal_path_preserves_its_geometry_in_free_mode() {
    let mut project = fixture(End::B, End::A, None).project().clone();
    let mut changed = project.drawing().route(rid(2)).unwrap().clone();
    changed.points[0] = p(20, 10);
    changed.mode = RouteMode::Free;
    project.replace_drawing_route(changed).unwrap();
    let s = Session::new(project);
    let base = preview_extend_wire(
        &s,
        rid(1),
        End::B,
        vec![p(10, 0), p(20, 0), p(20, 10)],
        None,
    )
    .unwrap();
    let join = preview_wire_join(
        &s,
        base,
        End::B,
        WireJoinTarget::FreeEnd {
            route: rid(2),
            end: End::A,
        },
        ids(),
    )
    .unwrap()
    .into_connection();
    let candidate = join.candidate(&s).unwrap();
    let route = candidate.drawing().route(rid(1)).unwrap();
    assert_eq!(route.mode, RouteMode::Free);
    assert_eq!(
        &route.points[route.points.len() - 2..],
        &[p(20, 10), p(30, 0)]
    );
}

#[test]
fn indexed_pins_block_merging_or_branching_even_a_both_free_source_wire() {
    use std::{collections::BTreeMap, sync::Arc};
    let root = SubsystemId::new(100).unwrap();
    let placed = SubsystemId::new(200).unwrap();
    let reference = DefinitionRef::new(
        DefinitionId::new(100).unwrap(),
        DefinitionRevisionId::new(100).unwrap(),
    );
    let mut body = Project::new(ProjectId::new(100).unwrap());
    body.insert_subsystem(Subsystem::new(root, "Pinned", None).unwrap())
        .unwrap();
    body.insert_conductor(Conductor::new(cid(100), None, None))
        .unwrap();
    let mut project = fixture(End::B, End::A, None).project().clone();
    project
        .insert_definition(Arc::new(
            SubsystemRevision::new(reference, root, body).unwrap(),
        ))
        .unwrap();
    let mut s = Session::new(project);
    let mapping = InstanceIds {
        subsystems: [(root, placed)].into(),
        conductors: [(cid(100), cid(200))].into(),
        devices: BTreeMap::new(),
        terminals: BTreeMap::new(),
        ports: BTreeMap::new(),
        cables: BTreeMap::new(),
        terminal_bridges: BTreeMap::new(),
    };
    let commands = crate::instance_commands(
        s.project(),
        reference,
        mapping,
        None,
        "Placed",
        InstanceLimits::default(),
    )
    .unwrap();
    s.execute_batch(s.revision(), commands).unwrap();
    s.execute(
        s.revision(),
        Command::Route(RouteCommand::Insert(DrawingRoute {
            id: rid(200),
            view: ViewId::new(1).unwrap(),
            conductor: cid(200),
            anchors: [None, None],
            points: vec![p(20, 0), p(40, 0)],
            mode: RouteMode::Orthogonal,
            appearance: Default::default(),
        })),
    )
    .unwrap();
    let before = s.project().clone();
    let revision = s.revision();
    let base = preview_extend_wire(&s, rid(1), End::B, vec![p(10, 0), p(20, 0)], None).unwrap();
    assert!(
        preview_wire_join(
            &s,
            base,
            End::B,
            WireJoinTarget::FreeEnd {
                route: rid(200),
                end: End::A
            },
            ids()
        )
        .is_err()
    );
    let base = preview_extend_wire(&s, rid(1), End::B, vec![p(10, 0), p(30, 0)], None).unwrap();
    assert!(
        preview_wire_join(
            &s,
            base,
            End::B,
            WireJoinTarget::Section {
                route: rid(200),
                index: 0,
                point: p(30, 0)
            },
            ids()
        )
        .is_err()
    );
    let base = preview_extend_wire(&s, rid(200), End::B, vec![p(40, 0), p(20, 0)], None).unwrap();
    assert!(
        preview_wire_join(
            &s,
            base,
            End::B,
            WireJoinTarget::FreeEnd {
                route: rid(2),
                end: End::A
            },
            ids()
        )
        .is_err()
    );
    assert_eq!(s.project(), &before);
    assert_eq!(s.revision(), revision);
}
