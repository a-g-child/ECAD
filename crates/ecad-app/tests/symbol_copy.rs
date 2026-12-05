//! Definition copies preserve all shape/pin intent under complete new identities.
use ecad_app::*;
use ecad_domain::*;
use std::collections::BTreeMap;
fn reference(n: u128) -> SymbolRef {
    SymbolRef {
        definition: SymbolDefinitionId::new(n).unwrap(),
        revision: SymbolRevisionId::new(n).unwrap(),
    }
}
#[test]
fn copies_require_fresh_complete_maps_and_keep_source_shape_order_and_presentation() {
    let source = SymbolRevision::generic_two_pin(
        reference(1),
        [SymbolPinId::new(1).unwrap(), SymbolPinId::new(2).unwrap()],
    )
    .unwrap();
    let mut draft = SymbolDraft::new(source.clone());
    draft
        .execute(SymbolDraftCommand::PinPresentation(
            SymbolPinId::new(1).unwrap(),
            SymbolPinPresentation {
                facing: PinFacing::Up,
                lead_length: 2000,
                ..Default::default()
            },
        ))
        .unwrap();
    draft
        .execute(SymbolDraftCommand::InsertArtwork(SymbolArtwork {
            corner_radii: [0; 4],
            line_pattern: None,
            id: SymbolArtworkId::new(50).unwrap(),
            shape: SymbolArtworkShape::Ellipse {
                a: DrawingPoint::default(),
                b: DrawingPoint { x: 5000, y: 3000 },
            },
        }))
        .unwrap();
    draft
        .execute(SymbolDraftCommand::InsertArtwork(SymbolArtwork {
            corner_radii: [0; 4],
            line_pattern: None,
            id: SymbolArtworkId::new(60).unwrap(),
            shape: SymbolArtworkShape::Text(SymbolText {
                anchor: DrawingPoint { x: 1000, y: 2000 },
                content: "Signal {literal}\n第二行".into(),
                font: "serif".into(),
                height: 2500,
                colour: [10, 20, 30],
                format: TextFormat {
                    bold: Some(false),
                    italic: Some(true),
                    horizontal: Some(TextHorizontal::Center),
                    vertical: Some(TextVertical::Middle),
                },
            }),
        }))
        .unwrap();
    let pins = draft
        .body()
        .pins()
        .enumerate()
        .map(|(i, p)| (p.id, SymbolPinId::new(i as u128 + 101).unwrap()))
        .collect::<BTreeMap<_, _>>();
    let art = draft
        .body()
        .artwork()
        .iter()
        .enumerate()
        .map(|(i, a)| (a.id, SymbolArtworkId::new(i as u128 + 101).unwrap()))
        .collect::<BTreeMap<_, _>>();
    let before = draft.body().clone();
    let copy = copy_symbol(
        &before,
        reference(2),
        "Independent copy".into(),
        pins.clone(),
        art.clone(),
    )
    .unwrap();
    assert_eq!(
        copy.artwork().iter().map(|a| &a.shape).collect::<Vec<_>>(),
        before
            .artwork()
            .iter()
            .map(|a| &a.shape)
            .collect::<Vec<_>>()
    );
    assert_eq!(
        copy.pin_presentation(pins[&SymbolPinId::new(1).unwrap()]),
        before.pin_presentation(SymbolPinId::new(1).unwrap())
    );
    assert_eq!(draft.body(), &before);
    for case in 0..5 {
        let mut p = pins.clone();
        let mut a = art.clone();
        let r = if case == 0 {
            reference(1)
        } else {
            reference(2)
        };
        match case {
            1 => {
                p.remove(&SymbolPinId::new(1).unwrap());
            }
            2 => {
                a.insert(
                    SymbolArtworkId::new(1).unwrap(),
                    SymbolArtworkId::new(1).unwrap(),
                );
            }
            3 => {
                p.insert(SymbolPinId::new(1).unwrap(), SymbolPinId::new(102).unwrap());
            }
            _ => {}
        }
        assert!(
            copy_symbol(
                &before,
                r,
                if case == 4 { " ".into() } else { "copy".into() },
                p,
                a
            )
            .is_err()
        );
    }
}
