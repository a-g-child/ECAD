//! Symbol identity/mapping/owned-route history contracts through real sessions and persistence.
#[path = "symbols/adoption.rs"]
mod adoption;
#[path = "symbols/group_move.rs"]
mod group_move;
#[path = "symbols/mirroring.rs"]
mod mirroring;
#[path = "symbols/persistence.rs"]
mod persistence;
#[path = "symbols/support.rs"]
mod support;
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use std::sync::Arc;
use support::*;

#[test]
fn placement_is_one_transaction_and_repeated_symbols_are_not_extra_equipment() {
    let mut s = Session::new(project());
    let empty = s.project().clone();
    s.execute_batch(s.revision(), place(1, 0)).unwrap();
    let placed = s.project().clone();
    assert_eq!(placed.devices().count(), 1);
    assert_eq!(placed.symbol_revisions().len(), 1);
    assert_eq!(placed.drawing().terminal_anchors().len(), 2);
    assert_eq!(s.undo_len(), 1);
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &empty);
    s.redo(s.revision()).unwrap();
    assert_eq!(s.project(), &placed);
    s.execute(
        s.revision(),
        SymbolCommand::InsertRepresentation(Box::new(representation(
            3,
            1,
            DrawingPoint { x: 60_000, y: 0 },
        )))
        .into(),
    )
    .unwrap();
    assert_eq!(s.project().devices().count(), 1);
    assert_eq!(s.project().symbol_representations().len(), 2);
    assert_eq!(s.project().drawing().terminal_anchors().len(), 4);
    assert_eq!(ConnectionReport::from_session(&s).devices().len(), 1);
    let id = SymbolRepresentationId::new(3).unwrap();
    s.execute(s.revision(), SymbolCommand::RemoveRepresentation(id).into())
        .unwrap();
    assert_eq!(
        s.project().device(DeviceId::new(1).unwrap()),
        placed.device(DeviceId::new(1).unwrap())
    );
    s.project().validate().unwrap();
}
#[test]
fn failed_mapping_rolls_back_definition_and_device_and_preserves_redo() {
    let mut s = Session::new(project());
    s.execute_batch(s.revision(), place(1, 0)).unwrap();
    s.undo(s.revision()).unwrap();
    let before = s.project().clone();
    let revision = s.revision();
    let redo = s.redo_len();
    let mut commands = place(2, 0);
    let mut r = representation(2, 2, DrawingPoint::default());
    r.pins
        .get_mut(&SymbolPinId::new(1).unwrap())
        .unwrap()
        .terminal = TerminalId::new(999).unwrap();
    commands.pop();
    commands.push(SymbolCommand::InsertRepresentation(Box::new(r)).into());
    assert!(s.execute_batch(revision, commands).is_err());
    assert_eq!(s.project(), &before);
    assert_eq!(s.revision(), revision);
    assert_eq!(s.redo_len(), redo);
    s.redo(s.revision()).unwrap();
    assert_eq!(s.project().devices().count(), 1);
}
#[test]
fn mappings_reject_wrong_device_duplicate_terminals_missing_pins_and_used_anchor_ids() {
    let mut p = project();
    p.insert_symbol_revision(body()).unwrap();
    p.insert_device(device(1)).unwrap();
    p.insert_device(device(2)).unwrap();
    let original = representation(1, 1, DrawingPoint::default());
    let before = p.clone();
    for case in 0..4 {
        let mut r = original.clone();
        match case {
            0 => r.device = DeviceId::new(2).unwrap(),
            1 => {
                r.pins
                    .get_mut(&SymbolPinId::new(2).unwrap())
                    .unwrap()
                    .terminal = TerminalId::new(11).unwrap()
            }
            2 => {
                r.pins.remove(&SymbolPinId::new(1).unwrap());
            }
            _ => {
                r.pins
                    .get_mut(&SymbolPinId::new(2).unwrap())
                    .unwrap()
                    .anchor = AnchorId::new(11).unwrap()
            }
        }
        assert!(p.insert_symbol_representation(r).is_err());
        assert_eq!(p, before);
    }
    p.insert_symbol_representation(original).unwrap();
    let before = p.clone();
    let mut r = representation(2, 2, DrawingPoint::default());
    r.pins
        .get_mut(&SymbolPinId::new(1).unwrap())
        .unwrap()
        .anchor = AnchorId::new(11).unwrap();
    assert!(p.insert_symbol_representation(r).is_err());
    assert_eq!(p, before);
    assert!(p.remove_symbol_revision(pin()).is_err());
    assert_eq!(p, before);
}
#[test]
fn owned_pins_cannot_be_detached_by_generic_moves_transforms_removal_or_drawing_replacement() {
    let mut s = wired();
    let p = s.project().clone();
    let mut candidate = p.clone();
    let anchor = AnchorId::new(11).unwrap();
    assert!(
        candidate
            .move_terminal_anchor(anchor, DrawingPoint { x: 4, y: 5 })
            .is_err()
    );
    assert!(
        candidate
            .move_terminal_anchors([(anchor, DrawingPoint { x: 4, y: 5 })].into())
            .is_err()
    );
    assert!(
        candidate
            .transform_terminal_anchors(
                [anchor].into(),
                DrawingTransform::Rotate {
                    pivot: DrawingPoint::default(),
                    turn: QuarterTurn::Half
                }
            )
            .is_err()
    );
    assert!(candidate.remove_terminal_anchor(anchor).is_err());
    let layout = p.drawing().route_layout([anchor]).unwrap();
    assert!(candidate.restore_route_layout(layout).is_err());
    assert!(
        candidate
            .remove_symbol_representation(SymbolRepresentationId::new(1).unwrap())
            .is_err()
    );
    assert!(candidate.remove_device(DeviceId::new(1).unwrap()).is_err());
    let mut drawing = p.drawing().clone();
    drawing
        .move_terminal_anchor(anchor, DrawingPoint { x: 2, y: 3 })
        .unwrap();
    assert!(candidate.replace_drawing(drawing).is_err());
    assert_eq!(candidate, p);
    // Generic command rejection also rolls back unrelated preceding edits in a batch.
    let revision = s.revision();
    assert!(
        s.execute_batch(
            revision,
            vec![
                Command::SetProperty {
                    target: ObjectRef::Device(DeviceId::new(1).unwrap()),
                    property: PropertyId::Designation,
                    value: PropertyValue::Text("Changed".into())
                },
                Command::Route(RouteCommand::MoveAnchor {
                    anchor,
                    position: DrawingPoint { x: 2, y: 3 }
                })
            ]
        )
        .is_err()
    );
    assert_eq!(s.project(), &p);
    assert_eq!(s.revision(), revision);
}
#[test]
fn symbol_group_moves_shared_routes_once_and_undo_restores_every_vertex_and_index() {
    let mut s = wired();
    let before = s.project().clone();
    let old_route = before
        .drawing()
        .route(RouteId::new(1).unwrap())
        .unwrap()
        .clone();
    s.execute(
        s.revision(),
        SymbolCommand::Move(origins(&[(1, 10_000, 7_000), (2, 90_000, 7_000)])).into(),
    )
    .unwrap();
    let after = s.project().clone();
    after.validate().unwrap();
    let route = after.drawing().route(RouteId::new(1).unwrap()).unwrap();
    assert_eq!(route.conductor, old_route.conductor);
    assert_eq!(route.anchors, old_route.anchors);
    assert_eq!(
        route.points,
        old_route
            .points
            .iter()
            .map(|p| p
                .translated(DrawingPoint {
                    x: 10_000,
                    y: 7_000
                })
                .unwrap())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        after.conductor(route.conductor),
        before.conductor(route.conductor)
    );
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
    s.redo(s.revision()).unwrap();
    assert_eq!(s.project(), &after);
    let count = s.undo_len();
    let revision = s.revision();
    assert!(
        !s.execute(
            revision,
            SymbolCommand::Move(origins(&[(1, 10_000, 7_000), (2, 90_000, 7_000)])).into()
        )
        .unwrap()
    );
    assert_eq!(s.revision(), revision);
    assert_eq!(s.undo_len(), count);
    s.execute(
        s.revision(),
        SymbolCommand::Move(origins(&[(1, 20_000, -2_000)])).into(),
    )
    .unwrap();
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &after); // exact external-leg geometry
    let before = s.project().clone();
    let revision = s.revision();
    let redo = s.redo_len();
    assert!(
        s.execute(
            revision,
            SymbolCommand::Move(origins(&[(1, i64::MAX, 0)])).into()
        )
        .is_err()
    );
    assert_eq!(s.project(), &before);
    assert_eq!(s.revision(), revision);
    assert_eq!(s.redo_len(), redo);
}
#[test]
fn restore_cannot_rebind_pins_change_styles_or_omit_touching_routes() {
    let mut s = wired();
    let original = s
        .project()
        .symbol_layout([SymbolRepresentationId::new(1).unwrap()])
        .unwrap();
    s.execute(
        s.revision(),
        SymbolCommand::Move(origins(&[(1, 10_000, 8_000)])).into(),
    )
    .unwrap();
    let before = s.project().clone();
    for case in 0..4 {
        let mut value = original.clone();
        match case {
            0 => value.representations[0].device = DeviceId::new(2).unwrap(),
            1 => value.routes.routes.clear(),
            2 => value.routes.anchors[0].position.x += 1,
            _ => {
                value.representations[0]
                    .text_appearance
                    .overrides
                    .text_height = Some(DrawingLength::new(999).unwrap())
            }
        }
        assert!(
            s.execute(s.revision(), SymbolCommand::Restore(Box::new(value)).into())
                .is_err()
        );
        assert_eq!(s.project(), &before);
    }
}
#[test]
fn saved_bodies_are_immutable_and_reject_invalid_or_duplicate_pin_content() {
    let mut p = project();
    assert!(p.insert_symbol_revision(body()).unwrap());
    assert!(!p.insert_symbol_revision(body()).unwrap());
    let before = p.clone();
    let bad = SymbolRevision::new(
        pin(),
        "Other".into(),
        body().strokes().to_vec(),
        body().pins().cloned().collect(),
    )
    .unwrap();
    assert!(p.insert_symbol_revision(Arc::new(bad)).is_err());
    assert_eq!(p, before);
    let pin1 = body().pins().next().unwrap().clone();
    assert!(
        SymbolRevision::new(
            pin(),
            "".into(),
            body().strokes().to_vec(),
            vec![pin1.clone()]
        )
        .is_err()
    );
    assert!(
        SymbolRevision::new(
            pin(),
            "Bad".into(),
            vec![vec![DrawingPoint::default()]],
            vec![pin1.clone()]
        )
        .is_err()
    );
    assert!(
        SymbolRevision::new(
            pin(),
            "Bad".into(),
            body().strokes().to_vec(),
            vec![pin1.clone(), pin1]
        )
        .is_err()
    );
}

#[test]
fn shared_layout_moves_symbols_and_standalone_anchors_in_one_pass_and_restores_exactly() {
    let mut p = wired().project().clone();
    let route = p.remove_drawing_route(RouteId::new(1).unwrap()).unwrap();
    let representation = p
        .remove_symbol_representation(SymbolRepresentationId::new(2).unwrap())
        .unwrap();
    let anchor = TerminalAnchor {
        label_offset: Default::default(),
        id: AnchorId::new(21).unwrap(),
        view: representation.view,
        terminal: TerminalId::new(21).unwrap(),
        position: DrawingPoint {
            x: 75_000,
            y: 5_000,
        },
    };
    p.insert_terminal_anchor(anchor).unwrap();
    p.insert_drawing_route(route.clone()).unwrap();
    let before = p.clone();
    let mut session = Session::new(p);
    let selection = [
        ObjectRef::Symbol(SymbolRepresentationId::new(1).unwrap()),
        ObjectRef::Anchor(AnchorId::new(11).unwrap()),
        ObjectRef::Anchor(AnchorId::new(12).unwrap()),
        ObjectRef::Anchor(AnchorId::new(21).unwrap()),
    ];
    let delta = DrawingPoint {
        x: 10_000,
        y: 7_000,
    };
    let preview = preview_layout(&session, selection, LayoutOperation::Translate(delta)).unwrap();
    assert_eq!(preview.affected_routes().len(), 1);
    assert_eq!(preview.changes().len(), 2); // symbol-owned pins are deduplicated
    session.apply_layout_preview(preview).unwrap();
    assert_eq!(
        session.project().drawing().route(route.id).unwrap().points,
        route
            .points
            .iter()
            .map(|p| p.translated(delta).unwrap())
            .collect::<Vec<_>>()
    );
    let after = session.project().clone();
    session.undo(session.revision()).unwrap();
    assert_eq!(session.project(), &before);
    session.redo(session.revision()).unwrap();
    assert_eq!(session.project(), &after);
    assert!(
        layout_plan(
            session.project(),
            [ObjectRef::Anchor(AnchorId::new(11).unwrap())],
            LayoutOperation::Translate(delta)
        )
        .is_err()
    );
    assert!(
        layout_plan(
            session.project(),
            [selection[0]],
            LayoutOperation::Transform(DrawingTransform::Rotate {
                pivot: DrawingPoint::default(),
                turn: QuarterTurn::Positive90
            })
        )
        .is_err()
    );
}

#[test]
fn placement_preflight_rejects_a_body_other_than_the_captured_representation_revision() {
    let project = project();
    let before = project.clone();
    let mut value = representation(1, 1, DrawingPoint::default());
    value.symbol.revision = SymbolRevisionId::new(99).unwrap();
    assert!(matches!(
        plan_symbol_placement(&project, body(), Some(device(1)), value),
        Err(ModelError::Symbol(SymbolError::InvalidMapping(_)))
    ));
    assert_eq!(project, before);
}
