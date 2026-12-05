//! Stable artwork identities, shared group layout, upright text and checked atomic failures.
use ecad_app::*;
use ecad_domain::*;
use std::collections::BTreeMap;
fn aid(n: u128) -> SymbolArtworkId {
    SymbolArtworkId::new(n).unwrap()
}
fn pid(n: u128) -> SymbolPinId {
    SymbolPinId::new(n).unwrap()
}
fn point(x: i64, y: i64) -> DrawingPoint {
    DrawingPoint { x, y }
}
fn body() -> SymbolRevision {
    SymbolRevision::from_artwork(
        SymbolRef {
            definition: SymbolDefinitionId::new(1).unwrap(),
            revision: SymbolRevisionId::new(1).unwrap(),
        },
        "Rich".into(),
        vec![
            SymbolArtwork {
                corner_radii: [0; 4],
                line_pattern: None,
                id: aid(100),
                shape: SymbolArtworkShape::Path(vec![point(0, 0), point(10000, 0)]),
            },
            SymbolArtwork {
                corner_radii: [0; 4],
                line_pattern: None,
                id: aid(10),
                shape: SymbolArtworkShape::Text(SymbolText {
                    anchor: point(5000, 5000),
                    content: "A\n{literal}".into(),
                    font: "serif".into(),
                    height: 2500,
                    colour: [1, 2, 3],
                    format: TextFormat {
                        bold: Some(false),
                        italic: Some(true),
                        horizontal: Some(TextHorizontal::Center),
                        vertical: Some(TextVertical::Middle),
                    },
                }),
            },
            SymbolArtwork {
                corner_radii: [0; 4],
                line_pattern: None,
                id: aid(200),
                shape: SymbolArtworkShape::Ellipse {
                    a: point(0, 10000),
                    b: point(10000, 15000),
                },
            },
        ],
        vec![
            SymbolPin {
                id: pid(1),
                label: "1".into(),
                position: point(-5000, 0),
            },
            SymbolPin {
                id: pid(2),
                label: "2".into(),
                position: point(20000, 0),
            },
        ],
        BTreeMap::from([(
            pid(1),
            SymbolPinPresentation {
                facing: PinFacing::Right,
                lead_length: 2000,
                ..Default::default()
            },
        )]),
    )
    .unwrap()
}
#[test]
fn mixed_groups_deduplicate_move_rotate_and_restore_exact_shapes_text_and_leads() {
    let before = body();
    let mut d = SymbolDraft::new(before.clone());
    let targets = vec![
        SymbolElement::Pin(pid(1)),
        SymbolElement::Artwork(aid(10)),
        SymbolElement::Pin(pid(1)),
        SymbolElement::Artwork(aid(200)),
    ];
    d.execute(SymbolDraftCommand::Move(targets.clone(), point(1000, 2000)))
        .unwrap();
    assert_eq!(d.body().pin(pid(1)).unwrap().position, point(-4000, 2000));
    let moved = d.body().clone();
    d.execute(SymbolDraftCommand::Layout(
        targets,
        LayoutOperation::Transform(DrawingTransform::Rotate {
            pivot: point(0, 0),
            turn: QuarterTurn::Positive90,
        }),
    ))
    .unwrap();
    assert_eq!(d.body().pin(pid(1)).unwrap().position, point(-2000, -4000));
    assert_eq!(d.body().pin_presentation(pid(1)).facing, PinFacing::Down);
    let SymbolArtworkShape::Text(text) = &d.body().artwork_item(aid(10)).unwrap().shape else {
        panic!("text")
    };
    assert_eq!(text.anchor, point(-7000, 6000));
    assert_eq!(text.content, "A\n{literal}");
    assert_eq!(
        text.format,
        before
            .artwork()
            .iter()
            .find_map(|a| match &a.shape {
                SymbolArtworkShape::Text(t) => Some(t.format),
                _ => None,
            })
            .unwrap()
    );
    d.undo().unwrap();
    assert_eq!(d.body(), &moved);
    d.undo().unwrap();
    assert_eq!(d.body(), before.content());
    assert!(!d.is_dirty());
    d.redo().unwrap();
    assert_eq!(d.body(), &moved);
}
#[test]
fn duplicates_keep_paint_order_fresh_ids_and_atomic_overflow_does_not_consume_redo() {
    let before = body();
    let mut d = SymbolDraft::new(before.clone());
    d.execute(SymbolDraftCommand::Duplicate(
        vec![
            SymbolDuplicate::Artwork {
                source: aid(10),
                copy: aid(400),
            },
            SymbolDuplicate::Artwork {
                source: aid(100),
                copy: aid(300),
            },
            SymbolDuplicate::Pin {
                source: pid(1),
                copy: pid(3),
                label: "3".into(),
            },
        ],
        point(1000, 1000),
    ))
    .unwrap();
    assert_eq!(
        d.body().artwork().iter().map(|a| a.id).collect::<Vec<_>>(),
        vec![aid(100), aid(10), aid(200), aid(300), aid(400)]
    );
    assert_eq!(d.body().pin(pid(3)).unwrap().position, point(-4000, 1000));
    assert_eq!(
        d.body().pin_presentation(pid(3)),
        before.pin_presentation(pid(1))
    );
    d.undo().unwrap();
    let revision = d.revision();
    assert!(
        d.execute(SymbolDraftCommand::Move(
            vec![SymbolElement::Pin(pid(2)), SymbolElement::Artwork(aid(100))],
            point(i64::MAX, 1)
        ))
        .is_err()
    );
    assert_eq!(d.body(), before.content());
    assert_eq!(d.revision(), revision);
    assert!(d.can_redo());
    d.execute(SymbolDraftCommand::Delete(
        before
            .artwork()
            .iter()
            .map(|a| SymbolElement::Artwork(a.id))
            .collect(),
    ))
    .unwrap();
    assert!(d.body().artwork().is_empty());
    assert!(!d.can_publish());
    d.undo().unwrap();
    assert_eq!(d.body(), before.content());
}
#[test]
fn removing_earlier_artwork_never_retargets_an_id_and_publication_retains_all_attributes() {
    let mut d = SymbolDraft::new(body());
    d.execute(SymbolDraftCommand::RemoveArtwork(aid(100)))
        .unwrap();
    assert_eq!(d.body().artwork()[0].id, aid(10));
    let mut text = d.body().artwork_item(aid(10)).unwrap().clone();
    let SymbolArtworkShape::Text(t) = &mut text.shape else {
        panic!()
    };
    t.content = "Changed".into();
    d.execute(SymbolDraftCommand::Artwork(text)).unwrap();
    assert_eq!(d.body().artwork()[1].id, aid(200));
    let published = d
        .publication(SymbolRef {
            definition: SymbolDefinitionId::new(1).unwrap(),
            revision: SymbolRevisionId::new(2).unwrap(),
        })
        .unwrap();
    assert_eq!(published.artwork(), d.body().artwork());
    assert_eq!(published.presentation(), d.body().presentation());
}

#[test]
fn connector_marker_and_identifier_offset_preserve_pins_and_exact_history_with_checked_transforms()
{
    let original = body();
    let mut draft = SymbolDraft::new(original.clone());
    let presentation = SymbolPinPresentation {
        marker: PinMarker::Triangle,
        label_offset: point(3000, -2000),
        ..original.pin_presentation(pid(1))
    };
    draft
        .execute(SymbolDraftCommand::PinPresentation(pid(1), presentation))
        .unwrap();
    assert_eq!(draft.body().pin(pid(1)), original.pin(pid(1)));
    assert_eq!(draft.body().pin_presentation(pid(1)), presentation);
    let before = draft.body().clone();
    draft
        .execute(SymbolDraftCommand::Layout(
            vec![SymbolElement::Pin(pid(1))],
            LayoutOperation::Transform(DrawingTransform::Rotate {
                pivot: point(1000, 2000),
                turn: QuarterTurn::Positive90,
            }),
        ))
        .unwrap();
    let rotated = draft.body().pin_presentation(pid(1));
    assert_eq!(rotated.marker, PinMarker::Triangle);
    assert_eq!(rotated.facing, PinFacing::Down);
    assert_eq!(rotated.label_offset, point(2000, 3000));
    draft.undo().unwrap();
    assert_eq!(draft.body(), &before);
    draft.undo().unwrap();
    assert_eq!(draft.body(), original.content());
    draft.redo().unwrap();
    assert_eq!(draft.body(), &before);
    let revision = draft.revision();
    assert!(
        draft
            .execute(SymbolDraftCommand::PinPresentation(
                pid(1),
                SymbolPinPresentation {
                    label_offset: point(i64::MIN, 0),
                    ..presentation
                }
            ))
            .is_err()
    );
    assert_eq!(draft.revision(), revision);
    assert_eq!(draft.body(), &before);
    assert!(PinMarker::parse("unknown").is_err());
}

#[test]
fn symbol_line_pattern_survives_geometry_history_and_definition_copy() {
    let mut d = SymbolDraft::new(body());
    let before = d.body().clone();
    let mut a = before.artwork()[0].clone();
    a.line_pattern = Some(LinePattern::DashDot);
    d.execute(SymbolDraftCommand::Artwork(a)).unwrap();
    let styled = d.body().clone();
    d.undo().unwrap();
    assert_eq!(d.body(), &before);
    d.redo().unwrap();
    assert_eq!(d.body(), &styled);
    d.execute(SymbolDraftCommand::Move(
        vec![SymbolElement::Artwork(aid(100))],
        point(1000, 2000),
    ))
    .unwrap();
    assert_eq!(
        d.body().artwork()[0].line_pattern,
        Some(LinePattern::DashDot)
    );
    d.undo().unwrap();
    assert_eq!(d.body(), &styled);
    let copied = copy_symbol(
        d.body(),
        SymbolRef {
            definition: SymbolDefinitionId::new(2).unwrap(),
            revision: SymbolRevisionId::new(2).unwrap(),
        },
        "Copy".into(),
        d.body()
            .pins()
            .enumerate()
            .map(|(i, p)| (p.id, pid(i as u128 + 10)))
            .collect(),
        d.body()
            .artwork()
            .iter()
            .enumerate()
            .map(|(i, a)| (a.id, aid(i as u128 + 1000)))
            .collect(),
    )
    .unwrap();
    assert_eq!(copied.artwork()[0].line_pattern, Some(LinePattern::DashDot));
}
