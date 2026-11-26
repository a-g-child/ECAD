//! Variable pin edits retain local identity, exact history and validated nonempty definitions.
use ecad_app::*;
use ecad_domain::*;
fn body() -> SymbolRevision {
    SymbolRevision::generic_two_pin(
        SymbolRef {
            definition: SymbolDefinitionId::new(1).unwrap(),
            revision: SymbolRevisionId::new(1).unwrap(),
        },
        [SymbolPinId::new(1).unwrap(), SymbolPinId::new(2).unwrap()],
    )
    .unwrap()
}
#[test]
fn last_pin_and_unfinished_labels_are_editable_but_structural_failures_preserve_redo() {
    let mut draft = SymbolDraft::new(body());
    let pin1 = SymbolPinId::new(1).unwrap();
    let pin2 = SymbolPinId::new(2).unwrap();
    draft.execute(SymbolDraftCommand::RemovePin(pin1)).unwrap();
    draft.execute(SymbolDraftCommand::RemovePin(pin2)).unwrap();
    assert!(!draft.can_publish());
    assert_eq!(draft.body().issues()[0].kind, SymbolIssueKind::MissingPins);
    draft.undo().unwrap();
    let before = draft.body().clone();
    let revision = draft.revision();
    assert!(draft.can_redo());
    assert!(
        draft
            .execute(SymbolDraftCommand::AddPin(SymbolPin {
                id: pin2,
                label: "copy".into(),
                position: DrawingPoint::default()
            }))
            .is_err()
    );
    assert!(
        draft
            .execute(SymbolDraftCommand::RemovePin(SymbolPinId::new(99).unwrap()))
            .is_err()
    );
    assert!(
        !draft
            .execute(SymbolDraftCommand::Name(before.name().into()))
            .unwrap()
    );
    assert_eq!(draft.body(), &before);
    assert_eq!(draft.revision(), revision);
    assert!(draft.can_redo());
    draft
        .execute(SymbolDraftCommand::PinLabel(pin2, " ".into()))
        .unwrap();
    assert!(!draft.can_publish());
    assert!(draft.publication(body().reference()).is_err());
    draft.undo().unwrap();
    assert!(draft.can_publish());
}
#[test]
fn pin_labels_positions_and_immutable_publications_are_independent_of_prior_revisions() {
    let source = body();
    let mut draft = SymbolDraft::new(source.clone());
    let pin1 = SymbolPinId::new(1).unwrap();
    let position = DrawingPoint { x: -9000, y: 17000 };
    draft
        .execute(SymbolDraftCommand::Batch(vec![
            SymbolDraftCommand::PinLabel(pin1, "SIGNAL".into()),
            SymbolDraftCommand::Pin(pin1, position),
            SymbolDraftCommand::AddPin(SymbolPin {
                id: SymbolPinId::new(3).unwrap(),
                label: "PE".into(),
                position: DrawingPoint { x: 10000, y: 20000 },
            }),
        ]))
        .unwrap();
    let changed = draft.body().clone();
    let published = draft
        .publication(SymbolRef {
            definition: source.reference().definition,
            revision: SymbolRevisionId::new(2).unwrap(),
        })
        .unwrap();
    assert_eq!(published.pins().len(), 3);
    assert_eq!(published.pin(pin1).unwrap().position, position);
    assert_eq!(source.pin(pin1).unwrap().label, "1");
    draft.undo().unwrap();
    assert_eq!(draft.body(), source.content());
    draft.redo().unwrap();
    assert_eq!(draft.body(), &changed);
    draft.mark_saved();
    assert!(!draft.is_dirty());
    draft.undo().unwrap();
    assert!(draft.is_dirty());
    draft.redo().unwrap();
    assert!(!draft.is_dirty());
}

#[test]
fn duplicated_pins_and_whole_paths_retain_sources_and_exact_history_and_reject_overflow() {
    let mut draft = SymbolDraft::new(body());
    let before = draft.body().clone();
    let delta = DrawingPoint { x: 1000, y: 1000 };
    draft
        .execute(SymbolDraftCommand::DuplicatePath(
            0,
            SymbolArtworkId::new(100).unwrap(),
            delta,
        ))
        .unwrap();
    assert_eq!(draft.body().strokes().len(), before.strokes().len() + 1);
    assert_eq!(
        &draft.body().strokes()[..before.strokes().len()],
        before.strokes()
    );
    let copied = draft.body().clone();
    draft.undo().unwrap();
    assert_eq!(draft.body(), &before);
    draft.redo().unwrap();
    assert_eq!(draft.body(), &copied);
    draft
        .execute(SymbolDraftCommand::DuplicatePin(
            SymbolPinId::new(1).unwrap(),
            SymbolPinId::new(3).unwrap(),
            "3".into(),
            delta,
        ))
        .unwrap();
    assert_eq!(draft.body().pins().len(), 3);
    assert_eq!(
        draft.body().pin(SymbolPinId::new(1).unwrap()),
        before.pin(SymbolPinId::new(1).unwrap())
    );
    draft.undo().unwrap();
    let revision = draft.revision();
    assert!(draft.can_redo());
    assert!(
        draft
            .execute(SymbolDraftCommand::DuplicatePath(
                0,
                SymbolArtworkId::new(101).unwrap(),
                DrawingPoint {
                    x: i64::MAX,
                    y: i64::MAX
                }
            ))
            .is_err()
    );
    assert_eq!(draft.body(), &copied);
    assert_eq!(draft.revision(), revision);
    assert!(draft.can_redo());
}
