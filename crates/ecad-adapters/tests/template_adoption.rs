//! Selected sheet revision adoption preserves real source drawings, exact intent and offline bodies.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use std::{collections::BTreeMap, sync::Arc};
fn body(revision: u128, variants: &[u128], width: u32) -> Arc<TemplateRevision> {
    let pin = TemplateRevisionRef {
        definition: TemplateDefinitionId::new(1).unwrap(),
        revision: TemplateRevisionId::new(revision).unwrap(),
    };
    Arc::new(
        TemplateRevision::new(
            pin,
            variants
                .iter()
                .map(|id| {
                    SavedTemplateVariant::new(
                        TemplateVariantRef {
                            definition: pin.definition,
                            revision: pin.revision,
                            variant: TemplateVariantId::new(*id).unwrap(),
                        },
                        format!("Paper {id}"),
                        SheetTemplate::StandardV1
                            .layout(&SheetPaper {
                                width,
                                height: if width == 420_000 { 297_000 } else { 210_000 },
                                ..SheetPaper::default()
                            })
                            .unwrap(),
                    )
                    .unwrap()
                })
                .collect(),
        )
        .unwrap(),
    )
}
fn fixture() -> Project {
    let mut p = decode_project(include_str!("fixtures/routed-conveyor-v13.json")).unwrap();
    let source = body(1, &[1, 2], 297_000);
    p.insert_template_revision(source.clone()).unwrap();
    let pin = source.variants().next().unwrap().reference();
    let mut assignments = p.template_assignments();
    assignments.documents[0].1 = SheetTemplate::Saved(pin);
    p.replace_template_assignments(assignments).unwrap();
    let view = p.drawing().views().next().unwrap().id;
    for n in 1..=4 {
        let variant = if n == 2 { 2 } else { 1 };
        p.insert_sheet(
            DrawingSheet {
                entries: Default::default(),
                id: SheetId::new(n).unwrap(),
                kind: if n == 4 {
                    SheetKind::DrawingList
                } else {
                    SheetKind::Schematic
                },
                template: (n >= 3).then_some(SheetTemplate::Saved(pin)),
                folder: String::new(),
                inherited_variant: (n < 3).then_some(TemplateVariantId::new(variant).unwrap()),
                number: format!("D{n}"),
                title: format!("Sheet {n}\nRetained title"),
                paper: SheetPaper::default(),
                placement: (n != 4).then_some(SheetViewPlacement {
                    view,
                    paper_origin: DrawingPoint {
                        x: 20_000,
                        y: 60_000,
                    },
                    view_origin: DrawingPoint { x: 1_000, y: 2_000 },
                    numerator: 1,
                    denominator: 2,
                }),
            },
            p.sheets().len(),
        )
        .unwrap();
    }
    p
}
fn commit(
    doc: &mut Document<JsonFile>,
    preview: TemplateAdoptionPreview,
    input: u64,
) -> Result<ActionOutcome, ActionDispatchError<ProjectFileError>> {
    ActionDispatcher::default().invoke(
        &ActionRegistry::builtins(),
        ActionInvocation {
            input_id: InputId::new(input).unwrap(),
            action: ActionId::new("drawing.templates.update").unwrap(),
            source: InvocationSource::Toolbar,
            repeat: false,
            context: ActionContext::for_session(doc.session()),
            parameters: ActionParameters::TemplateAdoption(Box::new(preview)),
        },
        Some(doc),
    )
}
#[test]
fn selected_adoption_imports_once_preserves_other_pins_and_undoes_exactly_after_offline_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let mut doc = Document::new(fixture(), JsonFile::new(dir.path().join("project.json")));
    doc.save().unwrap();
    let before = doc.session().project().clone();
    let saved = encode_project(&before).unwrap();
    let mappings = [1, 4]
        .map(|n| (SheetId::new(n).unwrap(), TemplateVariantId::new(1).unwrap()))
        .into();
    let preview =
        preview_template_adoption(doc.session(), body(2, &[1, 3], 420_000), mappings).unwrap();
    assert_eq!(doc.session().project(), &before);
    let candidate = preview.candidate();
    assert_eq!(candidate.drawing(), before.drawing());
    assert_eq!(candidate.drawing_documents(), before.drawing_documents());
    assert_eq!(candidate.template_defaults(), before.template_defaults());
    for n in [2, 3] {
        assert_eq!(
            candidate.sheet(SheetId::new(n).unwrap()),
            before.sheet(SheetId::new(n).unwrap())
        );
    }
    let first = candidate.sheet(SheetId::new(1).unwrap()).unwrap();
    assert!(first.template.is_some());
    assert_eq!(first.inherited_variant, None);
    assert_eq!(first.placement, before.sheets()[0].placement);
    assert_eq!(first.paper.width, 420_000);
    let list = SheetId::new(4).unwrap();
    assert!(
        candidate.drawing_list(list).unwrap().unwrap().capacity
            > before.drawing_list(list).unwrap().unwrap().capacity
    );
    let values = |project: &Project| {
        project
            .sheet_frame(first.id)
            .unwrap()
            .cells
            .into_iter()
            .map(|c| (c.field, c.caption, c.value))
            .collect::<Vec<_>>()
    };
    assert_eq!(values(candidate), values(&before));
    commit(&mut doc, preview, 1).unwrap();
    assert_eq!(doc.session().undo_len(), 1);
    let after = encode_project(doc.session().project()).unwrap();
    doc.undo(doc.session().revision()).unwrap();
    assert_eq!(encode_project(doc.session().project()).unwrap(), saved);
    assert_eq!(doc.session().redo_len(), 1);
    // Equal effective pins retain inheritance and redo, rather than creating equal-valued overrides.
    let noop = preview_template_adoption(
        doc.session(),
        body(1, &[1, 2], 297_000),
        [(SheetId::new(1).unwrap(), TemplateVariantId::new(1).unwrap())].into(),
    )
    .unwrap();
    commit(&mut doc, noop, 2).unwrap();
    assert_eq!(doc.session().redo_len(), 1);
    assert_eq!(doc.session().project(), &before);
    doc.redo(doc.session().revision()).unwrap();
    assert_eq!(encode_project(doc.session().project()).unwrap(), after);
    doc.save().unwrap();
    let reopened = Document::open(JsonFile::new(dir.path().join("project.json"))).unwrap();
    assert_eq!(encode_project(reopened.session().project()).unwrap(), after);
}
#[test]
fn missing_variants_mixed_definitions_and_stale_proposals_fail_without_edits() {
    let dir = tempfile::tempdir().unwrap();
    let mut doc = Document::new(fixture(), JsonFile::new(dir.path().join("p.json")));
    let before = doc.session().project().clone();
    let target = body(2, &[1, 3], 420_000);
    let foreign_pin = TemplateVariantRef {
        definition: TemplateDefinitionId::new(999).unwrap(),
        revision: TemplateRevisionId::new(2).unwrap(),
        variant: TemplateVariantId::new(1).unwrap(),
    };
    let foreign = Arc::new(
        TemplateRevision::new(
            foreign_pin.revision_ref(),
            vec![
                SavedTemplateVariant::new(
                    foreign_pin,
                    "Foreign".into(),
                    SheetTemplate::StandardV1
                        .layout(&SheetPaper::default())
                        .unwrap(),
                )
                .unwrap(),
            ],
        )
        .unwrap(),
    );
    assert!(matches!(
        preview_template_adoption(
            doc.session(),
            foreign,
            [(SheetId::new(1).unwrap(), foreign_pin.variant)].into()
        ),
        Err(TemplateAdoptionError::Lineage(_))
    ));
    assert!(
        preview_template_adoption(
            doc.session(),
            body(1, &[1, 2], 420_000),
            [(SheetId::new(1).unwrap(), TemplateVariantId::new(1).unwrap())].into()
        )
        .is_err()
    );
    assert!(preview_template_adoption(doc.session(), target.clone(), BTreeMap::new()).is_err());
    assert!(
        preview_template_adoption(
            doc.session(),
            target.clone(),
            [(SheetId::new(2).unwrap(), TemplateVariantId::new(2).unwrap())].into()
        )
        .is_err()
    );
    let replacement = preview_template_adoption(
        doc.session(),
        target.clone(),
        [(SheetId::new(2).unwrap(), TemplateVariantId::new(3).unwrap())].into(),
    )
    .unwrap();
    assert_eq!(
        replacement.candidate().sheets()[1].template,
        Some(SheetTemplate::Saved(
            target
                .variant(TemplateVariantId::new(3).unwrap())
                .unwrap()
                .reference()
        ))
    );
    assert_eq!(doc.session().project(), &before);
    let preview = preview_template_adoption(
        doc.session(),
        target,
        [(SheetId::new(1).unwrap(), TemplateVariantId::new(1).unwrap())].into(),
    )
    .unwrap();
    let mut sheet = before.sheets()[2].clone();
    sheet.title = "Changed project".into();
    doc.execute(
        doc.session().revision(),
        Command::Sheet(SheetCommand::Replace(sheet)),
    )
    .unwrap();
    let current = encode_project(doc.session().project()).unwrap();
    assert!(commit(&mut doc, preview, 3).is_err());
    assert_eq!(encode_project(doc.session().project()).unwrap(), current);
    assert_eq!(doc.session().undo_len(), 1);
}

#[test]
fn already_bundled_target_remains_pinned_elsewhere_after_undo() {
    let dir = tempfile::tempdir().unwrap();
    let mut project = fixture();
    let target = body(2, &[1, 3], 420_000);
    project.insert_template_revision(target.clone()).unwrap();
    let mut sibling = project.sheets()[2].clone();
    let variant = target.variant(TemplateVariantId::new(1).unwrap()).unwrap();
    sibling.template = Some(SheetTemplate::Saved(variant.reference()));
    sibling.paper = variant.layout().paper().clone();
    project.replace_sheet(sibling).unwrap();
    let before = project.clone();
    let mut doc = Document::new(project, JsonFile::new(dir.path().join("project.json")));
    let preview = preview_template_adoption(
        doc.session(),
        target.clone(),
        [(SheetId::new(1).unwrap(), TemplateVariantId::new(1).unwrap())].into(),
    )
    .unwrap();
    commit(&mut doc, preview, 1).unwrap();
    doc.undo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &before);
    assert_eq!(
        doc.session()
            .project()
            .template_revision(target.reference()),
        Some(target.as_ref())
    );
}
