//! Coordinated parallel-wire bends retain exact electrical/history state.
#[path = "parallel_wires/support.rs"]
mod support;
use ecad_adapters::{decode_project, encode_project};
use ecad_app::*;
use ecad_domain::*;
use support::*;

#[test]
fn connector_movement_staggers_three_wires_by_existing_pitch_in_both_axes_and_directions() {
    for vertical in [false, true] {
        for reverse in [false, true] {
            for bank_u in [-100_000, 100_000] {
                for offset in [-50_000, 50_000] {
                    let pitch = [0, 10_000, 20_000];
                    let mut session = fixture(vertical, reverse, pitch, bank_u, 0, false);
                    let before = session.project().clone();
                    let reference = ObjectRef::Symbol(symbol(2));
                    let preview = preview_move(
                        &session,
                        [reference],
                        reference,
                        MovePlacement::Exact(point(bank_u, offset, vertical)),
                    )
                    .unwrap();
                    assert_eq!(preview.layout().affected_routes().len(), 3);
                    assert_eq!(session.project(), &before);
                    session.apply_layout_preview(preview.into_layout()).unwrap();
                    assert_eq!(session.undo_len(), 1);
                    let after = session.project().clone();
                    for (i, v) in pitch.into_iter().enumerate() {
                        let offset_u = if offset > 0 { 20_000 - v } else { v };
                        let actual = after.drawing().route(route([3, 1, 2][i])).unwrap();
                        assert_eq!(
                            actual.points,
                            expected(
                                0,
                                v,
                                bank_u.signum() * (5_000 + offset_u),
                                bank_u,
                                v + offset,
                                vertical,
                                reverse
                            )
                        );
                        let old = before.drawing().route(actual.id).unwrap();
                        assert_eq!(actual.anchors, old.anchors);
                        assert_eq!(actual.conductor, old.conductor);
                        assert_eq!(
                            after.conductor(actual.conductor),
                            before.conductor(old.conductor)
                        );
                        assert_eq!(actual.appearance, old.appearance);
                    }
                    assert_eq!(
                        decode_project(&encode_project(&after).unwrap()).unwrap(),
                        after
                    );
                    session.undo(session.revision()).unwrap();
                    assert_eq!(session.project(), &before);
                    session.redo(session.revision()).unwrap();
                    assert_eq!(session.project(), &after);
                }
            }
        }
    }
}
#[test]
fn existing_collapsed_paths_recover_and_nonuniform_pin_spacing_sets_the_channels() {
    let mut session = fixture(false, false, [0, 7_000, 20_000], 100_000, 50_000, true);
    let before = session.project().clone();
    move_to(&mut session, 2, point(100_000, 60_000, false));
    for (i, v) in [0, 7_000, 20_000].into_iter().enumerate() {
        assert_eq!(
            session
                .project()
                .drawing()
                .route(route([3, 1, 2][i]))
                .unwrap()
                .points,
            expected(0, v, 25_000 - v, 100_000, v + 60_000, false, false)
        );
    }
    session.undo(session.revision()).unwrap();
    assert_eq!(session.project(), &before);
}
#[test]
fn moving_the_other_bank_keeps_ordered_electrical_ends_and_spaces_near_the_fixed_bank() {
    let mut session = fixture(false, false, [0, 10_000, 20_000], 100_000, 0, false);
    move_to(&mut session, 1, point(0, 50_000, false));
    for (i, v) in [0, 10_000, 20_000].into_iter().enumerate() {
        assert_eq!(
            session
                .project()
                .drawing()
                .route(route([3, 1, 2][i]))
                .unwrap()
                .points,
            expected(
                100_000,
                v,
                100_000 - (25_000 - v),
                0,
                v + 50_000,
                false,
                true
            )
        );
    }
}
#[test]
fn authored_separate_lanes_are_retained_and_common_offset_group_moves_are_rigid() {
    let mut session = fixture(false, false, [0, 10_000, 20_000], 100_000, 50_000, false);
    move_to(&mut session, 2, point(100_000, 70_000, false));
    for (i, v) in [0, 10_000, 20_000].into_iter().enumerate() {
        assert_eq!(
            session
                .project()
                .drawing()
                .route(route([3, 1, 2][i]))
                .unwrap()
                .points,
            expected(
                0,
                v,
                30_000 - i as i64 * 10_000,
                100_000,
                v + 70_000,
                false,
                false
            )
        );
    }
    let before = session.project().clone();
    let delta = point(8_000, -9_000, false);
    let preview = preview_layout(
        &session,
        [ObjectRef::Symbol(symbol(1)), ObjectRef::Symbol(symbol(2))],
        LayoutOperation::Translate(delta),
    )
    .unwrap();
    session.apply_layout_preview(preview).unwrap();
    for old in before.drawing().routes() {
        assert_eq!(
            session.project().drawing().route(old.id).unwrap().points,
            old.points
                .iter()
                .map(|p| p.translated(delta).unwrap())
                .collect::<Vec<_>>()
        );
    }
    session.undo(session.revision()).unwrap();
    assert_eq!(session.project(), &before);
}
#[test]
fn insufficient_channel_room_and_coordinate_overflow_reject_without_changing_history() {
    let mut session = fixture(false, false, [0, 10_000, 20_000], 100_000, 0, false);
    move_to(&mut session, 2, point(110_000, 0, false));
    session.undo(session.revision()).unwrap();
    let before = session.project().clone();
    let revision = session.revision();
    let redo = session.redo_len();
    let reference = ObjectRef::Symbol(symbol(2));
    assert!(matches!(
        preview_move(
            &session,
            [reference],
            reference,
            MovePlacement::Exact(point(15_000, 50_000, false))
        ),
        Err(MovePreviewError::Layout(LayoutError::Model(
            ModelError::Route(RouteError::ParallelClearance)
        )))
    ));
    assert!(
        preview_move(
            &session,
            [reference],
            reference,
            MovePlacement::Exact(point(100_000, i64::MAX, false))
        )
        .is_err()
    );
    assert!(
        session
            .execute_batch(
                revision,
                vec![
                    Command::SetProperty {
                        target: ObjectRef::Device(DeviceId::new(1).unwrap()),
                        property: PropertyId::Designation,
                        value: PropertyValue::Text("Changed before rejected move".into())
                    },
                    SymbolCommand::Move([(symbol(2), point(15_000, 50_000, false))].into()).into(),
                ]
            )
            .is_err()
    );
    assert_eq!(session.project(), &before);
    assert_eq!(session.revision(), revision);
    assert_eq!(session.redo_len(), redo);
}

#[test]
fn free_paths_and_complex_authored_detours_keep_their_local_endpoint_policy() {
    for free in [false, true] {
        let mut project = fixture(false, false, [0, 10_000, 20_000], 100_000, 0, false)
            .project()
            .clone();
        let mut edited = project.drawing().route(route(3)).unwrap().clone();
        edited.mode = if free {
            RouteMode::Free
        } else {
            RouteMode::Orthogonal
        };
        edited.points = if free {
            vec![
                point(0, 0, false),
                point(50_000, -30_000, false),
                point(100_000, 0, false),
            ]
        } else {
            vec![
                point(0, 0, false),
                point(40_000, 0, false),
                point(40_000, -30_000, false),
                point(80_000, -30_000, false),
                point(80_000, 0, false),
                point(100_000, 0, false),
            ]
        };
        project.replace_drawing_route(edited.clone()).unwrap();
        let before = project.clone();
        let mut session = Session::new(project);
        move_to(&mut session, 2, point(100_000, 50_000, false));
        let actual = session.project().drawing().route(route(3)).unwrap();
        let mut expected = edited.points;
        if !free {
            expected[4].y = 50_000;
        }
        expected.last_mut().unwrap().y = 50_000;
        assert_eq!(actual.points, expected);
        session.undo(session.revision()).unwrap();
        assert_eq!(session.project(), &before);
    }
}
#[test]
fn other_views_remain_exact_and_large_bank_offsets_use_checked_wide_arithmetic() {
    let mut project = fixture(false, false, [0, 10_000, 20_000], 100_000, 0, false)
        .project()
        .clone();
    let other = ViewId::new(2).unwrap();
    project
        .insert_drawing_view(DrawingView {
            id: other,
            name: "Other view".into(),
            overrides: Default::default(),
        })
        .unwrap();
    for i in 0..3 {
        let anchors = [
            AnchorId::new(111 + i).unwrap(),
            AnchorId::new(121 + i).unwrap(),
        ];
        let points = [
            point(0, i as i64 * 10_000, false),
            point(100_000, i as i64 * 10_000, false),
        ];
        for (end, anchor) in anchors.into_iter().enumerate() {
            project
                .insert_terminal_anchor(TerminalAnchor {
                    label_offset: Default::default(),
                    id: anchor,
                    view: other,
                    terminal: TerminalId::new(if end == 0 { 11 + i } else { 21 + i }).unwrap(),
                    position: points[end],
                })
                .unwrap();
        }
        project
            .insert_drawing_route(DrawingRoute {
                id: route(111 + i),
                view: other,
                conductor: ConductorId::new([3, 1, 2][i as usize]).unwrap(),
                anchors: anchors.map(Some),
                points: points.into(),
                mode: RouteMode::Orthogonal,
                appearance: Appearance::default(),
            })
            .unwrap();
    }
    let before = project.clone();
    let mut session = Session::new(project);
    move_to(&mut session, 2, point(100_000, 50_000, false));
    for i in 0..3 {
        assert_eq!(
            session.project().drawing().route(route(111 + i)),
            before.drawing().route(route(111 + i))
        );
    }
    let mut project = fixture(false, false, [0, 10_000, 20_000], 100_000, 0, false)
        .project()
        .clone();
    let left = i64::MIN + 50_000;
    let right = i64::MAX - 50_000;
    project
        .move_symbol_representations(
            [
                (symbol(1), point(left, 0, false)),
                (symbol(2), point(right, 0, false)),
            ]
            .into(),
        )
        .unwrap();
    // Start with explicit straight routes: the large differential placement above
    // retains local geometry, while this operation tests fan arithmetic itself.
    for id in [1, 2, 3] {
        let mut r = project.drawing().route(route(id)).unwrap().clone();
        r.points = vec![r.points[0], *r.points.last().unwrap()];
        project.replace_drawing_route(r).unwrap();
    }
    let mut session = Session::new(project);
    move_to(&mut session, 2, point(right, 50_000, false));
    assert_eq!(
        session.project().drawing().route(route(3)).unwrap().points,
        expected(left, 0, left + 25_000, right, 50_000, false, false)
    );
    session.project().validate().unwrap();
}

#[test]
fn small_moves_retain_a_full_pitch_without_pulling_distant_wires_into_the_fan() {
    for pitch in [[0, 10_000, 20_000], [0, 10_000, 1_000_000]] {
        let mut session = fixture(false, false, pitch, 100_000, 0, false);
        move_to(&mut session, 2, point(100_000, 1_000, false));
        for (i, v) in pitch.into_iter().enumerate() {
            let high = if pitch[2] == 20_000 { 20_000 } else { 10_000 };
            let lane = if i == 2 && pitch[2] != 20_000 {
                0
            } else {
                high - v
            };
            assert_eq!(
                session
                    .project()
                    .drawing()
                    .route(route([3, 1, 2][i]))
                    .unwrap()
                    .points,
                expected(0, v, 5_000 + lane, 100_000, v + 1_000, false, false)
            );
        }
    }
}
#[test]
fn crossing_to_the_other_side_reorders_channels_without_swapping_electrical_ends() {
    let mut session = fixture(false, false, [0, 10_000, 20_000], 100_000, 50_000, false);
    let before = session.project().clone();
    move_to(&mut session, 2, point(100_000, -50_000, false));
    for (i, v) in [0, 10_000, 20_000].into_iter().enumerate() {
        let actual = session
            .project()
            .drawing()
            .route(route([3, 1, 2][i]))
            .unwrap();
        assert_eq!(
            actual.points,
            expected(0, v, 5_000 + v, 100_000, v - 50_000, false, false)
        );
        assert_eq!(
            actual.anchors,
            before.drawing().route(actual.id).unwrap().anchors
        );
    }
    session.undo(session.revision()).unwrap();
    assert_eq!(session.project(), &before);
}

#[test]
fn existing_fans_gain_a_straight_escape_without_crowding_neighbouring_lanes() {
    let mut project = fixture(false, false, [0, 10_000, 20_000], 100_000, 50_000, false)
        .project()
        .clone();
    for (i, v) in [0, 10_000, 20_000].into_iter().enumerate() {
        let mut r = project
            .drawing()
            .route(route([3, 1, 2][i]))
            .unwrap()
            .clone();
        r.points = expected(0, v, 20_000 - v, 100_000, v + 50_000, false, false);
        project.replace_drawing_route(r).unwrap();
    }
    let before = project.clone();
    let mut session = Session::new(project);
    move_to(&mut session, 2, point(100_000, 60_000, false));
    for (i, v) in [0, 10_000, 20_000].into_iter().enumerate() {
        assert_eq!(
            session
                .project()
                .drawing()
                .route(route([3, 1, 2][i]))
                .unwrap()
                .points,
            expected(0, v, 25_000 - v, 100_000, v + 60_000, false, false)
        );
    }
    session.undo(session.revision()).unwrap();
    assert_eq!(session.project(), &before);
}
#[test]
fn fan_corridor_reserves_a_five_millimetre_straight_run_at_both_connectors() {
    let mut session = fixture(false, false, [0, 10_000, 20_000], 100_000, 0, false);
    let before = session.project().clone();
    let reference = ObjectRef::Symbol(symbol(2));
    assert!(
        preview_move(
            &session,
            [reference],
            reference,
            MovePlacement::Exact(point(29_999, 50_000, false))
        )
        .is_err()
    );
    assert_eq!(session.project(), &before);
    move_to(&mut session, 2, point(30_000, 50_000, false));
    for (i, v) in [0, 10_000, 20_000].into_iter().enumerate() {
        let points = &session
            .project()
            .drawing()
            .route(route([3, 1, 2][i]))
            .unwrap()
            .points;
        assert_eq!(
            points,
            &expected(0, v, 25_000 - v, 30_000, v + 50_000, false, false)
        );
        assert!(points[1].x - points[0].x >= 5_000);
        assert!(points.last().unwrap().x - points[points.len() - 2].x >= 5_000);
        assert_eq!(points[0].y, points[1].y);
        assert_eq!(points.last().unwrap().y, points[points.len() - 2].y);
    }
}
