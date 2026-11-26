//! Copies preserve complete family content and never rewrite source publications on failure.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use std::sync::Arc;

fn body() -> TemplateRevision {
    let pin = TemplateRevisionRef {
        definition: TemplateDefinitionId::new(1).unwrap(),
        revision: TemplateRevisionId::new(1).unwrap(),
    };
    TemplateRevision::new(
        pin,
        (1..=2)
            .map(|n| {
                SavedTemplateVariant::new(
                    TemplateVariantRef {
                        definition: pin.definition,
                        revision: pin.revision,
                        variant: TemplateVariantId::new(n).unwrap(),
                    },
                    format!("Variant {n}"),
                    SheetTemplate::StandardV1
                        .layout(&SheetPaper::default())
                        .unwrap(),
                )
                .unwrap()
            })
            .collect(),
    )
    .unwrap()
}

#[test]
fn duplicate_copies_every_variant_without_publication_and_rejects_stale_or_reused_identity() {
    let source = body();
    let editor = TemplateDocument::open(&source);
    let new_definition = TemplateDefinitionId::new(2).unwrap();
    let copy = editor.duplicate(editor.revision(), new_definition).unwrap();
    assert_ne!(copy.revision(), editor.revision());
    assert_eq!(copy.definition(), new_definition);
    assert_eq!(copy.published(), None);
    assert!(copy.is_dirty());
    assert_eq!((copy.undo_len(), copy.redo_len()), (0, 0));
    assert_eq!(copy.variants().len(), 2);
    for (id, value) in editor.variants() {
        assert_eq!(copy.variant(id), Some(value));
    }
    assert!(!editor.is_dirty());
    assert_eq!(editor.published(), Some(source.reference()));
    assert!(editor.duplicate(copy.revision(), new_definition).is_err());
    assert!(
        editor
            .duplicate(editor.revision(), editor.definition())
            .is_err()
    );
}

#[test]
fn save_as_new_retains_history_on_failure_then_publishes_offline_family_and_exact_checkpoint() {
    let dir = tempfile::tempdir().unwrap();
    let store = TemplateLibraryFile::new(dir.path().join("templates.json"));
    let source = body();
    let mut publisher = TemplatePublisher::new(store.clone());
    publisher
        .publish(Arc::new(source.clone()), Recommendation::RecommendPublished)
        .unwrap();
    let mut editor = TemplateDocument::open(&source);
    let id = TemplateVariantId::new(1).unwrap();
    let layout = editor.variant(id).unwrap().layout().clone();
    editor
        .replace_variant(editor.revision(), id, "Copy name".into(), layout.clone())
        .unwrap();
    editor
        .replace_variant(editor.revision(), id, "Later".into(), layout)
        .unwrap();
    editor.undo(editor.revision()).unwrap();
    let token = editor.revision();
    let counts = (editor.undo_len(), editor.redo_len());
    let variants = editor
        .variants()
        .map(|(id, v)| (id, v.clone()))
        .collect::<Vec<_>>();
    let mut external = TemplatePublisher::open(store.clone()).unwrap();
    external
        .set_recommended(source.reference().definition, None)
        .unwrap();
    let definition = TemplateDefinitionId::new(2).unwrap();
    let revision = TemplateRevisionId::new(2).unwrap();
    assert!(
        editor
            .save_as_new(token, definition, revision, &mut publisher)
            .is_err()
    );
    assert_eq!(editor.revision(), token);
    assert_eq!(editor.definition(), source.reference().definition);
    assert_eq!(editor.published(), Some(source.reference()));
    assert_eq!((editor.undo_len(), editor.redo_len()), counts);
    assert!(editor.is_dirty());
    publisher.reload().unwrap();
    assert!(
        editor
            .save_as_new(token, editor.definition(), revision, &mut publisher)
            .is_err()
    );
    let saved = editor
        .save_as_new(token, definition, revision, &mut publisher)
        .unwrap();
    assert!(!editor.is_dirty());
    assert_ne!(editor.revision(), token);
    assert_eq!((editor.undo_len(), editor.redo_len()), counts);
    assert_eq!(
        publisher.catalog().revision(source.reference()),
        Some(&source)
    );
    assert_eq!(publisher.catalog().recommended(definition), None);
    assert!(
        editor
            .replace_variant(
                token,
                id,
                "Stale".into(),
                editor.variant(id).unwrap().layout().clone()
            )
            .is_err()
    );
    editor.undo(editor.revision()).unwrap();
    assert!(editor.is_dirty());
    assert_eq!(editor.variant(id).unwrap().name(), "Variant 1");
    editor.redo(editor.revision()).unwrap();
    assert!(!editor.is_dirty());
    assert_eq!(editor.published(), Some(saved));
    let reopened = TemplatePublisher::open(store).unwrap();
    let copy = reopened.catalog().revision(saved).unwrap();
    assert_eq!(copy.variants().len(), 2);
    for (id, value) in variants {
        let published = copy.variant(id).unwrap();
        assert_eq!(published.name(), value.name());
        assert_eq!(published.layout(), value.layout());
    }
}
