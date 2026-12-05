//! Reusable manufacturer persistence retains immutable history and coordinates observed writers.
use ecad_adapters::*;
use ecad_app::VersionedManufacturerLibraryStore;
use ecad_domain::*;
#[allow(dead_code)]
#[path = "support/manufacturer_part_fixture.rs"]
mod fixture;
#[test]
fn manufacturer_library_roundtrips_exact_values_and_rejects_malformed_history() {
    let mut library = ManufacturerLibrary::default();
    library.publish(fixture::part()).unwrap();
    library
        .set_removed(fixture::reference().definition, true)
        .unwrap();
    let text = encode_manufacturer_library(&library).unwrap();
    assert_eq!(decode_manufacturer_library(&text).unwrap(), library);
    assert_eq!(library.revision_number(fixture::reference()), Some(1));
    let mut value: serde_json::Value = serde_json::from_str(&text).unwrap();
    let duplicate = value["parts"][0].clone();
    value["parts"].as_array_mut().unwrap().push(duplicate);
    assert!(decode_manufacturer_library(&value.to_string()).is_err());
    let mut value: serde_json::Value = serde_json::from_str(&text).unwrap();
    value["unexpected"] = true.into();
    assert!(decode_manufacturer_library(&value.to_string()).is_err());
    assert!(
        decode_manufacturer_library(
            &text.replace("\"schema_version\": 1", "\"schema_version\": 2")
        )
        .is_err()
    );
}
#[test]
fn manufacturer_library_conflicts_locks_and_history_rewrites_preserve_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("parts.json");
    let store = ManufacturerLibraryFile::new(&path);
    let mut library = ManufacturerLibrary::default();
    library.publish(fixture::part()).unwrap();
    let version = store.save_if_unchanged(&library, None).unwrap();
    let observed = store.load_snapshot().unwrap();
    assert_eq!(observed.catalog, library);
    assert!(
        store
            .save_if_unchanged(&ManufacturerLibrary::default(), Some(&version))
            .is_err()
    );
    assert_eq!(store.load_snapshot().unwrap().catalog, library);
    library
        .set_removed(fixture::reference().definition, true)
        .unwrap();
    let new_version = store.save_if_unchanged(&library, Some(&version)).unwrap();
    assert!(matches!(
        store.save_if_unchanged(&observed.catalog, Some(&version)),
        Err(ManufacturerLibraryFileError::ExternalChange)
    ));
    let lock = dir.path().join(".parts.json.ecad-library-lock");
    std::fs::write(&lock, b"retained").unwrap();
    assert!(matches!(
        store.save_if_unchanged(&library, Some(&new_version)),
        Err(ManufacturerLibraryFileError::Busy(_))
    ));
    assert!(lock.exists());
    assert_eq!(store.load_snapshot().unwrap().catalog, library);
}
#[test]
fn manufacturer_library_revisions_append_without_rewriting_earlier_contacts() {
    let mut library = ManufacturerLibrary::default();
    let original = fixture::part();
    library.publish(original.clone()).unwrap();
    let mut content = original.content().clone();
    content.order_code = "NEW-REVISION".into();
    assert!(
        library
            .publish(std::sync::Arc::new(
                ManufacturerPart::new(content.clone()).unwrap()
            ))
            .is_err()
    );
    content.reference.revision = ManufacturerPartRevisionId::new(2).unwrap();
    library
        .publish(std::sync::Arc::new(
            ManufacturerPart::new(content.clone()).unwrap(),
        ))
        .unwrap();
    assert_eq!(library.part(original.reference()).unwrap(), &original);
    assert_eq!(library.revision_number(content.reference), Some(2));
    assert_eq!(
        decode_manufacturer_library(&encode_manufacturer_library(&library).unwrap()).unwrap(),
        library
    );
}

#[test]
fn manufacturer_reference_information_is_immutable_embedded_and_versioned() {
    use std::sync::Arc;
    let picture =
        import_picture(include_bytes!("../../../apps/desktop/tests/fixtures/picture.png").to_vec())
            .unwrap();
    let details = ManufacturerLibraryDetails {
        series: "Example series".into(),
        picture: Some(picture.clone()),
        record: Default::default(),
    };
    let mut c = ManufacturerLibrary::default();
    c.publish_with_details(fixture::part(), details.clone())
        .unwrap();
    let mut changed = details.clone();
    changed.series = "Rewritten".into();
    assert!(
        c.publish_with_details(fixture::part(), changed.clone())
            .is_err()
    );
    let mut body = fixture::part().content().clone();
    body.reference.revision = ManufacturerPartRevisionId::new(2).unwrap();
    c.publish_with_details(Arc::new(ManufacturerPart::new(body).unwrap()), changed)
        .unwrap();
    let encoded = encode_manufacturer_library(&c).unwrap();
    let value: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    assert_eq!(value["schema_version"], 2);
    assert_eq!(value["assets"].as_object().unwrap().len(), 1);
    let decoded = decode_manufacturer_library(&encoded).unwrap();
    assert_eq!(decoded, c);
    assert_eq!(
        decoded
            .details(fixture::reference())
            .unwrap()
            .picture
            .as_ref()
            .unwrap()
            .bytes(),
        picture.bytes()
    );
    let dir = tempfile::tempdir().unwrap();
    let store = ManufacturerLibraryFile::new(dir.path().join("parts.json"));
    let version = store.save_if_unchanged(&c, None).unwrap();
    assert_eq!(store.load_snapshot().unwrap().catalog, c);
    let mut rewritten = ManufacturerLibrary::default();
    rewritten.publish(fixture::part()).unwrap();
    assert!(store.save_if_unchanged(&rewritten, Some(&version)).is_err());
    assert_eq!(store.load_snapshot().unwrap().catalog, c);
}
#[test]
fn manufacturer_reference_envelopes_reject_downgrades_missing_or_invalid_assets() {
    let png =
        import_picture(include_bytes!("../../../apps/desktop/tests/fixtures/picture.png").to_vec())
            .unwrap();
    let mut c = ManufacturerLibrary::default();
    c.publish_with_details(
        fixture::part(),
        ManufacturerLibraryDetails {
            series: "Series".into(),
            picture: Some(png),
            record: Default::default(),
        },
    )
    .unwrap();
    let original: serde_json::Value =
        serde_json::from_str(&encode_manufacturer_library(&c).unwrap()).unwrap();
    for corrupt in [
        "downgrade",
        "missing",
        "corrupt",
        "foreign",
        "duplicate",
        "null",
    ] {
        let mut value = original.clone();
        match corrupt {
            "downgrade" => value["schema_version"] = 1.into(),
            "missing" => value["assets"] = serde_json::json!({}),
            "corrupt" => {
                let key = value["assets"]
                    .as_object()
                    .unwrap()
                    .keys()
                    .next()
                    .unwrap()
                    .clone();
                value["assets"][key] = "invalid image".into();
            }
            "foreign" => value["details"][0]["revision"] = format!("{:032x}", 999).into(),
            "duplicate" => {
                let duplicate = value["details"][0].clone();
                value["details"].as_array_mut().unwrap().push(duplicate);
            }
            "null" => value["details"] = serde_json::Value::Null,
            _ => unreachable!(),
        }
        assert!(
            decode_manufacturer_library(&value.to_string()).is_err(),
            "{corrupt}"
        );
    }
    let legacy = encode_manufacturer_library(&ManufacturerLibrary::default()).unwrap();
    assert!(legacy.contains("\"schema_version\": 1"));
    assert_eq!(
        encode_manufacturer_library(&decode_manufacturer_library(&legacy).unwrap()).unwrap(),
        legacy
    );
}
#[test]
fn manufacturer_required_field_errors_identify_the_missing_input() {
    for (field, label) in [
        ("manufacturer", "Manufacturer"),
        ("code", "Order code"),
        ("source", "Declaration source"),
        ("family", "Part interface family"),
        ("keying", "Part interface keying"),
    ] {
        let mut c = fixture::part().content().clone();
        match field {
            "manufacturer" => c.manufacturer.clear(),
            "code" => c.order_code.clear(),
            "source" => c.source.clear(),
            "family" => c.interface.as_mut().unwrap().family.clear(),
            "keying" => c.interface.as_mut().unwrap().keying.clear(),
            _ => unreachable!(),
        }
        let message = ManufacturerPart::new(c).unwrap_err().to_string();
        assert!(message.contains(label), "{message}");
        assert!(message.contains("required"));
    }
}

#[test]
fn manufacturer_v1_upgrade_retains_old_body_and_embeds_jpeg_on_new_revision() {
    use std::sync::Arc;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("parts.json");
    let store = ManufacturerLibraryFile::new(&path);
    let mut c = ManufacturerLibrary::default();
    c.publish(fixture::part()).unwrap();
    let version = store.save_if_unchanged(&c, None).unwrap();
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .contains("\"schema_version\": 1")
    );
    let jpeg =
        import_picture(include_bytes!("../../../apps/desktop/tests/fixtures/picture.jpg").to_vec())
            .unwrap();
    let mut content = fixture::part().content().clone();
    content.reference.revision = ManufacturerPartRevisionId::new(2).unwrap();
    let pin = content.reference;
    c.publish_with_details(
        Arc::new(ManufacturerPart::new(content).unwrap()),
        ManufacturerLibraryDetails {
            series: "New series".into(),
            picture: Some(jpeg.clone()),
            record: Default::default(),
        },
    )
    .unwrap();
    store.save_if_unchanged(&c, Some(&version)).unwrap();
    let reopened = store.load_snapshot().unwrap().catalog;
    assert_eq!(reopened.part(fixture::reference()), Some(&fixture::part()));
    assert_eq!(
        reopened.details(fixture::reference()),
        Some(&ManufacturerLibraryDetails::default())
    );
    assert_eq!(
        reopened
            .details(pin)
            .unwrap()
            .picture
            .as_ref()
            .unwrap()
            .bytes(),
        jpeg.bytes()
    );
}

#[test]
fn structured_catalogue_records_roundtrip_without_reinterpreting_connections_or_links() {
    let record = ManufacturerCatalogueRecord {
        model: "Example model".into(),
        internal_part_number: "000123".into(),
        internal_details: "Internal purchasing notes".into(),
        datasheets: vec![ManufacturerResource {
            label: "Datasheet".into(),
            location: "https://example.invalid/part.pdf".into(),
        }],
        suppliers: vec![ManufacturerSupplier {
            name: "Example supplier".into(),
            part_number: "000456".into(),
            location: "https://example.invalid/order".into(),
            details: "Pack of 2".into(),
        }],
        connections: Some(vec![ManufacturerConnection {
            id: ManufacturerConnectionId::new(1).unwrap(),
            reference: "1".into(),
            details: "24V".into(),
        }]),
        links: vec![
            ManufacturerAssetLink {
                kind: ManufacturerAssetKind::Drawing2d,
                label: "Fixed outline".into(),
                location: "cad/outline.dxf".into(),
            },
            ManufacturerAssetLink {
                kind: ManufacturerAssetKind::Model3d,
                label: "Body".into(),
                location: "models/body.step".into(),
            },
        ],
        default_symbol: Some(ManufacturerDefaultSymbol {
            symbol: SymbolRef {
                definition: SymbolDefinitionId::new(1).unwrap(),
                revision: SymbolRevisionId::new(2).unwrap(),
            },
            label: "Example symbol".into(),
        }),
    };
    let mut c = ManufacturerLibrary::default();
    c.publish_with_details(
        fixture::part(),
        ManufacturerLibraryDetails {
            record: record.clone(),
            ..Default::default()
        },
    )
    .unwrap();
    let encoded = encode_manufacturer_library(&c).unwrap();
    let original: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    assert_eq!(original["schema_version"], 3);
    assert_eq!(decode_manufacturer_library(&encoded).unwrap(), c);
    assert_eq!(c.part(fixture::reference()).unwrap(), &fixture::part());
    for version in [1, 2] {
        let mut bad = original.clone();
        bad["schema_version"] = version.into();
        assert!(decode_manufacturer_library(&bad.to_string()).is_err());
    }
    let mut bad = original.clone();
    bad["details"][0]["record"]["links"][0]["kind"] = "unknown".into();
    assert!(decode_manufacturer_library(&bad.to_string()).is_err());
    let mut bad = record.clone();
    let duplicate = bad.connections.as_ref().unwrap()[0].clone();
    bad.connections.as_mut().unwrap().push(duplicate);
    assert!(bad.validate().is_err());
    let mut bad = record.clone();
    bad.links[0].location = "javascript:alert(1)".into();
    assert!(bad.validate().is_err());
    let known_zero = ManufacturerCatalogueRecord {
        connections: Some(vec![]),
        ..Default::default()
    };
    assert_ne!(known_zero, ManufacturerCatalogueRecord::default());
}
