//! Cable geometry shares wire edits, while layout history and storage keep exact independent paths.
use super::*;
pub(super) fn document() -> (tempfile::TempDir, Document<JsonFile>) {
    let dir = tempfile::tempdir().unwrap();
    let mut d = Document::new(fixture(), JsonFile::new(dir.path().join("paths.json")));
    create(&mut d, true);
    (dir, d)
}
pub(super) fn bend(d: &mut Document<JsonFile>) {
    preview_cable_path_edit(
        d.session(),
        view(1),
        cable(),
        RouteEdit::MoveSegment {
            index: 0,
            coordinate_um: 20000,
        },
    )
    .unwrap()
    .commit(d)
    .unwrap();
}
fn points(p: &Project) -> Vec<DrawingPoint> {
    p.symbol_cable_points(p.symbol_cable_link(view(1), cable()).unwrap())
        .unwrap()
}
#[test]
fn cable_span_edit_roundtrips_without_changing_wiring_and_has_exact_undo() {
    let (_dir, mut d) = document();
    let before = d.session().project().clone();
    bend(&mut d);
    let after = d.session().project().clone();
    assert_eq!(
        points(&after),
        [(50000, 0), (50000, 20000), (100000, 20000), (100000, 0)]
            .map(|(x, y)| DrawingPoint { x, y })
    );
    assert_eq!(
        after.devices().collect::<Vec<_>>(),
        before.devices().collect::<Vec<_>>()
    );
    assert_eq!(
        after.cables().collect::<Vec<_>>(),
        before.cables().collect::<Vec<_>>()
    );
    assert_eq!(
        after.conductors().collect::<Vec<_>>(),
        before.conductors().collect::<Vec<_>>()
    );
    let text = encode_project(&after).unwrap();
    let base: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(base["schema_version"], 38);
    assert_eq!(decode_project(&text).unwrap(), after);
    for value in [
        serde_json::Value::Null,
        serde_json::json!([]),
        serde_json::json!([[0, 0]]),
        serde_json::json!([[50000, 0], [100000, 20000]]),
    ] {
        let mut invalid = base.clone();
        invalid["symbol_cables"][0]["points_um"] = value;
        assert!(decode_project(&invalid.to_string()).is_err());
    }
    let mut old = base;
    old["schema_version"] = 37.into();
    assert!(decode_project(&old.to_string()).is_err());
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &before);
    d.redo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &after);
}
#[test]
fn cable_bends_and_collapse_keep_endpoints_fixed_and_reject_stale_or_endpoint_edits() {
    let (_dir, mut d) = document();
    bend(&mut d);
    let original = d.session().project().clone();
    assert!(
        preview_cable_path_edit(
            d.session(),
            view(1),
            cable(),
            RouteEdit::MoveVertex {
                index: 0,
                position: DrawingPoint { x: 0, y: 0 }
            }
        )
        .is_err()
    );
    assert_eq!(d.session().project(), &original);
    let pending = preview_cable_path_edit(
        d.session(),
        view(1),
        cable(),
        RouteEdit::MoveWaypoint {
            index: 1,
            position: DrawingPoint { x: 70000, y: 40000 },
        },
    )
    .unwrap();
    assert_eq!(d.session().project(), &original);
    pending.commit(&mut d).unwrap();
    let path = points(d.session().project());
    assert_eq!(path[0], points(&original)[0]);
    assert_eq!(path.last(), points(&original).last());
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &original);
    let stale = preview_cable_path_edit(
        d.session(),
        view(1),
        cable(),
        RouteEdit::MoveSegment {
            index: 1,
            coordinate_um: 30000,
        },
    )
    .unwrap();
    preview_cable_path_edit(
        d.session(),
        view(1),
        cable(),
        RouteEdit::RemoveSegment { index: 1 },
    )
    .unwrap()
    .commit(&mut d)
    .unwrap();
    assert!(stale.commit(&mut d).is_err());
    assert_eq!(
        points(d.session().project()),
        [(50000, 0), (100000, 0)].map(|(x, y)| DrawingPoint { x, y })
    );
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &original);
}
#[test]
fn connector_movement_group_translation_and_reflection_restore_every_cable_vertex_exactly() {
    let (_dir, mut d) = document();
    bend(&mut d);
    let original = d.session().project().clone();
    for selection in [[sid(1)].as_slice(), [sid(1), sid(2)].as_slice()] {
        let origins = selection
            .iter()
            .map(|id| {
                let old = original.symbol_representation(*id).unwrap().origin;
                (
                    *id,
                    DrawingPoint {
                        x: old.x + 10000,
                        y: old.y + 5000,
                    },
                )
            })
            .collect();
        d.execute(d.session().revision(), SymbolCommand::Move(origins).into())
            .unwrap();
        let p = d.session().project();
        assert_eq!(
            points(p)[0],
            p.symbol_representation(sid(1)).unwrap().origin
        );
        assert_eq!(
            *points(p).last().unwrap(),
            p.symbol_representation(sid(2)).unwrap().origin
        );
        if selection.len() == 2 {
            assert_eq!(
                points(p),
                points(&original)
                    .into_iter()
                    .map(|p| DrawingPoint {
                        x: p.x + 10000,
                        y: p.y + 5000
                    })
                    .collect::<Vec<_>>()
            );
        }
        d.undo(d.session().revision()).unwrap();
        assert_eq!(d.session().project(), &original);
    }
    let preview = preview_layout(
        d.session(),
        [ObjectRef::Symbol(sid(1)), ObjectRef::Symbol(sid(2))],
        LayoutOperation::Transform(DrawingTransform::Mirror {
            pivot: DrawingPoint::default(),
            axis: MirrorAxis::Vertical,
        }),
    )
    .unwrap();
    assert!(
        preview
            .objects()
            .iter()
            .any(|p| matches!(p, PreviewObject::Cable { .. }))
    );
    d.apply_layout_preview(preview).unwrap();
    assert_eq!(
        points(d.session().project()),
        points(&original)
            .into_iter()
            .map(|p| DrawingPoint { x: -p.x, y: p.y })
            .collect::<Vec<_>>()
    );
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &original);
}
#[test]
fn cable_path_overflow_rejects_domain_movement_before_any_symbol_or_route_changes() {
    let (_dir, d) = document();
    let mut p = d.session().project().clone();
    let mut link = p.symbol_cable_link(view(1), cable()).unwrap().clone();
    link.points = [
        (50000, 0),
        (i64::MAX - 1, 0),
        (i64::MAX - 1, 20000),
        (100000, 20000),
        (100000, 0),
    ]
    .map(|(x, y)| DrawingPoint { x, y })
    .into();
    p.set_symbol_cable_link(view(1), cable(), Some(link))
        .unwrap();
    let before = p.clone();
    let origins = [sid(1), sid(2)]
        .map(|id| {
            let old = p.symbol_representation(id).unwrap().origin;
            (
                id,
                DrawingPoint {
                    x: old.x + 10,
                    y: old.y,
                },
            )
        })
        .into();
    assert!(p.move_symbol_representations(origins).is_err());
    assert_eq!(p, before);
}
#[test]
fn a_reversed_drawn_cable_on_another_sheet_preserves_physical_a_b_and_other_view_geometry() {
    let (_dir, mut d) = document();
    bend(&mut d);
    let first = points(d.session().project());
    for n in [1, 2] {
        let mut s = d
            .session()
            .project()
            .symbol_representation(sid(n))
            .unwrap()
            .clone();
        s.id = sid(n + 20);
        s.view = view(2);
        d.execute(
            d.session().revision(),
            SymbolCommand::InsertRepresentation(Box::new(s)).into(),
        )
        .unwrap();
    }
    let input = [(100000, 0), (100000, 40000), (50000, 40000), (50000, 0)]
        .map(|(x, y)| DrawingPoint { x, y })
        .to_vec();
    preview_connector_cable(
        d.session(),
        view(2),
        [sid(22), sid(21)],
        CableId::new(999).unwrap(),
        "ignored".into(),
        vec![],
        true,
    )
    .unwrap()
    .with_cable_path(d.session(), sid(22), input.clone())
    .unwrap()
    .commit(&mut d)
    .unwrap();
    let p = d.session().project();
    assert_eq!(points(p), first);
    let second = p.symbol_cable_link(view(2), cable()).unwrap();
    assert_eq!(second.a, sid(21));
    assert_eq!(second.points, input.into_iter().rev().collect::<Vec<_>>());
    assert_eq!(p.cables().len(), 1);
    assert_eq!(decode_project(&encode_project(p).unwrap()).unwrap(), *p);
}
