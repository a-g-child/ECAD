//! Simultaneous spans retain original indices, topology and one exact undo transaction.
#[path = "symbols/support.rs"]
#[allow(dead_code)]
mod support;
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use std::collections::{BTreeMap, BTreeSet};
fn point(x: i64, y: i64) -> DrawingPoint {
    DrawingPoint { x, y }
}
fn view() -> ViewId {
    ViewId::new(1).unwrap()
}
fn wire(n: u128) -> RouteId {
    RouteId::new(n).unwrap()
}
fn spans(values: &[(u128, &[usize])]) -> BTreeMap<RouteId, BTreeSet<usize>> {
    values
        .iter()
        .map(|(id, s)| (wire(*id), s.iter().copied().collect()))
        .collect()
}
fn fixture() -> Session {
    let mut s = support::wired();
    let original = s.project().drawing().route(wire(1)).unwrap().clone();
    for n in 2..=3 {
        let conductor = ConductorId::new(n).unwrap();
        let mut route = original.clone();
        route.id = wire(n);
        route.conductor = conductor;
        route.points[2].y += (n as i64 - 1) * 10000;
        route.points[3].y += (n as i64 - 1) * 10000;
        let original_wire = s.project().conductor(original.conductor).unwrap();
        s.execute_batch(
            s.revision(),
            vec![
                Command::InsertConductor(Conductor::new(
                    conductor,
                    original_wire.endpoint(End::A),
                    original_wire.endpoint(End::B),
                )),
                Command::Route(RouteCommand::Insert(route)),
            ],
        )
        .unwrap();
    }
    s
}
fn commit(
    d: &mut Document<JsonFile>,
    preview: RouteSegmentPreview,
    context: Option<ActionContext>,
) -> Result<ActionOutcome, ActionDispatchError<ProjectFileError>> {
    let mut ctx = context.unwrap_or_else(|| ActionContext::for_session(d.session()));
    ctx.view = Some(view());
    if ctx.selection.is_empty() {
        ctx.selection = preview
            .routes()
            .iter()
            .map(|r| ObjectRef::Route(r.id))
            .collect();
        ctx.route_segments = preview.segments().clone();
    }
    ActionDispatcher::default().invoke(
        &ActionRegistry::builtins(),
        ActionInvocation {
            input_id: InputId::new(1).unwrap(),
            action: ActionId::new("drawing.route.edit_segment").unwrap(),
            source: InvocationSource::Toolbar,
            repeat: false,
            context: ctx,
            parameters: ActionParameters::RouteSegment(Box::new(preview)),
        },
        Some(d),
    )
}
#[test]
fn parallel_spans_keep_their_spacing_and_commit_one_exact_saved_undo_step() {
    let s = fixture();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("groups.json");
    let mut d = Document::new(s.project().clone(), JsonFile::new(&path));
    d.save().unwrap();
    let before = d.session().project().clone();
    let revision = d.session().revision();
    let preview = preview_route_segments(
        d.session(),
        view(),
        spans(&[(1, &[2]), (2, &[2]), (3, &[2])]),
        point(0, 5000),
    )
    .unwrap();
    assert_eq!(d.session().project(), &before);
    assert_eq!(d.session().revision(), revision);
    for (i, r) in preview.routes().iter().enumerate() {
        assert_eq!(r.points[2].y, 25000 + i as i64 * 10000);
        assert_eq!(r.anchors, before.drawing().route(r.id).unwrap().anchors);
    }
    commit(&mut d, preview.clone(), None).unwrap();
    assert_eq!(d.session().undo_len(), 1);
    let after = d.session().project().clone();
    assert_eq!(
        after.conductors().collect::<Vec<_>>(),
        before.conductors().collect::<Vec<_>>()
    );
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &before);
    assert!(commit(&mut d, preview, None).is_err());
    assert_eq!(d.session().project(), &before);
    d.redo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &after);
    d.save().unwrap();
    assert_eq!(
        Document::open(JsonFile::new(&path))
            .unwrap()
            .session()
            .project(),
        &after
    );
}
#[test]
fn adjacent_mixed_orientation_spans_share_the_corner_once_and_preserve_pins() {
    let s = fixture();
    let p = preview_route_segments(&s, view(), spans(&[(1, &[1, 2])]), point(5000, 7000)).unwrap();
    assert_eq!(
        p.route().points,
        vec![
            point(25000, 5000),
            point(45000, 5000),
            point(45000, 27000),
            point(75000, 27000),
            point(75000, 5000)
        ]
    );
    assert_eq!(
        s.project().drawing().route(wire(1)).unwrap().points[2],
        point(40000, 20000)
    );
}
#[test]
fn terminal_and_disjoint_spans_use_original_indices_and_fixed_anchor_elbows() {
    let s = fixture();
    let p = preview_route_segments(&s, view(), spans(&[(1, &[0, 2])]), point(999, 7000)).unwrap();
    assert_eq!(
        p.route().points,
        vec![
            point(25000, 5000),
            point(25000, 12000),
            point(40000, 12000),
            point(40000, 27000),
            point(75000, 27000),
            point(75000, 5000)
        ]
    );
}
#[test]
fn zero_offsets_preserve_authored_points_and_do_not_consume_redo_or_history() {
    let s = fixture();
    let dir = tempfile::tempdir().unwrap();
    let mut d = Document::new(
        s.project().clone(),
        JsonFile::new(dir.path().join("no-op.json")),
    );
    d.execute(
        d.session().revision(),
        Command::ReplaceWireNumbers([(ConductorId::new(1).unwrap(), Some("REDO".into()))].into()),
    )
    .unwrap();
    d.undo(d.session().revision()).unwrap();
    let before = d.session().project().clone();
    let rev = d.session().revision();
    let p = preview_route_segments(
        d.session(),
        view(),
        spans(&[(1, &[0, 1, 2]), (2, &[2])]),
        point(0, 0),
    )
    .unwrap();
    commit(&mut d, p, None).unwrap();
    assert_eq!(d.session().project(), &before);
    assert_eq!(d.session().revision(), rev);
    assert_eq!(d.session().undo_len(), 0);
    assert_eq!(d.session().redo_len(), 1);
}
#[test]
fn changed_indices_foreign_views_invalid_modes_and_overflow_reject_without_partial_edits() {
    let s = fixture();
    let dir = tempfile::tempdir().unwrap();
    let mut d = Document::new(
        s.project().clone(),
        JsonFile::new(dir.path().join("reject.json")),
    );
    let before = d.session().project().clone();
    let rev = d.session().revision();
    let p = preview_route_segments(
        d.session(),
        view(),
        spans(&[(1, &[2]), (2, &[2])]),
        point(0, 5000),
    )
    .unwrap();
    let mut context = ActionContext::for_session(d.session());
    context.selection = [ObjectRef::Route(wire(1)), ObjectRef::Route(wire(2))].into();
    context.route_segments = spans(&[(1, &[0]), (2, &[2])]);
    assert!(commit(&mut d, p, Some(context)).is_err());
    for invalid in [spans(&[(1, &[99])]), BTreeMap::new()] {
        assert!(preview_route_segments(d.session(), view(), invalid, point(0, 1)).is_err());
    }
    assert!(
        preview_route_segments(
            d.session(),
            ViewId::new(2).unwrap(),
            spans(&[(1, &[2])]),
            point(0, 1)
        )
        .is_err()
    );
    let mut route = before.drawing().route(wire(1)).unwrap().clone();
    route.mode = RouteMode::Free;
    assert!(route.nudged_segments(&[2].into(), point(0, 1)).is_err());
    route.mode = RouteMode::Orthogonal;
    route.points = vec![point(0, i64::MAX), point(100, i64::MAX)];
    assert!(route.nudged_segments(&[0].into(), point(0, 1)).is_err());
    assert_eq!(d.session().project(), &before);
    assert_eq!(d.session().revision(), rev);
    assert_eq!(d.session().undo_len(), 0);
}
#[test]
fn free_ends_move_and_collinear_authored_spans_keep_unselected_supporting_lines() {
    let s = fixture();
    let mut route = s.project().drawing().route(wire(1)).unwrap().clone();
    route.anchors = [None, None];
    route.points = vec![point(0, 0), point(10, 0), point(20, 0), point(20, 20)];
    let p = route.nudged_segments(&[0].into(), point(0, 5)).unwrap();
    assert_eq!(
        p.points,
        vec![
            point(0, 5),
            point(10, 5),
            point(10, 0),
            point(20, 0),
            point(20, 20)
        ]
    );
    assert_eq!(
        route.nudged_segments(&[0].into(), point(0, 0)).unwrap(),
        route
    );
}

#[test]
fn single_span_groups_match_existing_edits_in_both_axes_directions_and_offset_signs() {
    let s = fixture();
    let base = s.project().drawing().route(wire(1)).unwrap();
    for transpose in [false, true] {
        for reverse in [false, true] {
            let mut route = base.clone();
            if transpose {
                for p in &mut route.points {
                    std::mem::swap(&mut p.x, &mut p.y);
                }
            }
            if reverse {
                route.points.reverse();
                route.anchors.reverse();
            }
            for index in 0..route.points.len() - 1 {
                for delta in [-5000, 5000] {
                    let horizontal = route.points[index].y == route.points[index + 1].y;
                    let coordinate_um = if horizontal {
                        route.points[index].y
                    } else {
                        route.points[index].x
                    } + delta;
                    let expected = route
                        .edited(&RouteEdit::MoveSegment {
                            index,
                            coordinate_um,
                        })
                        .unwrap();
                    let actual = route
                        .nudged_segments(&[index].into(), point(delta, delta))
                        .unwrap();
                    assert_eq!(
                        actual, expected,
                        "axis={transpose}, reverse={reverse}, span={index}, delta={delta}"
                    );
                }
            }
        }
    }
}
