//! Exact representation reflection, route ownership, history and versioned persistence.
use super::support::*;
use ecad_adapters::{decode_project, encode_project};
use ecad_app::*;
use ecad_domain::*;

fn selection() -> [ObjectRef; 3] {
    [
        ObjectRef::Symbol(SymbolRepresentationId::new(1).unwrap()),
        ObjectRef::Symbol(SymbolRepresentationId::new(2).unwrap()),
        ObjectRef::Anchor(AnchorId::new(12).unwrap()),
    ]
}
#[test]
fn both_axes_transform_complete_routes_and_round_trip_history_and_storage() {
    for axis in [MirrorAxis::Vertical, MirrorAxis::Horizontal] {
        let mut session = wired();
        let before = session.project().clone();
        let transform = DrawingTransform::Mirror {
            pivot: DrawingPoint {
                x: 13_000,
                y: 7_000,
            },
            axis,
        };
        let preview =
            preview_layout(&session, selection(), LayoutOperation::Transform(transform)).unwrap();
        assert_eq!(preview.affected_routes().len(), 1);
        assert_eq!(preview.geometry_changed().len(), 2);
        assert_eq!(session.project(), &before);
        let undo = session.undo_len();
        session.apply_layout_preview(preview).unwrap();
        assert_eq!(session.undo_len(), undo + 1);
        let after = session.project().clone();
        for old in before.symbol_representations() {
            let new = after.symbol_representation(old.id).unwrap();
            assert_eq!(new.origin, transform.point(old.origin).unwrap());
            assert_eq!(new.symbol, old.symbol);
            assert_eq!(new.pins, old.pins);
            assert_eq!(
                after.symbol_revision(new.symbol),
                before.symbol_revision(old.symbol)
            );
        }
        for old in before.drawing().terminal_anchors() {
            assert_eq!(
                after.drawing().terminal_anchor(old.id).unwrap().position,
                transform.point(old.position).unwrap()
            );
        }
        let old = before.drawing().route(RouteId::new(1).unwrap()).unwrap();
        let new = after.drawing().route(old.id).unwrap();
        assert_eq!(
            new.points,
            old.points
                .iter()
                .map(|p| transform.point(*p).unwrap())
                .collect::<Vec<_>>()
        );
        assert_eq!(new.anchors, old.anchors);
        assert_eq!(new.conductor, old.conductor);
        assert_eq!(
            after.conductor(new.conductor),
            before.conductor(old.conductor)
        );
        let encoded = encode_project(&after).unwrap();
        let mut raw: serde_json::Value = serde_json::from_str(&encoded).unwrap();
        assert_eq!(raw["schema_version"], 34);
        assert_eq!(raw["symbols"]["schema_version"], 4);
        assert_eq!(decode_project(&encoded).unwrap(), after);
        raw["schema_version"] = 33.into();
        assert!(decode_project(&raw.to_string()).is_err());
        raw["schema_version"] = 34.into();
        raw["symbols"]["schema_version"] = 3.into();
        assert!(decode_project(&raw.to_string()).is_err());
        raw["symbols"]["schema_version"] = 4.into();
        raw["symbols"]["representations"][0]["mirrored"] = serde_json::json!([false, false]);
        assert!(decode_project(&raw.to_string()).is_err()); // persisted anchors disagree
        session.undo(session.revision()).unwrap();
        assert_eq!(session.project(), &before);
        session.redo(session.revision()).unwrap();
        assert_eq!(session.project(), &after);
        let twice =
            preview_layout(&session, selection(), LayoutOperation::Transform(transform)).unwrap();
        session.apply_layout_preview(twice).unwrap();
        assert_eq!(session.project(), &before);
        assert_eq!(
            encode_project(session.project()).unwrap(),
            encode_project(&before).unwrap()
        );
    }
}
#[test]
fn fixed_origin_reflection_is_an_edit_and_boundary_route_undo_is_exact() {
    let mut session = wired();
    let before = session.project().clone();
    let selected = [selection()[0]];
    let preview = preview_layout(
        &session,
        selected,
        LayoutOperation::Transform(DrawingTransform::Mirror {
            pivot: DrawingPoint::default(),
            axis: MirrorAxis::Vertical,
        }),
    )
    .unwrap();
    assert!(preview.changes().is_empty());
    assert_eq!(preview.geometry_changed().len(), 1);
    assert_eq!(preview.affected_routes().len(), 1);
    session.apply_layout_preview(preview).unwrap();
    session.project().validate().unwrap();
    assert_eq!(
        session
            .project()
            .symbol_representation(SymbolRepresentationId::new(2).unwrap()),
        before.symbol_representation(SymbolRepresentationId::new(2).unwrap())
    );
    session.undo(session.revision()).unwrap();
    assert_eq!(session.project(), &before);
    let revision = session.revision();
    let redo = session.redo_len();
    assert!(
        preview_layout(
            &session,
            selected,
            LayoutOperation::Transform(DrawingTransform::Mirror {
                pivot: DrawingPoint { x: i64::MAX, y: 0 },
                axis: MirrorAxis::Vertical,
            })
        )
        .is_err()
    );
    assert_eq!(session.project(), &before);
    assert_eq!(session.revision(), revision);
    assert_eq!(session.redo_len(), redo);
}
#[test]
fn mirrored_symbol_moves_without_losing_orientation() {
    let mut session = wired();
    let preview = preview_layout(
        &session,
        [selection()[0]],
        LayoutOperation::Transform(DrawingTransform::Mirror {
            pivot: DrawingPoint::default(),
            axis: MirrorAxis::Horizontal,
        }),
    )
    .unwrap();
    session.apply_layout_preview(preview).unwrap();
    let reflected = session.project().clone();
    session
        .execute(
            session.revision(),
            SymbolCommand::Move(origins(&[(1, 10_000, 20_000)])).into(),
        )
        .unwrap();
    assert_eq!(
        session
            .project()
            .symbol_representation(SymbolRepresentationId::new(1).unwrap())
            .unwrap()
            .mirrored,
        [false, true]
    );
    session.undo(session.revision()).unwrap();
    assert_eq!(session.project(), &reflected);
}

#[test]
fn mixed_symbol_standalone_anchor_and_ellipse_reflect_together_and_reopen() {
    let mut project = wired().project().clone();
    let route = project
        .remove_drawing_route(RouteId::new(1).unwrap())
        .unwrap();
    project
        .remove_symbol_representation(SymbolRepresentationId::new(2).unwrap())
        .unwrap();
    project
        .insert_terminal_anchor(TerminalAnchor {
            label_offset: Default::default(),
            id: AnchorId::new(21).unwrap(),
            view: ViewId::new(1).unwrap(),
            terminal: TerminalId::new(21).unwrap(),
            position: *route.points.last().unwrap(),
        })
        .unwrap();
    project.insert_drawing_route(route.clone()).unwrap();
    let ellipse = DrawingPolyline {
        arc: false,
        corner_radii: [0; 4],
        id: PolylineId::new(1).unwrap(),
        view: ViewId::new(1).unwrap(),
        ellipse: true,
        points: vec![
            DrawingPoint { x: 1000, y: 2000 },
            DrawingPoint { x: 3000, y: 6000 },
        ],
        appearance: Appearance::default(),
    };
    let mut drawing = project.drawing().clone();
    drawing.insert_polyline(ellipse.clone()).unwrap();
    project.replace_drawing(drawing).unwrap();
    let before = project.clone();
    let mut session = Session::new(project);
    let transform = DrawingTransform::Mirror {
        pivot: DrawingPoint::default(),
        axis: MirrorAxis::Horizontal,
    };
    let preview = preview_layout(
        &session,
        [
            selection()[0],
            selection()[2],
            ObjectRef::Anchor(AnchorId::new(21).unwrap()),
            ObjectRef::Polyline(ellipse.id),
        ],
        LayoutOperation::Transform(transform),
    )
    .unwrap();
    session.apply_layout_preview(preview).unwrap();
    assert_eq!(
        session.project().drawing().route(route.id).unwrap().points,
        route
            .points
            .iter()
            .map(|p| transform.point(*p).unwrap())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        session
            .project()
            .drawing()
            .polyline(ellipse.id)
            .unwrap()
            .points,
        ellipse
            .points
            .iter()
            .map(|p| transform.point(*p).unwrap())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        decode_project(&encode_project(session.project()).unwrap()).unwrap(),
        *session.project()
    );
    session.undo(session.revision()).unwrap();
    assert_eq!(session.project(), &before);
}
