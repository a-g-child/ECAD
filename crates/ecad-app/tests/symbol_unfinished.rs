//! Editable content permits unfinished labels while strict revisions retain publication invariants.
use ecad_app::*;
use ecad_domain::*;
fn reference() -> SymbolRef {
    SymbolRef {
        definition: SymbolDefinitionId::new(1).unwrap(),
        revision: SymbolRevisionId::new(1).unwrap(),
    }
}
#[test]
fn blank_drafts_collect_every_issue_and_undo_exactly_across_completion() {
    let mut d = SymbolDraft::blank(reference());
    let blank = d.body().clone();
    assert!(!d.can_publish());
    assert!(!d.can_undo());
    assert!(d.publication(reference()).is_err());
    d.execute(SymbolDraftCommand::Batch(vec![
        SymbolDraftCommand::Name(" ".into()),
        SymbolDraftCommand::AddPin(SymbolPin {
            id: SymbolPinId::new(1).unwrap(),
            label: "1".into(),
            position: DrawingPoint::default(),
        }),
        SymbolDraftCommand::AddPin(SymbolPin {
            id: SymbolPinId::new(2).unwrap(),
            label: "1".into(),
            position: DrawingPoint { x: 1000, y: 0 },
        }),
    ]))
    .unwrap();
    let issues = d.body().issues();
    assert_eq!(issues.len(), 4);
    assert_eq!(issues[0].kind, SymbolIssueKind::BlankName);
    assert_eq!(
        issues[2].target,
        Some(SymbolElement::Pin(SymbolPinId::new(1).unwrap()))
    );
    assert_eq!(
        issues[3].target,
        Some(SymbolElement::Pin(SymbolPinId::new(2).unwrap()))
    );
    assert!(SymbolRevision::from_content(d.body().clone()).is_err());
    d.undo().unwrap();
    assert_eq!(d.body(), &blank);
    d.redo().unwrap();
    let before = d.body().clone();
    let revision = d.revision();
    assert!(
        d.execute(SymbolDraftCommand::Batch(vec![
            SymbolDraftCommand::Name("Must roll back".into()),
            SymbolDraftCommand::AddPin(SymbolPin {
                id: SymbolPinId::new(1).unwrap(),
                label: "collision".into(),
                position: DrawingPoint::default()
            })
        ]))
        .is_err()
    );
    assert_eq!(d.body(), &before);
    assert_eq!(d.revision(), revision);
}
