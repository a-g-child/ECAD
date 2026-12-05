//! Exact document-space snap rules independent of a renderer, electrical model, or host.
use ecad_domain::*;
use std::collections::BTreeSet;

fn point(x: i64, y: i64) -> DrawingPoint {
    DrawingPoint { x, y }
}
fn view() -> ViewId {
    ViewId::new(1).unwrap()
}
fn anchor(id: u128) -> AnchorId {
    AnchorId::new(id).unwrap()
}
fn setup() -> DrawingDocument {
    let mut drawing = DrawingDocument::default();
    drawing
        .insert_view(DrawingView {
            id: view(),
            name: "Snapping".into(),
            overrides: StylePatch::default(),
        })
        .unwrap();
    drawing
}
fn placed(drawing: &mut DrawingDocument, id: u128, position: DrawingPoint) {
    drawing
        .insert_terminal_anchor(TerminalAnchor {
            label_offset: Default::default(),
            id: anchor(id),
            view: view(),
            terminal: TerminalId::new(id).unwrap(),
            position,
        })
        .unwrap();
}
fn line(drawing: &mut DrawingDocument, id: u128, points: Vec<DrawingPoint>) {
    drawing
        .insert_polyline(DrawingPolyline {
            arc: false,
            corner_radii: [0; 4],
            ellipse: false,
            id: PolylineId::new(id).unwrap(),
            view: view(),
            points,
            appearance: Appearance::default(),
        })
        .unwrap();
}
fn query(position: DrawingPoint, tolerance_um: u32) -> SnapQuery {
    SnapQuery {
        view: view(),
        position,
        settings: SnapSettings {
            tolerance_um,
            terminals: true,
            endpoints: true,
            midpoints: true,
            centres: true,
            quadrants: true,
            intersections: true,
            grid: Some(DrawingGrid {
                origin: point(0, 0),
                spacing: DrawingLength::new(10).unwrap(),
            }),
        },
        excluded: BTreeSet::new(),
    }
}

#[test]
fn source_priority_precedes_distance_and_distance_precedes_stable_typed_identity() {
    let mut drawing = setup();
    for (id, position) in [(3, point(-3, 0)), (1, point(4, 0)), (2, point(3, 0))] {
        placed(&mut drawing, id, position);
    }
    line(&mut drawing, 10, vec![point(0, 0), point(10, 0)]);
    let before = drawing.clone();
    let candidates = drawing.snap_candidates(&query(point(0, 0), 10)).unwrap();
    assert_eq!(
        candidates.iter().map(|c| c.target).collect::<Vec<_>>(),
        vec![
            SnapTarget::Terminal(anchor(2)),
            SnapTarget::Terminal(anchor(3)),
            SnapTarget::Terminal(anchor(1)),
            SnapTarget::PolylineEndpoint {
                polyline: PolylineId::new(10).unwrap(),
                end: SnapEnd::First
            },
            SnapTarget::PolylineEndpoint {
                polyline: PolylineId::new(10).unwrap(),
                end: SnapEnd::Last
            },
            SnapTarget::PolylineMidpoint {
                polyline: PolylineId::new(10).unwrap(),
                segment: 0
            },
            SnapTarget::Grid
        ]
    );
    assert_eq!(candidates[0].distance_squared_um, 9);
    for _ in 0..20 {
        assert_eq!(
            drawing.snap_candidates(&query(point(0, 0), 10)).unwrap(),
            candidates
        );
    }
    assert_eq!(drawing, before);
}

#[test]
fn tolerance_is_an_inclusive_circle_and_zero_requires_an_exact_point() {
    let mut drawing = setup();
    placed(&mut drawing, 1, point(3, 4));
    placed(&mut drawing, 2, point(4, 4));
    placed(&mut drawing, 3, point(0, 0));
    let mut q = query(point(0, 0), 5);
    q.settings.grid = None;
    assert_eq!(
        drawing
            .snap_candidates(&q)
            .unwrap()
            .iter()
            .map(|c| c.target)
            .collect::<Vec<_>>(),
        vec![
            SnapTarget::Terminal(anchor(3)),
            SnapTarget::Terminal(anchor(1))
        ]
    );
    q.settings.tolerance_um = 0;
    assert_eq!(drawing.snap_candidates(&q).unwrap().len(), 1);
    q.settings = SnapSettings::default();
    assert!(drawing.snap_candidates(&q).unwrap().is_empty());
}

#[test]
fn exclusions_are_representation_scoped_and_excluded_anchors_cannot_reappear_as_route_endpoints() {
    let mut drawing = setup();
    placed(&mut drawing, 1, point(0, 0));
    placed(&mut drawing, 2, point(10, 0));
    let route = RouteId::new(1).unwrap();
    drawing
        .insert_route(DrawingRoute {
            id: route,
            view: view(),
            conductor: ConductorId::new(1).unwrap(),
            anchors: [Some(anchor(1)), Some(anchor(2))],
            points: vec![point(0, 0), point(10, 0)],
            mode: RouteMode::Orthogonal,
            appearance: Appearance::default(),
        })
        .unwrap();
    let other = ViewId::new(2).unwrap();
    drawing
        .insert_view(DrawingView {
            id: other,
            name: "Other".into(),
            overrides: StylePatch::default(),
        })
        .unwrap();
    drawing
        .insert_terminal_anchor(TerminalAnchor {
            label_offset: Default::default(),
            id: anchor(3),
            view: other,
            terminal: TerminalId::new(1).unwrap(),
            position: point(0, 0),
        })
        .unwrap();
    let mut q = query(point(0, 0), 10);
    q.settings.midpoints = false;
    q.settings.grid = None;
    q.excluded.insert(ObjectRef::Anchor(anchor(1)));
    assert_eq!(
        drawing
            .snap_candidates(&q)
            .unwrap()
            .iter()
            .map(|c| c.target)
            .collect::<Vec<_>>(),
        vec![
            SnapTarget::Terminal(anchor(2)),
            SnapTarget::RouteEndpoint {
                route,
                end: SnapEnd::Last
            }
        ]
    );
    q.excluded.insert(ObjectRef::Route(route));
    q.excluded.insert(ObjectRef::Anchor(anchor(2)));
    assert!(drawing.snap_candidates(&q).unwrap().is_empty());
    q.view = ViewId::new(99).unwrap();
    assert_eq!(
        drawing.snap_candidates(&q),
        Err(DrawingError::MissingView(q.view))
    );
}

#[test]
fn coincident_targets_remain_distinct_for_explicit_cycling_and_distance_orders_source_peers() {
    let mut drawing = setup();
    line(&mut drawing, 1, vec![point(4, 0), point(0, 0)]);
    line(&mut drawing, 2, vec![point(0, 0), point(8, 0)]);
    let mut q = query(point(0, 0), 10);
    q.settings.terminals = false;
    q.settings.midpoints = false;
    let candidates = drawing.snap_candidates(&q).unwrap();
    assert_eq!(
        candidates[0].target,
        SnapTarget::PolylineEndpoint {
            polyline: PolylineId::new(1).unwrap(),
            end: SnapEnd::Last
        }
    );
    assert_eq!(
        candidates[1].target,
        SnapTarget::PolylineEndpoint {
            polyline: PolylineId::new(2).unwrap(),
            end: SnapEnd::First
        }
    );
    assert_eq!(candidates.last().unwrap().target, SnapTarget::Grid);
    q.excluded
        .insert(ObjectRef::Polyline(PolylineId::new(1).unwrap()));
    assert_eq!(drawing.snap_candidates(&q).unwrap().len(), 3);
}

#[test]
fn grids_handle_negative_half_ties_offset_origins_and_signed_range_boundaries() {
    let drawing = setup();
    let mut q = query(point(-5, -5), 10);
    assert_eq!(
        drawing.snap_candidates(&q).unwrap()[0].position,
        point(-10, -10)
    );
    q.position = point(8, 8);
    q.settings.grid.as_mut().unwrap().origin = point(3, 3);
    assert_eq!(
        drawing.snap_candidates(&q).unwrap()[0].position,
        point(3, 3)
    );
    q.position = point(i64::MIN, i64::MIN);
    q.settings.grid.as_mut().unwrap().origin = point(i64::MAX, i64::MAX);
    assert_eq!(
        drawing.snap_candidates(&q).unwrap()[0].position,
        point(i64::MIN + 5, i64::MIN + 5)
    );
    q.position = point(i64::MAX, i64::MAX);
    q.settings.grid = Some(DrawingGrid {
        origin: point(i64::MIN, i64::MIN),
        spacing: DrawingLength::new(3).unwrap(),
    });
    q.settings.tolerance_um = 0;
    assert_eq!(drawing.snap_candidates(&q).unwrap()[0].position, q.position);
}

#[test]
fn midpoint_and_distance_math_remain_exact_at_full_coordinate_and_tolerance_spans() {
    let mut drawing = setup();
    line(
        &mut drawing,
        1,
        vec![point(i64::MIN, i64::MIN), point(i64::MAX, i64::MAX)],
    );
    line(&mut drawing, 2, vec![point(-2, 0), point(-1, -1)]);
    let mut q = query(point(0, 0), 3);
    q.settings.grid = None;
    let midpoints: Vec<_> = drawing
        .snap_candidates(&q)
        .unwrap()
        .into_iter()
        .filter(|c| matches!(c.target, SnapTarget::PolylineMidpoint { .. }))
        .collect();
    assert_eq!(midpoints[0].position, point(-1, -1));
    assert_eq!(midpoints[1].position, point(-2, -1));
    placed(&mut drawing, 1, point(i64::from(u32::MAX), 0));
    placed(
        &mut drawing,
        2,
        point(i64::from(u32::MAX), i64::from(u32::MAX)),
    );
    q.settings = SnapSettings {
        terminals: true,
        tolerance_um: u32::MAX,
        ..SnapSettings::default()
    };
    let candidates = drawing.snap_candidates(&q).unwrap();
    assert_eq!(candidates.len(), 1);
    assert_eq!(
        candidates[0].distance_squared_um,
        u128::from(u32::MAX).pow(2)
    );
}

#[test]
fn ellipse_references_follow_reversed_bounds_and_respect_source_settings_and_exclusions() {
    let mut drawing = setup();
    let id = PolylineId::new(1).unwrap();
    drawing
        .insert_polyline(DrawingPolyline {
            arc: false,
            corner_radii: [0; 4],
            ellipse: true,
            id,
            view: view(),
            appearance: Appearance::default(),
            points: vec![point(8, 10), point(-5, -7)],
        })
        .unwrap();
    let mut q = query(point(1, 1), 0);
    q.settings.grid = None;
    let centre = SnapTarget::ArtworkCentre(id);
    for (position, target) in [
        (point(1, 1), centre),
        (
            point(1, -7),
            SnapTarget::EllipseQuadrant {
                polyline: id,
                quadrant: SnapQuadrant::Top,
            },
        ),
        (
            point(8, 1),
            SnapTarget::EllipseQuadrant {
                polyline: id,
                quadrant: SnapQuadrant::Right,
            },
        ),
        (
            point(1, 10),
            SnapTarget::EllipseQuadrant {
                polyline: id,
                quadrant: SnapQuadrant::Bottom,
            },
        ),
        (
            point(-5, 1),
            SnapTarget::EllipseQuadrant {
                polyline: id,
                quadrant: SnapQuadrant::Left,
            },
        ),
    ] {
        q.position = position;
        assert_eq!(
            drawing.snap_candidates(&q).unwrap(),
            vec![SnapCandidate {
                target,
                position,
                distance_squared_um: 0
            }]
        );
    }
    q.position = point(1, 1);
    q.settings.tolerance_um = 30;
    q.excluded.insert(ObjectRef::Polyline(id));
    assert!(drawing.snap_candidates(&q).unwrap().is_empty());
    q.excluded.clear();
    q.settings.centres = false;
    q.settings.quadrants = false;
    assert!(drawing.snap_candidates(&q).unwrap().is_empty());
}

#[test]
fn centre_snap_recognises_a_rectangle_without_treating_open_paths_as_rectangles() {
    let mut drawing = setup();
    let outline = DrawingRectangle::from_corners(point(-10, -10), point(20, 20))
        .unwrap()
        .outline();
    line(&mut drawing, 1, outline.to_vec());
    line(&mut drawing, 2, outline[..4].to_vec());
    let mut q = query(point(5, 5), 0);
    q.settings.grid = None;
    let candidates = drawing.snap_candidates(&q).unwrap();
    assert_eq!(candidates.len(), 1);
    assert_eq!(
        candidates[0].target,
        SnapTarget::ArtworkCentre(PolylineId::new(1).unwrap())
    );
}

#[test]
fn intersection_capture_requires_finite_perpendicular_segments_in_scope() {
    let mut drawing = setup();
    line(&mut drawing, 1, vec![point(20, 5), point(-20, 5)]);
    line(&mut drawing, 2, vec![point(7, 13), point(7, -15)]);
    line(&mut drawing, 3, vec![point(8, 7), point(8, 20)]);
    let mut q = query(point(10, 9), 5);
    let crossings = |q: &SnapQuery| {
        drawing
            .snap_candidates(q)
            .unwrap()
            .into_iter()
            .filter(|c| matches!(c.target, SnapTarget::Intersection { .. }))
            .map(|c| c.position)
            .collect::<Vec<_>>()
    };
    assert_eq!(crossings(&q), [point(7, 5)]);
    q.settings.tolerance_um = 4;
    assert!(crossings(&q).is_empty());
    q.position = point(7, 5);
    q.excluded
        .insert(ObjectRef::Polyline(PolylineId::new(1).unwrap()));
    assert!(crossings(&q).is_empty());
    q.excluded.clear();
    q.settings.intersections = false;
    assert!(crossings(&q).is_empty());
}

#[test]
fn finite_oblique_segments_capture_fractional_crossings_at_large_origins() {
    use SnapPrimitive::Segment;
    let x = i64::MAX - 100;
    let a = Segment(point(x, 0), point(x + 5, 5));
    let b = Segment(point(x, 5), point(x + 5, 0));
    assert_eq!(a.intersections(b), [point(x + 3, 3)]);
    assert_eq!(b.intersections(a), a.intersections(b));
    assert!(
        a.intersections(Segment(point(x + 2, 2), point(x + 4, 4)))
            .is_empty()
    );
    assert!(
        a.intersections(Segment(point(x, 4), point(x + 1, 3)))
            .is_empty()
    );
}

#[test]
fn finite_lines_hit_clip_and_touch_curves() {
    use SnapPrimitive::{Ellipse, Segment};
    let e = Ellipse(point(5000, 5000), point(-5000, -5000));
    let secant = Segment(point(-6000, -8000), point(6000, 8000));
    assert_eq!(
        secant.intersections(e),
        [point(-3000, -4000), point(3000, 4000)]
    );
    assert_eq!(
        e.intersections(Segment(point(0, 0), point(6000, 8000))),
        [point(3000, 4000)]
    );
    assert_eq!(
        e.intersections(Segment(point(-1000, 7000), point(7000, 1000))),
        [point(3000, 4000)]
    );
    assert!(
        e.intersections(Segment(point(-1000, 7001), point(7000, 1001)))
            .is_empty()
    );
}

#[test]
fn ellipse_pairs_report_all_distinct_crossings_and_tangencies() {
    use SnapPrimitive::Ellipse;
    let oval = Ellipse(point(-5000, -2500), point(5000, 2500));
    let tall = Ellipse(point(-2500, -5000), point(2500, 5000));
    assert_eq!(
        oval.intersections(tall),
        [
            point(-2236, -2236),
            point(-2236, 2236),
            point(2236, -2236),
            point(2236, 2236)
        ]
    );
    assert_eq!(tall.intersections(oval), oval.intersections(tall));
    assert!(oval.intersections(oval).is_empty());
    let circle = |x: i64, y: i64, r: i64| Ellipse(point(x - r, y - r), point(x + r, y + r));
    assert_eq!(
        circle(0, 0, 5000).intersections(circle(6000, 0, 5000)),
        [point(3000, -4000), point(3000, 4000)]
    );
    assert_eq!(
        circle(0, 0, 5000).intersections(circle(6000, 8000, 5000)),
        [point(3000, 4000)]
    );
    assert!(
        circle(0, 0, 5000)
            .intersections(circle(6001, 8000, 5000))
            .is_empty()
    );
    assert_eq!(
        circle(0, 0, 5000).intersections(circle(0, 4000, 1000)),
        [point(0, 5000)]
    );
}

#[test]
fn construction_relations_use_the_accepted_start_finite_edges_and_cursor_tolerance() {
    use LineRelation::{Nearest, Perpendicular, Tangent};
    use SnapPrimitive::{Ellipse, Segment};
    let target = |mode, start, cursor, radius, shape| {
        let mut query = LineCapture::new(mode, start, cursor, radius);
        query.consider(shape);
        query.position()
    };
    let edge = Segment(point(0, 0), point(100, 100));
    assert_eq!(
        target(Perpendicular, point(20, 0), point(12, 10), 2, edge),
        Some(point(10, 10))
    );
    assert_eq!(
        target(Perpendicular, point(20, 0), point(13, 10), 2, edge),
        None
    );
    assert_eq!(
        target(Perpendicular, point(-10, 0), point(0, 0), 10, edge),
        None
    );
    assert_eq!(
        target(Nearest, point(20, 0), point(38, 42), 3, edge),
        Some(point(40, 40))
    );
    assert_eq!(
        target(Nearest, point(20, 0), point(102, 102), 3, edge),
        Some(point(100, 100))
    );
    let oval = Ellipse(point(-5000, -2500), point(5000, 2500));
    for y in [-2000, 2000] {
        // x/rx = 3/5, y/ry = ±4/5, tangent intercept x = rx/(3/5).
        assert_eq!(
            target(Tangent, point(8333, 0), point(3001, y), 3, oval),
            Some(point(3000, y))
        );
    }
    assert_eq!(target(Tangent, point(0, 0), point(5000, 0), 5, oval), None);
    // Outward normal at (3000,2000) has direction (3,8).
    assert_eq!(
        target(Perpendicular, point(3300, 2800), point(3001, 2000), 3, oval),
        Some(point(3000, 2000))
    );
    assert_eq!(
        target(Nearest, point(0, 0), point(3003, 2008), 10, oval),
        Some(point(3000, 2000))
    );
}

#[test]
fn rounded_rectangle_snaps_to_the_fillet_and_trims_the_original_corner() {
    let outline = DrawingRectangle::from_corners(point(0, 0), point(10000, 8000))
        .unwrap()
        .outline();
    let sides = DrawingRectangle::rounded_sides(&outline, [2000, 0, 0, 2000]).unwrap();
    let arc = sides[0].1.unwrap();
    let hits = arc.intersections(SnapPrimitive::Segment(point(0, 0), point(4000, 4000)));
    assert_eq!(hits, vec![point(586, 586)]);
    let mut nearest = LineCapture::new(LineRelation::Nearest, point(10000, 10000), point(0, 0), 1);
    nearest.artwork_path(&outline, [2000, 0, 0, 2000]);
    assert_eq!(nearest.position(), None);
    let mut on_arc = LineCapture::new(
        LineRelation::Nearest,
        point(10000, 10000),
        point(586, 586),
        2,
    );
    on_arc.artwork_path(&outline, [2000, 0, 0, 2000]);
    assert_eq!(on_arc.position(), Some(point(586, 586)));
}
