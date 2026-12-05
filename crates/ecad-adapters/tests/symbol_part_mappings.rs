//! Structural maps retain exact endpoints, defaults and immutable publication history.
use ecad_adapters::*;
use ecad_app::VersionedManufacturerLibraryStore;
use ecad_domain::*;
use std::{collections::BTreeMap, sync::Arc};
fn sources() -> (
    SymbolRevision,
    Arc<ManufacturerPart>,
    ManufacturerLibraryDetails,
) {
    let symbol = SymbolRevision::generic_two_pin(
        SymbolRef {
            definition: SymbolDefinitionId::new(1).unwrap(),
            revision: SymbolRevisionId::new(2).unwrap(),
        },
        [SymbolPinId::new(3).unwrap(), SymbolPinId::new(4).unwrap()],
    )
    .unwrap();
    let part = Arc::new(
        ManufacturerPart::new(ManufacturerPartContent {
            reference: ManufacturerPartRef {
                definition: ManufacturerPartId::new(5).unwrap(),
                revision: ManufacturerPartRevisionId::new(6).unwrap(),
            },
            manufacturer: "Maker".into(),
            order_code: "001".into(),
            description: "".into(),
            source: "Local declaration".into(),
            kind: PartKind::Connector,
            interface: None,
            terminals: vec![],
        })
        .unwrap(),
    );
    let details = ManufacturerLibraryDetails {
        record: ManufacturerCatalogueRecord {
            connections: Some(
                (1..=3)
                    .map(|i| ManufacturerConnection {
                        id: ManufacturerConnectionId::new(i + 10).unwrap(),
                        reference: i.to_string(),
                        details: "".into(),
                    })
                    .collect(),
            ),
            ..Default::default()
        },
        ..Default::default()
    };
    (symbol, part, details)
}
#[test]
fn maps_allow_unused_contacts_and_reject_incomplete_duplicate_or_foreign_links() {
    let (symbol, part, details) = sources();
    let mut map = SymbolPartMapping {
        mode: ecad_domain::MappingMode::Custom,
        symbol: symbol.reference(),
        part: part.reference(),
        links: BTreeMap::new(),
    };
    assert!(map.validate(&symbol, &part, &details.record).is_err());
    map.auto_map(&symbol, &part, &details.record);
    assert_eq!(map.links.len(), 2);
    map.validate(&symbol, &part, &details.record).unwrap();
    let mut bad = map.clone();
    bad.links.insert(
        SymbolPinId::new(3).unwrap(),
        PartConnectionRef::Catalogue(ManufacturerConnectionId::new(12).unwrap()),
    );
    assert!(bad.validate(&symbol, &part, &details.record).is_err());
    let mut duplicate_names = details.record.clone();
    duplicate_names.connections.as_mut().unwrap()[2].reference = "1".into();
    let mut ambiguous = SymbolPartMapping {
        links: BTreeMap::new(),
        ..map
    };
    ambiguous.auto_map(&symbol, &part, &duplicate_names);
    assert_eq!(ambiguous.links.len(), 1);
}
#[test]
fn reusable_map_defaults_round_trip_without_rewriting_sources_or_prior_maps() {
    let (symbol, part, details) = sources();
    let mut library = ManufacturerLibrary::default();
    library
        .publish_with_details(part.clone(), details.clone())
        .unwrap();
    let mut map = SymbolPartMapping {
        mode: ecad_domain::MappingMode::Custom,
        symbol: symbol.reference(),
        part: part.reference(),
        links: BTreeMap::new(),
    };
    map.auto_map(&symbol, &part, &details.record);
    library
        .mappings
        .publish(map.clone(), &symbol, &part, &details.record, true, true)
        .unwrap();
    let text = encode_manufacturer_library(&library).unwrap();
    assert!(text.contains("\"schema_version\": 4"));
    assert_eq!(decode_manufacturer_library(&text).unwrap(), library);
    let dir = tempfile::tempdir().unwrap();
    let store = ManufacturerLibraryFile::new(dir.path().join("parts.json"));
    let version = store.save_if_unchanged(&library, None).unwrap();
    let before = library.clone();
    map.links.insert(
        SymbolPinId::new(4).unwrap(),
        PartConnectionRef::Catalogue(ManufacturerConnectionId::new(13).unwrap()),
    );
    library
        .mappings
        .publish(map.clone(), &symbol, &part, &details.record, true, false)
        .unwrap();
    assert!(library.retains(&before));
    assert_eq!(library.mappings.for_symbol(symbol.reference()), Some(&map));
    assert!(library.mappings.for_part(part.reference()).is_none());
    let next = store.save_if_unchanged(&library, Some(&version)).unwrap();
    assert_ne!(version, next);
    assert_eq!(store.load_snapshot().unwrap().catalog, library);
    assert!(store.save_if_unchanged(&before, Some(&next)).is_err());
    assert_eq!(library.part(part.reference()), Some(&part));
}
#[test]
fn selecting_an_earlier_profile_and_independent_parts_preserves_history_and_defaults() {
    let (symbol, part, details) = sources();
    let mut c = ManufacturerLibrary::default();
    c.publish_with_details(part.clone(), details.clone())
        .unwrap();
    let mut first = SymbolPartMapping {
        mode: ecad_domain::MappingMode::Custom,
        symbol: symbol.reference(),
        part: part.reference(),
        links: BTreeMap::new(),
    };
    first.auto_map(&symbol, &part, &details.record);
    c.mappings
        .publish(first.clone(), &symbol, &part, &details.record, true, true)
        .unwrap();
    let mut second = first.clone();
    second.links.insert(
        SymbolPinId::new(4).unwrap(),
        PartConnectionRef::Catalogue(ManufacturerConnectionId::new(13).unwrap()),
    );
    c.mappings
        .publish(second, &symbol, &part, &details.record, true, true)
        .unwrap();
    c.mappings
        .publish(first.clone(), &symbol, &part, &details.record, true, true)
        .unwrap();
    let mut content = part.content().clone();
    content.reference.definition = ManufacturerPartId::new(100).unwrap();
    content.order_code = "OTHER".into();
    let other = Arc::new(ManufacturerPart::new(content).unwrap());
    c.publish_with_details(other.clone(), details.clone())
        .unwrap();
    let other_map = SymbolPartMapping {
        part: other.reference(),
        ..first.clone()
    };
    c.mappings
        .publish(other_map, &symbol, &other, &details.record, false, true)
        .unwrap();
    assert_eq!(c.mappings.for_symbol(symbol.reference()), Some(&first));
    assert_eq!(
        c.mappings.for_pair(symbol.reference(), part.reference()),
        Some(&first)
    );
    assert!(c.mappings.for_part(other.reference()).is_some());
    assert_eq!(c.mappings.maps().len(), 3);
    let encoded = encode_manufacturer_library(&c).unwrap();
    assert_eq!(decode_manufacturer_library(&encoded).unwrap(), c);
    let mut malformed: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    malformed["mappings"][0]["links"][1] = malformed["mappings"][0]["links"][0].clone();
    assert!(decode_manufacturer_library(&malformed.to_string()).is_err());
}
#[test]
fn adapter_rejects_restored_foreign_endpoints_before_creating_a_destination() {
    let (symbol, part, details) = sources();
    let mut library = ManufacturerLibrary::default();
    library.publish_with_details(part.clone(), details).unwrap();
    library
        .mappings
        .restore(
            SymbolPartMapping {
                mode: ecad_domain::MappingMode::Custom,
                symbol: symbol.reference(),
                part: part.reference(),
                links: BTreeMap::from([(
                    SymbolPinId::new(3).unwrap(),
                    PartConnectionRef::Catalogue(ManufacturerConnectionId::new(999).unwrap()),
                )]),
            },
            true,
            true,
        )
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("parts.json");
    assert!(
        ManufacturerLibraryFile::new(&path)
            .save_if_unchanged(&library, None)
            .is_err()
    );
    assert!(!path.exists());
}

#[test]
fn automatic_mode_is_versioned_and_requires_unique_exact_reference_links() {
    let (symbol, part, details) = sources();
    let mut map = SymbolPartMapping {
        mode: MappingMode::Automatic,
        symbol: symbol.reference(),
        part: part.reference(),
        links: BTreeMap::new(),
    };
    map.auto_map(&symbol, &part, &details.record);
    map.validate(&symbol, &part, &details.record).unwrap();
    let mut library = ManufacturerLibrary::default();
    library
        .publish_with_details(part.clone(), details.clone())
        .unwrap();
    library
        .mappings
        .publish(map.clone(), &symbol, &part, &details.record, true, true)
        .unwrap();
    let encoded = encode_manufacturer_library(&library).unwrap();
    assert!(encoded.contains("\"schema_version\": 5"));
    assert_eq!(decode_manufacturer_library(&encoded).unwrap(), library);
    let mut downgraded: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    downgraded["schema_version"] = 4.into();
    assert!(decode_manufacturer_library(&downgraded.to_string()).is_err());
    map.links.insert(
        SymbolPinId::new(3).unwrap(),
        PartConnectionRef::Catalogue(ManufacturerConnectionId::new(13).unwrap()),
    );
    assert!(map.validate(&symbol, &part, &details.record).is_err());
    map.mode = MappingMode::Custom;
    map.validate(&symbol, &part, &details.record).unwrap();
    let mut leading_zero = details.record;
    leading_zero.connections.as_mut().unwrap()[0].reference = "01".into();
    map.links.clear();
    map.auto_map(&symbol, &part, &leading_zero);
    assert_eq!(map.links.len(), 1);
}
