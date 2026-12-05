//! Marquee-selected complete assemblies move from a symbol, owned pin or internal wire.
use super::support::*;
use ecad_app::*;
use ecad_domain::*;
use std::collections::BTreeSet;

fn selection() -> BTreeSet<ObjectRef> {
    [
        ObjectRef::Symbol(SymbolRepresentationId::new(1).unwrap()),
        ObjectRef::Symbol(SymbolRepresentationId::new(2).unwrap()),
        ObjectRef::Anchor(AnchorId::new(11).unwrap()),
        ObjectRef::Anchor(AnchorId::new(12).unwrap()),
        ObjectRef::Anchor(AnchorId::new(21).unwrap()),
        ObjectRef::Anchor(AnchorId::new(22).unwrap()),
        ObjectRef::Route(RouteId::new(1).unwrap()),
    ]
    .into()
}

#[test]
fn complete_selected_wired_assembly_moves_from_each_grab_target_with_exact_history() {
    for reference in [
        ObjectRef::Symbol(SymbolRepresentationId::new(1).unwrap()),
        ObjectRef::Anchor(AnchorId::new(12).unwrap()),
        ObjectRef::Route(RouteId::new(1).unwrap()),
    ] {
        let mut session = wired();
        let mirror = preview_layout(
            &session,
            [ObjectRef::Symbol(SymbolRepresentationId::new(1).unwrap())],
            LayoutOperation::Transform(DrawingTransform::Mirror {
                pivot: DrawingPoint::default(),
                axis: MirrorAxis::Vertical,
            }),
        )
        .unwrap();
        session.apply_layout_preview(mirror).unwrap();
        let before = session.project().clone();
        let route = before.drawing().route(RouteId::new(1).unwrap()).unwrap();
        let origin = match reference {
            ObjectRef::Symbol(id) => before.symbol_representation(id).unwrap().origin,
            ObjectRef::Anchor(id) => before.drawing().terminal_anchor(id).unwrap().position,
            ObjectRef::Route(_) => route.points[0],
            _ => unreachable!(),
        };
        let delta = DrawingPoint {
            x: 13_000,
            y: -7_000,
        };
        let preview = preview_move(
            &session,
            selection(),
            reference,
            MovePlacement::Exact(origin.translated(delta).unwrap()),
        )
        .unwrap();
        assert_eq!(preview.layout().selection(), &selection());
        assert_eq!(preview.layout().affected_routes().len(), 1);
        assert_eq!(session.project(), &before);
        let undo = session.undo_len();
        session
            .apply_layout_preview(preview.layout().clone())
            .unwrap();
        assert_eq!(session.undo_len(), undo + 1);
        let after = session.project().clone();
        for value in before.symbol_representations() {
            let new = after.symbol_representation(value.id).unwrap();
            assert_eq!(new.origin, value.origin.translated(delta).unwrap());
            assert_eq!(new.mirrored, value.mirrored);
            assert_eq!(new.pins, value.pins);
        }
        for anchor in before.drawing().terminal_anchors() {
            assert_eq!(
                after.drawing().terminal_anchor(anchor.id).unwrap().position,
                anchor.position.translated(delta).unwrap()
            );
        }
        let new_route = after.drawing().route(route.id).unwrap();
        assert_eq!(
            new_route.points,
            route
                .points
                .iter()
                .map(|p| p.translated(delta).unwrap())
                .collect::<Vec<_>>()
        );
        assert_eq!(new_route.anchors, route.anchors);
        assert_eq!(
            after.conductor(route.conductor),
            before.conductor(route.conductor)
        );
        session.undo(session.revision()).unwrap();
        assert_eq!(session.project(), &before);
        session.redo(session.revision()).unwrap();
        assert_eq!(session.project(), &after);
    }
}

#[test]
fn selected_wires_require_their_attached_ends_and_references_must_be_selected() {
    let session = wired();
    let before = session.project().clone();
    let wire = ObjectRef::Route(RouteId::new(1).unwrap());
    let first = ObjectRef::Symbol(SymbolRepresentationId::new(1).unwrap());
    for selected in [
        vec![wire],
        vec![first, wire],
        vec![first, wire, ObjectRef::Anchor(AnchorId::new(21).unwrap())],
    ] {
        assert!(
            preview_move(
                &session,
                selected,
                first,
                MovePlacement::Exact(DrawingPoint::default())
            )
            .is_err()
        );
    }
    let bodies = [
        first,
        ObjectRef::Symbol(SymbolRepresentationId::new(2).unwrap()),
    ];
    for reference in [wire, ObjectRef::Anchor(AnchorId::new(12).unwrap())] {
        assert!(matches!(
            preview_move(
                &session,
                bodies,
                reference,
                MovePlacement::Exact(DrawingPoint::default())
            ),
            Err(MovePreviewError::ReferenceNotSelected(_))
        ));
    }
    assert_eq!(session.project(), &before);
}
