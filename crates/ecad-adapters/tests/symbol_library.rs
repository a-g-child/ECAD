//! Real symbol catalogues keep category identity, revision order and immutable bodies through safe writes.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use std::sync::Arc;
fn body(revision: u128, name: &str) -> Arc<SymbolRevision> {
    Arc::new(
        SymbolRevision::new(
            SymbolRef {
                definition: SymbolDefinitionId::new(1).unwrap(),
                revision: SymbolRevisionId::new(revision).unwrap(),
            },
            name.into(),
            vec![vec![
                DrawingPoint { x: 0, y: 0 },
                DrawingPoint { x: 10000, y: 0 },
            ]],
            vec![SymbolPin {
                id: SymbolPinId::new(1).unwrap(),
                label: "1".into(),
                position: DrawingPoint { x: 0, y: 0 },
            }],
        )
        .unwrap(),
    )
}
#[test]
fn category_tree_validation_and_numbered_immutable_revisions_roundtrip_canonically() {
    let mut c = SymbolLibrary::default();
    let root = SymbolCategoryId::new(1).unwrap();
    let child = SymbolCategoryId::new(2).unwrap();
    c.set_category(SymbolCategory {
        id: root,
        parent: None,
        name: "Connectors".into(),
    })
    .unwrap();
    c.set_category(SymbolCategory {
        id: child,
        parent: Some(root),
        name: "Terminal blocks".into(),
    })
    .unwrap();
    let old = c.clone();
    assert!(
        c.set_category(SymbolCategory {
            id: root,
            parent: Some(child),
            name: "Cycle".into()
        })
        .is_err()
    );
    assert_eq!(c, old);
    assert!(
        c.set_category(SymbolCategory {
            id: SymbolCategoryId::new(3).unwrap(),
            parent: Some(root),
            name: "terminal blocks".into()
        })
        .is_err()
    );
    let a = body(100, "Original");
    let b = body(2, "Revised");
    c.publish(a.clone()).unwrap();
    c.publish(b.clone()).unwrap();
    c.set_recommended(a.reference().definition, Some(a.reference()))
        .unwrap();
    assert_eq!(c.revision_number(a.reference()), Some(1));
    assert_eq!(c.revision_number(b.reference()), Some(2));
    c.set_metadata(
        a.reference().definition,
        SymbolMetadata {
            category: Some(child),
            description: "Test".into(),
            tags: vec!["connector".into()],
            removed: true,
        },
    )
    .unwrap();
    assert!(c.remove_category(child).is_err());
    let encoded = encode_symbol_library(&c).unwrap();
    assert_eq!(decode_symbol_library(&encoded).unwrap(), c);
    assert_eq!(
        encode_symbol_library(&decode_symbol_library(&encoded).unwrap()).unwrap(),
        encoded
    );
    let before = c.clone();
    assert!(c.publish(body(100, "Rewritten")).is_err());
    assert_eq!(c, before);
    let mut value: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    value["revisions"][0]["number"] = serde_json::json!(9);
    assert!(decode_symbol_library(&value.to_string()).is_err());
    let mut value: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    let duplicate = value["revisions"][0].clone();
    value["revisions"].as_array_mut().unwrap().push(duplicate);
    assert!(decode_symbol_library(&value.to_string()).is_err());
}
#[test]
fn observed_writers_locks_failed_reload_and_archive_never_rewrite_published_history() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("symbols.json");
    let store = SymbolLibraryFile::new(&path);
    let mut first = SymbolPublisher::new(store.clone());
    let a = body(1, "One pin");
    first
        .publish(a.clone(), Recommendation::RecommendPublished)
        .unwrap();
    let mut second = SymbolPublisher::open(store.clone()).unwrap();
    let old = second.catalog().clone();
    first
        .publish(body(2, "Two"), Recommendation::RecommendPublished)
        .unwrap();
    assert!(matches!(
        second.publish(body(3, "Stale"), Recommendation::RecommendPublished),
        Err(SymbolLibraryFileError::ExternalChange(_))
    ));
    assert_eq!(second.catalog(), &old);
    second.reload().unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let lock = store.lock_path().unwrap();
    std::fs::write(&lock, "retained").unwrap();
    assert!(matches!(
        second.update(second.catalog().clone()),
        Err(SymbolLibraryFileError::Busy(_))
    ));
    assert!(lock.exists());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    std::fs::remove_file(lock).unwrap();
    let snapshot = store.load_snapshot().unwrap();
    let mut rewrite = SymbolLibrary::default();
    rewrite.publish(body(1, "Different")).unwrap();
    assert!(matches!(
        store.save_if_unchanged(&rewrite, Some(&snapshot.version)),
        Err(SymbolLibraryFileError::HistoryRewrite(_))
    ));
    let mut archive = second.catalog().clone();
    let id = a.reference().definition;
    let mut metadata = archive.metadata(id).unwrap().clone();
    metadata.removed = true;
    archive.set_metadata(id, metadata).unwrap();
    second.update(archive).unwrap();
    assert_eq!(second.catalog().revision(a.reference()), Some(a.as_ref()));
    let saved = second.catalog().clone();
    std::fs::write(&path, "broken").unwrap();
    assert!(second.reload().is_err());
    assert_eq!(second.catalog(), &saved);
}
#[test]
fn standalone_golden_symbol_catalogue_is_strict_and_canonical() {
    let text = include_str!("fixtures/symbol-library-v1.json");
    let catalog = decode_symbol_library(text).unwrap();
    assert_eq!(encode_symbol_library(&catalog).unwrap(), text);
    let mut data: serde_json::Value = serde_json::from_str(text).unwrap();
    data["unknown"] = true.into();
    assert!(decode_symbol_library(&data.to_string()).is_err());
    data.as_object_mut().unwrap().remove("unknown");
    data["schema_version"] = 99.into();
    assert!(decode_symbol_library(&data.to_string()).is_err());
}
