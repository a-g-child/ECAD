//! Closed numbering maps: deterministic selection, final-map swaps and exact application history.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use std::{collections::BTreeMap, num::NonZeroU64};

fn id(n: u128) -> ConductorId {
    ConductorId::new(n).unwrap()
}
fn selection(ids: &[u128]) -> Vec<ObjectRef> {
    ids.iter().map(|n| ObjectRef::Conductor(id(*n))).collect()
}
fn fixture() -> Project {
    let mut p = decode_project(include_str!("fixtures/controller-conveyor-v6.json")).unwrap();
    for n in 800..=803 {
        p.insert_conductor(Conductor::new(id(n), None, None))
            .unwrap();
    }
    p
}
fn options(mode: WireNumberingMode) -> WireNumberingOptions {
    WireNumberingOptions {
        mode,
        prefix: "W".into(),
        suffix: "".into(),
        start: NonZeroU64::new(1).unwrap(),
        step: NonZeroU64::new(1).unwrap(),
        min_digits: 3,
    }
}
fn commit(
    doc: &mut Document<JsonFile>,
    preview: WireNumberingPreview,
    targets: &[u128],
) -> Result<ActionOutcome, ActionDispatchError<ProjectFileError>> {
    let mut context = ActionContext::for_session(doc.session());
    context.selection = selection(targets).into_iter().collect();
    ActionDispatcher::default().invoke(
        &ActionRegistry::builtins(),
        ActionInvocation {
            input_id: InputId::new(1).unwrap(),
            action: ActionId::new("project.wires.number").unwrap(),
            source: InvocationSource::Menu,
            repeat: false,
            context,
            parameters: ActionParameters::WireNumbering(Box::new(preview)),
        },
        Some(doc),
    )
}

#[test]
fn fill_is_sorted_deduplicated_skips_existing_without_consuming_values_and_commits_exactly_offline()
{
    let mut p = fixture();
    p.set_wire_number(id(801), Some("Existing".into())).unwrap();
    p.set_conductor_physical(
        id(800),
        ConductorPhysical {
            core_mark: Some(CoreMark::new("001".into()).unwrap()),
            nominal_area: Some(NominalArea::new(750000).unwrap()),
            colours: None,
        },
    )
    .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("numbering.json");
    let mut doc = Document::new(p, JsonFile::new(&path));
    doc.save().unwrap();
    let before = doc.session().project().clone();
    let mut opts = options(WireNumberingMode::FillUnnumbered);
    opts.start = NonZeroU64::new(5).unwrap();
    opts.step = NonZeroU64::new(2).unwrap();
    opts.suffix = "-A".into();
    let preview =
        preview_wire_numbering(doc.session(), selection(&[802, 801, 800, 802]), &opts).unwrap();
    assert_eq!(
        preview
            .rows()
            .iter()
            .map(|r| r.after.as_str())
            .collect::<Vec<_>>(),
        ["W005-A", "Existing", "W007-A"]
    );
    assert!(preview.rows()[1].preserved);
    assert_eq!(preview.changed(), 2);
    assert_eq!(doc.session().project(), &before);
    let same = preview_wire_numbering(doc.session(), selection(&[800, 801, 802]), &opts).unwrap();
    assert_eq!(same, preview);
    commit(&mut doc, preview, &[802, 801, 800]).unwrap();
    assert_eq!(doc.session().undo_len(), 1);
    let after = doc.session().project().clone();
    assert_eq!(
        after.conductors().collect::<Vec<_>>(),
        before.conductors().collect::<Vec<_>>()
    );
    assert_eq!(after.drawing(), before.drawing());
    doc.save().unwrap();
    assert_eq!(
        Document::open(JsonFile::new(&path))
            .unwrap()
            .session()
            .project(),
        &after
    );
    doc.undo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &before);
    assert!(doc.session().is_dirty());
    doc.redo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &after);
    assert!(!doc.session().is_dirty());
}

#[test]
fn replacement_swaps_validate_final_map_and_late_failure_restores_exact_values_and_redo() {
    let mut p = fixture();
    p.set_wire_number(id(800), Some("W002".into())).unwrap();
    p.set_wire_number(id(801), Some("W001".into())).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut doc = Document::new(p, JsonFile::new(dir.path().join("p.json")));
    let before = doc.session().project().clone();
    let preview = preview_wire_numbering(
        doc.session(),
        selection(&[801, 800]),
        &options(WireNumberingMode::Replace),
    )
    .unwrap();
    commit(&mut doc, preview, &[800, 801]).unwrap();
    assert_eq!(doc.session().project().wire_number(id(800)), Some("W001"));
    assert_eq!(doc.session().project().wire_number(id(801)), Some("W002"));
    doc.undo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &before);
    let revision = doc.session().revision();
    let redo = doc.session().redo_len();
    let change = Command::ReplaceWireNumbers(BTreeMap::from([
        (id(800), Some("W001".into())),
        (id(801), Some("W002".into())),
    ]));
    assert!(
        doc.execute_batch(revision, vec![change, Command::RemoveConductor(id(999))])
            .is_err()
    );
    assert_eq!(doc.session().project(), &before);
    assert_eq!(doc.session().revision(), revision);
    assert_eq!(doc.session().redo_len(), redo);
    let mut copy = before.clone();
    let exact = copy.clone();
    assert!(
        copy.replace_wire_numbers([(id(800), Some("W001".into()))].into())
            .is_err()
    );
    assert_eq!(copy, exact);
}

#[test]
fn collisions_invalid_patterns_targets_width_and_overflow_never_change_the_session() {
    let mut p = fixture();
    p.set_wire_number(id(803), Some("W001".into())).unwrap();
    let s = Session::new(p);
    let before = s.project().clone();
    let opts = options(WireNumberingMode::Replace);
    assert!(matches!(
        preview_wire_numbering(&s, selection(&[800]), &opts),
        Err(WireNumberingError::Model(ModelError::Property(
            PropertyError::DuplicateWireNumber { .. }
        )))
    ));
    for targets in [
        vec![],
        selection(&[999]),
        vec![ObjectRef::Device(DeviceId::new(1).unwrap())],
        vec![ObjectRef::Route(RouteId::new(1).unwrap())],
    ] {
        assert!(preview_wire_numbering(&s, targets, &opts).is_err());
    }
    for width in [0, 21] {
        let mut o = opts.clone();
        o.min_digits = width;
        assert_eq!(
            preview_wire_numbering(&s, selection(&[800]), &o),
            Err(WireNumberingError::Width)
        );
    }
    let mut o = opts.clone();
    o.start = NonZeroU64::new(u64::MAX).unwrap();
    o.step = NonZeroU64::new(u64::MAX).unwrap();
    let single = preview_wire_numbering(&s, selection(&[800]), &o).unwrap();
    assert_eq!(single.rows()[0].after, format!("W{}", u64::MAX));
    assert_eq!(
        preview_wire_numbering(&s, selection(&[800, 801]), &o),
        Err(WireNumberingError::Overflow)
    );
    for prefix in [" bad".to_owned(), "bad\n".into(), "Ω".repeat(128)] {
        let mut o = opts.clone();
        o.prefix = prefix;
        assert!(preview_wire_numbering(&s, selection(&[800]), &o).is_err());
    }
    let mut literal = opts;
    literal.prefix = "Circuit {literal} ".into();
    literal.suffix = " Ω".into();
    assert_eq!(
        preview_wire_numbering(&s, selection(&[800]), &literal)
            .unwrap()
            .rows()[0]
            .after,
        "Circuit {literal} 001 Ω"
    );
    assert_eq!(s.project(), &before);
    assert_eq!(s.undo_len(), 0);
}

#[test]
fn unchanged_fill_and_replacement_preserve_redo_and_stale_or_mismatched_dispatch_rejects() {
    let mut p = fixture();
    p.set_wire_number(id(800), Some("W001".into())).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut doc = Document::new(p, JsonFile::new(dir.path().join("p.json")));
    let stale = preview_wire_numbering(
        doc.session(),
        selection(&[800]),
        &options(WireNumberingMode::Replace),
    )
    .unwrap();
    doc.execute(
        doc.session().revision(),
        Command::InsertConductor(Conductor::new(id(900), None, None)),
    )
    .unwrap();
    doc.undo(doc.session().revision()).unwrap();
    let revision = doc.session().revision();
    let redo = doc.session().redo_len();
    assert!(commit(&mut doc, stale, &[800]).is_err());
    for mode in [
        WireNumberingMode::FillUnnumbered,
        WireNumberingMode::Replace,
    ] {
        let p = preview_wire_numbering(doc.session(), selection(&[800]), &options(mode)).unwrap();
        assert_eq!(p.changed(), 0);
        commit(&mut doc, p, &[800]).unwrap();
        assert_eq!(doc.session().revision(), revision);
        assert_eq!(doc.session().redo_len(), redo);
    }
    let preview = preview_wire_numbering(
        doc.session(),
        selection(&[800, 801]),
        &options(WireNumberingMode::Replace),
    )
    .unwrap();
    assert!(commit(&mut doc, preview, &[801, 802]).is_err());
    assert_eq!(doc.session().revision(), revision);
}

#[test]
fn batch_numbers_pinned_occurrences_independently_without_changing_physical_source_bodies() {
    let mut body = decode_project(include_str!("fixtures/sensor-module-v3.json")).unwrap();
    body.set_conductor_physical(
        id(2),
        ConductorPhysical {
            core_mark: Some(CoreMark::new("01".into()).unwrap()),
            nominal_area: Some(NominalArea::new(750000).unwrap()),
            colours: None,
        },
    )
    .unwrap();
    let source = DefinitionRef::new(
        DefinitionId::new(77).unwrap(),
        DefinitionRevisionId::new(1).unwrap(),
    );
    let revision = std::sync::Arc::new(
        SubsystemRevision::new(source, SubsystemId::new(10).unwrap(), body).unwrap(),
    );
    let mut p = Project::new(ProjectId::new(777).unwrap());
    p.insert_definition(std::sync::Arc::clone(&revision))
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut doc = Document::new(p, JsonFile::new(dir.path().join("pinned.json")));
    let mut targets = Vec::new();
    for name in ["Left", "Right"] {
        let ids = RandomIds::instance_ids(&revision, InstanceLimits::default()).unwrap();
        targets.extend(ids.conductors.values().copied().map(ObjectRef::Conductor));
        let commands = instance_commands(
            doc.session().project(),
            source,
            ids,
            None,
            name,
            InstanceLimits::default(),
        )
        .unwrap();
        doc.execute_batch(doc.session().revision(), commands)
            .unwrap();
    }
    let before = doc.session().project().clone();
    let preview = preview_wire_numbering(
        doc.session(),
        targets.clone(),
        &options(WireNumberingMode::FillUnnumbered),
    )
    .unwrap();
    assert_eq!(preview.rows().len(), 2);
    let mut context = ActionContext::for_session(doc.session());
    context.selection = targets.into_iter().collect();
    ActionDispatcher::default()
        .invoke(
            &ActionRegistry::builtins(),
            ActionInvocation {
                input_id: InputId::new(1).unwrap(),
                action: ActionId::new("project.wires.number").unwrap(),
                source: InvocationSource::Menu,
                repeat: false,
                context,
                parameters: ActionParameters::WireNumbering(Box::new(preview)),
            },
            Some(&mut doc),
        )
        .unwrap();
    let after = doc.session().project();
    assert_eq!(
        after.instances().collect::<Vec<_>>(),
        before.instances().collect::<Vec<_>>()
    );
    assert_eq!(
        after.conductors().collect::<Vec<_>>(),
        before.conductors().collect::<Vec<_>>()
    );
    assert_eq!(after.definition(source), Some(revision.as_ref()));
    assert!(
        after
            .definition(source)
            .unwrap()
            .content()
            .wire_numbers()
            .next()
            .is_none()
    );
    assert_eq!(
        decode_project(&encode_project(after).unwrap()).unwrap(),
        *after
    );
    doc.undo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &before);
}
