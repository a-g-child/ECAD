//! Generic cable catalogue invariants and durable storage regressions.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use std::{fs, sync::Arc};
const PNG: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAACklEQVR4nGMAAQAABQABDQottAAAAABJRU5ErkJggg==";
fn catalog() -> CableLibrary {
    let mut c = CableLibrary::default();
    let pin = CableRef {
        definition: CableDefinitionId::new(1).unwrap(),
        revision: CableRevisionId::new(2).unwrap(),
    };
    let s = CableSpecification {
        name: "Data cable".into(),
        cores: 8,
        layers: vec![],
        core_layout: Default::default(),
        manufacturer: "Example".into(),
        part_number: "CAT6".into(),
        reference: "Datasheet A".into(),
        attributes: Default::default(),
        groups: vec![],
        properties: vec![CableProperty {
            label: "Jacket material".into(),
            value: "PUR".into(),
        }],
        photos: vec![CablePhoto {
            asset: picture_from_base64(PNG).unwrap(),
            caption: "Cross section".into(),
        }],
    };
    c.publish(Arc::new(CableRevision::new(pin, s).unwrap()))
        .unwrap();
    c.set_recommended(pin.definition, Some(pin)).unwrap();
    c
}
#[test]
fn strict_portable_library_roundtrips_photos_named_properties_and_history() {
    let c = catalog();
    let text = encode_cable_library(&c).unwrap();
    assert_eq!(decode_cable_library(&text).unwrap(), c);
    assert_eq!(
        encode_cable_library(&decode_cable_library(&text).unwrap()).unwrap(),
        text
    );
    let mut data: serde_json::Value = serde_json::from_str(&text).unwrap();
    data["schema_version"] = 7.into();
    assert!(decode_cable_library(&data.to_string()).is_err());
    let mut data: serde_json::Value = serde_json::from_str(&text).unwrap();
    data["revisions"][0]["cores"] = "0".into();
    assert!(decode_cable_library(&data.to_string()).is_err());
    let mut data: serde_json::Value = serde_json::from_str(&text).unwrap();
    data["revisions"][0]["unknown"] = true.into();
    assert!(decode_cable_library(&data.to_string()).is_err());
    let mut data: serde_json::Value = serde_json::from_str(&text).unwrap();
    let duplicate = data["revisions"][0].clone();
    data["revisions"].as_array_mut().unwrap().push(duplicate);
    assert!(decode_cable_library(&data.to_string()).is_err());
    let mut data: serde_json::Value = serde_json::from_str(&text).unwrap();
    data["assets"]
        .as_object_mut()
        .unwrap()
        .values_mut()
        .for_each(|v| *v = "invalid".into());
    assert!(decode_cable_library(&data.to_string()).is_err());
}
#[test]
fn versioned_writes_preserve_history_failed_publisher_state_and_retained_locks() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cables.json");
    let store = CableLibraryFile::new(&path);
    let mut p = CablePublisher::new(store.clone());
    p.update(catalog()).unwrap();
    let before = p.catalog().clone();
    let bytes = fs::read(&path).unwrap();
    assert!(p.update(CableLibrary::default()).is_err());
    assert_eq!(p.catalog(), &before);
    assert_eq!(fs::read(&path).unwrap(), bytes);
    let mut other = CablePublisher::open(store.clone()).unwrap();
    let mut changed = other.catalog().clone();
    changed
        .set_category(CableCategory {
            id: CableCategoryId::new(4).unwrap(),
            parent: None,
            name: "Power".into(),
        })
        .unwrap();
    other.update(changed).unwrap();
    assert!(matches!(
        p.update(before.clone()),
        Err(CableLibraryFileError::ExternalChange(_))
    ));
    assert_eq!(p.catalog(), &before);
    p.reload().unwrap();
    let lock = store.lock_path().unwrap();
    fs::write(&lock, b"retained writer").unwrap();
    assert!(matches!(
        p.update(p.catalog().clone()),
        Err(CableLibraryFileError::Busy(_))
    ));
    assert_eq!(fs::read(&lock).unwrap(), b"retained writer");
}

#[test]
fn legacy_routine_saves_collapse_on_write_and_keep_recommended_identity() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cables.json");
    let mut data: serde_json::Value =
        serde_json::from_str(&encode_cable_library(&catalog()).unwrap()).unwrap();
    data["schema_version"] = 3.into();
    let original = data["revisions"][0].clone();
    let mut rows = Vec::new();
    for (sequence, number) in [(1, 1), (2, 1), (3, 2), (4, 2)] {
        let mut row = original.clone();
        row["revision"] = CableRevisionId::new(sequence).unwrap().to_string().into();
        row["number"] = u32::try_from(sequence).unwrap().into();
        row["authored_revision"] = number.into();
        row["name"] = format!("Save {sequence}").into();
        rows.push(row);
    }
    data["definitions"][0]["recommended"] = rows[2]["revision"].clone();
    data["revisions"] = rows.into();
    let bytes = serde_json::to_vec(&data).unwrap();
    fs::write(&path, &bytes).unwrap();
    let mut publisher = CablePublisher::open(CableLibraryFile::new(&path)).unwrap();
    let names: Vec<_> = publisher
        .catalog()
        .revisions()
        .map(|r| r.specification().name.as_str())
        .collect();
    assert_eq!(names, ["Save 2", "Save 3"]);
    assert_eq!(fs::read(&path).unwrap(), bytes);
    publisher.update(publisher.catalog().clone()).unwrap();
    let compact: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(compact["revisions"].as_array().unwrap().len(), 2);
    assert_eq!(
        compact["definitions"][0]["recommended"],
        data["definitions"][0]["recommended"]
    );
    assert_eq!(
        decode_cable_library(&compact.to_string()).unwrap(),
        *publisher.catalog()
    );
    data["revisions"][0]["cores"] = "0".into();
    assert!(decode_cable_library(&data.to_string()).is_err());
}

#[test]
fn nested_triaxial_screens_retain_distinct_endpoints_and_reject_cycles() {
    let mut data: serde_json::Value =
        serde_json::from_str(&encode_cable_library(&catalog()).unwrap()).unwrap();
    data["schema_version"] = 5.into();
    let row = &mut data["revisions"][0];
    row["cores"] = "1".into();
    let mut parent = None;
    let mut layers = Vec::new();
    for (id, kind) in [
        ("outer", "screen"),
        ("ins", "insulation"),
        ("inner", "screen"),
        ("d", "dielectric"),
        ("centre", "conductor"),
    ] {
        layers.push(serde_json::json!({"id":id,"parent":parent,"kind":kind,"name":id,"slot":(kind=="conductor").then_some(1),"fields":{}}));
        parent = Some(id);
    }
    row["layers"] = layers.into();
    let cable = decode_cable_library(&data.to_string()).unwrap();
    let spec = cable.revisions().next().unwrap().specification();
    let terminations: Vec<_> = spec
        .layers
        .iter()
        .filter_map(CableLayer::termination)
        .collect();
    assert_eq!(terminations, ["outer", "inner", "centre"]);
    assert_eq!(
        decode_cable_library(&encode_cable_library(&cable).unwrap()).unwrap(),
        cable
    );
    data["revisions"][0]["layers"][0]["parent"] = "inner".into();
    assert!(decode_cable_library(&data.to_string()).is_err());
}

#[test]
fn optical_slots_survive_catalogue_roundtrip_and_skip_electrical_placement() {
    let mut data: serde_json::Value =
        serde_json::from_str(&encode_cable_library(&catalog()).unwrap()).unwrap();
    data["schema_version"] = 6.into();
    let row = &mut data["revisions"][0];
    row["cores"] = "3".into();
    row["layers"] = serde_json::Value::Array(["core", "fibre", "core"].iter().enumerate().map(|(i,k)| serde_json::json!({"id":format!("c{i}"),"parent":null,"kind":k,"name":k,"slot":i+1,"fields":{}})).collect());
    let catalog = decode_cable_library(&data.to_string()).unwrap();
    let spec = catalog.revisions().next().unwrap().specification();
    assert_eq!(spec.electrical_slots().collect::<Vec<_>>(), [1, 3]);
    assert_eq!(spec.layers[1].termination(), None);
    assert_eq!(
        decode_cable_library(&encode_cable_library(&catalog).unwrap()).unwrap(),
        catalog
    );
    data["schema_version"] = 5.into();
    assert!(decode_cable_library(&data.to_string()).is_err());
}
