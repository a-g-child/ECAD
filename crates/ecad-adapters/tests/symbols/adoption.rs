//! Exact project revision adoption, electrical identity preservation and offline/undo contracts.
use super::*;
use std::collections::{BTreeMap, BTreeSet};
fn ids() -> BTreeSet<ObjectRef> {
    [1, 2]
        .into_iter()
        .map(|n| ObjectRef::Symbol(SymbolRepresentationId::new(n).unwrap()))
        .collect()
}
fn target(replace: bool) -> Arc<SymbolRevision> {
    let source = body();
    Arc::new(
        SymbolRevision::from_artwork(
            SymbolRef {
                revision: SymbolRevisionId::new(2).unwrap(),
                ..pin()
            },
            "Updated body".into(),
            source.artwork().to_vec(),
            source
                .pins()
                .map(|p| SymbolPin {
                    id: if replace && p.id == SymbolPinId::new(1).unwrap() {
                        SymbolPinId::new(3).unwrap()
                    } else {
                        p.id
                    },
                    label: format!("New {}", p.label),
                    position: p
                        .position
                        .translated(DrawingPoint { x: 2000, y: 3000 })
                        .unwrap(),
                })
                .collect(),
            BTreeMap::new(),
        )
        .unwrap(),
    )
}
fn maps(replace: bool) -> SymbolAdoptionMappings {
    [1, 2]
        .into_iter()
        .map(|id| {
            (
                SymbolRepresentationId::new(id).unwrap(),
                [1, 2]
                    .into_iter()
                    .map(|p| {
                        (
                            SymbolPinId::new(if replace && p == 1 { 3 } else { p }).unwrap(),
                            TerminalId::new(id * 10 + p).unwrap(),
                        )
                    })
                    .collect(),
            )
        })
        .collect()
}
fn commands(body: Arc<SymbolRevision>, mappings: SymbolAdoptionMappings) -> Vec<Command> {
    vec![
        SymbolCommand::InsertRevision(body.clone()).into(),
        SymbolCommand::Adopt {
            target: body.reference(),
            mappings,
        }
        .into(),
    ]
}
#[test]
fn adoption_moves_shared_route_once_and_roundtrips_exact_body_and_history_without_rewiring() {
    let mut s = wired();
    let directory = tempfile::tempdir().unwrap();
    s.save(&JsonFile::new(directory.path().join("checkpoint.json")))
        .unwrap();
    let before = s.project().clone();
    let target = target(false);
    let preview = preview_symbol_adoption(&s, ids(), target.clone(), maps(false)).unwrap();
    assert_eq!(s.project(), &before);
    assert_eq!(preview.routes().len(), 1);
    s.execute_batch(s.revision(), commands(target.clone(), maps(false)))
        .unwrap();
    assert_eq!(s.project(), preview.candidate());
    let after = s.project().clone();
    after.validate().unwrap();
    let old = before.drawing().route(RouteId::new(1).unwrap()).unwrap();
    let route = after.drawing().route(old.id).unwrap();
    assert_eq!(route.anchors, old.anchors);
    assert_eq!(route.conductor, old.conductor);
    assert_eq!(
        route.points,
        old.points
            .iter()
            .map(|p| p.translated(DrawingPoint { x: 2000, y: 3000 }).unwrap())
            .collect::<Vec<_>>()
    );
    for d in before.devices() {
        assert_eq!(after.device(d.id()), Some(d));
    }
    assert_eq!(
        after.conductor(ConductorId::new(1).unwrap()),
        before.conductor(ConductorId::new(1).unwrap())
    );
    assert_eq!(
        decode_project(&encode_project(&after).unwrap()).unwrap(),
        after
    );
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
    assert!(!s.is_dirty());
    s.redo(s.revision()).unwrap();
    assert_eq!(s.project(), &after);
    let revision = s.revision();
    let history = s.undo_len();
    assert!(
        !s.execute_batch(revision, commands(target, maps(false)))
            .unwrap()
    );
    assert_eq!(s.revision(), revision);
    assert_eq!(s.undo_len(), history);
}
#[test]
fn removed_pin_identity_requires_explicit_mapping_and_keeps_terminal_owned_anchor_and_exact_undo() {
    let mut s = wired();
    let before = s.project().clone();
    let body = target(true);
    let mut wrong = maps(true);
    wrong
        .get_mut(&SymbolRepresentationId::new(2).unwrap())
        .unwrap()
        .remove(&SymbolPinId::new(3).unwrap());
    assert!(
        s.execute_batch(s.revision(), commands(body.clone(), wrong))
            .is_err()
    );
    assert_eq!(s.project(), &before);
    s.execute_batch(s.revision(), commands(body, maps(true)))
        .unwrap();
    let r = s
        .project()
        .symbol_representation(SymbolRepresentationId::new(2).unwrap())
        .unwrap();
    assert_eq!(
        r.pins[&SymbolPinId::new(3).unwrap()].anchor,
        AnchorId::new(21).unwrap()
    );
    assert_eq!(
        s.project()
            .drawing()
            .terminal_anchor(AnchorId::new(21).unwrap())
            .unwrap()
            .terminal,
        TerminalId::new(21).unwrap()
    );
    assert_eq!(
        s.project()
            .drawing()
            .route(RouteId::new(1).unwrap())
            .unwrap()
            .anchors,
        before
            .drawing()
            .route(RouteId::new(1).unwrap())
            .unwrap()
            .anchors
    );
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
    assert!(s.redo_len() > 0);
    let revision = s.revision();
    let mut duplicate = maps(true);
    duplicate
        .get_mut(&SymbolRepresentationId::new(1).unwrap())
        .unwrap()
        .insert(SymbolPinId::new(3).unwrap(), TerminalId::new(12).unwrap());
    assert!(
        s.execute_batch(revision, commands(target(true), duplicate))
            .is_err()
    );
    assert_eq!(s.project(), &before);
    assert_eq!(s.revision(), revision);
    assert!(s.redo_len() > 0);
}
#[test]
fn incompatible_count_lineage_and_overflow_roll_back_the_import_without_any_partial_layout() {
    let mut s = wired();
    let before = s.project().clone();
    let revision = s.revision();
    for case in 0..3 {
        let original = body();
        let mut pins = original.pins().cloned().collect::<Vec<_>>();
        let mut reference = SymbolRef {
            revision: SymbolRevisionId::new(2).unwrap(),
            ..pin()
        };
        match case {
            0 => reference.definition = SymbolDefinitionId::new(2).unwrap(),
            1 => pins.push(SymbolPin {
                id: SymbolPinId::new(3).unwrap(),
                label: "3".into(),
                position: DrawingPoint::default(),
            }),
            _ => pins[0].position.x = i64::MAX,
        }
        let target = Arc::new(
            SymbolRevision::from_artwork(
                reference,
                "Invalid adoption candidate".into(),
                original.artwork().to_vec(),
                pins,
                BTreeMap::new(),
            )
            .unwrap(),
        );
        assert!(
            s.execute_batch(revision, commands(target, maps(false)))
                .is_err()
        );
        assert_eq!(s.project(), &before);
        assert_eq!(s.revision(), revision);
        s.project().validate().unwrap();
    }
}
