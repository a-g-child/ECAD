//! Cross-project manufacturer publication and exact undoable import through registered operations.
use ecad_adapters::*;
use ecad_app::ProjectStore;
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};
#[allow(dead_code)]
#[path = "../../ecad-adapters/tests/support/manufacturer_part_fixture.rs"]
mod fixture;
fn call(b: &mut DesktopBridge, v: Value) -> Result<Value, ecad_bridge::BridgeError> {
    b.handle(serde_json::from_value::<Request>(v).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn action(b: &mut DesktopBridge, id: &str) -> Value {
    let s = snap(b);
    call(b,json!({"type":"action","action":id,"context":{"revision":s["revision"],"selection":[],"focus":"workspace"},"input":s["next_input"]})).unwrap()
}
fn query(b: &mut DesktopBridge) -> Value {
    call(
        b,
        json!({"type":"manufacturer_library","request":{"operation":"query"}}),
    )
    .unwrap()["manufacturer_library"]
        .clone()
}
fn mutate(
    b: &mut DesktopBridge,
    token: &Value,
    op: &str,
    values: Value,
) -> Result<Value, ecad_bridge::BridgeError> {
    let s = snap(b);
    call(
        b,
        json!({"type":"manufacturer_library","request":{"operation":"mutate","context":{"revision":s["revision"],"selection":[],"focus":"workspace"},"action":format!("library.manufacturer_parts.{op}"),"expected":token,"values":values,"input":s["next_input"]}}),
    )
}
fn setup() -> (tempfile::TempDir, DesktopBridge) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("project.json");
    JsonFile::new(&path).save(&fixture::project()).unwrap();
    let mut b = DesktopBridge::from_path(&path).unwrap();
    b.configure_manufacturer_store(dir.path().join("parts.json"))
        .unwrap();
    (dir, b)
}
fn part() -> Value {
    json!({"key":"00000000000000000000000000000001:00000000000000000000000000000001","manufacturer":"Fictional maker","order_code":"001-TEST","description":"Fixture","source":"Local declaration","kind":"device","interface":null,"terminals":[{"id":"00000000000000000000000000000001","designation":"01","roles":["signal"],"max_voltage_mv":"18446744073709551615","max_current_ma":null}]})
}
#[test]
fn reusable_manufacturer_publication_import_undo_and_offline_reopen() {
    let (dir, mut b) = setup();
    let before = snap(&b);
    let row = query(&mut b);
    let published = mutate(
        &mut b,
        &row["token"],
        "publish",
        json!({"kind":"publish","part":part(),"base":null}),
    )
    .unwrap()["manufacturer_library"]
        .clone();
    assert_eq!(snap(&b)["revision"], before["revision"]);
    assert!(!b.is_dirty());
    let key = published["parts"][0]["key"].clone();
    mutate(
        &mut b,
        &published["token"],
        "import",
        json!({"kind":"selected","key":key}),
    )
    .unwrap();
    assert_ne!(snap(&b)["revision"], before["revision"]);
    action(&mut b, "document.save");
    let path = dir.path().join("project.json");
    let saved = JsonFile::new(&path).load().unwrap();
    assert_eq!(saved.manufacturer_parts().len(), 1);
    assert_eq!(saved.devices().count(), 2);
    assert_eq!(saved.device_part_states().len(), 0);
    action(&mut b, "document.undo");
    action(&mut b, "document.save");
    assert_eq!(
        JsonFile::new(&path)
            .load()
            .unwrap()
            .manufacturer_parts()
            .len(),
        0
    );
    assert_eq!(query(&mut b)["parts"], published["parts"]);
    action(&mut b, "document.redo");
    action(&mut b, "document.save");
    let mut copied = DesktopBridge::from_path(&path).unwrap();
    copied
        .configure_manufacturer_store(dir.path().join("copied-parts.json"))
        .unwrap();
    let project_row = query(&mut copied);
    let copied_row = mutate(
        &mut copied,
        &project_row["token"],
        "publish",
        json!({"kind":"publish_existing","key":key}),
    )
    .unwrap();
    assert_eq!(
        copied_row["manufacturer_library"]["parts"],
        published["parts"]
    );
    std::fs::remove_file(dir.path().join("parts.json")).unwrap();
    let mut reopened = DesktopBridge::from_path(&path).unwrap();
    let review = action(&mut reopened, "project.manufacturer_parts.edit");
    assert_eq!(
        review["manufacturer_parts"]["parts"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}
#[test]
fn reusable_manufacturer_library_is_shared_and_conflicts_preserve_observation() {
    let (dir, mut b) = setup();
    let row = query(&mut b);
    let published = mutate(
        &mut b,
        &row["token"],
        "publish",
        json!({"kind":"publish","part":part(),"base":null}),
    )
    .unwrap()["manufacturer_library"]
        .clone();
    let other_path = dir.path().join("other.json");
    JsonFile::new(&other_path)
        .save(&fixture::project())
        .unwrap();
    let mut other = DesktopBridge::from_path(&other_path).unwrap();
    other
        .configure_manufacturer_store(dir.path().join("parts.json"))
        .unwrap();
    assert_eq!(query(&mut other)["parts"], published["parts"]);
    let before = query(&mut b);
    let other_row = query(&mut other);
    mutate(
        &mut other,
        &other_row["token"],
        "publish",
        json!({"kind":"publish","part":part(),"base":published["parts"][0]["key"]}),
    )
    .unwrap();
    assert!(
        mutate(
            &mut b,
            &before["token"],
            "publish",
            json!({"kind":"publish","part":part(),"base":null})
        )
        .is_err()
    );
    assert_eq!(query(&mut b)["parts"], before["parts"]);
    let reload = mutate(&mut b, &before["token"], "reload", json!({"kind":"empty"})).unwrap();
    assert_eq!(
        reload["manufacturer_library"]["parts"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}
#[test]
fn manufacturer_pending_fields_guard_lifecycle_and_recover_after_reload() {
    let (_dir, mut b) = setup();
    let row = query(&mut b);
    let s = snap(&b);
    let key = b.revision_key();
    call(&mut b,json!({"type":"manufacturer_library","request":{"operation":"pending","pending":true,"expected":row["token"],"input":s["next_input"]}})).unwrap();
    assert!(b.is_dirty());
    assert_ne!(b.revision_key(), key);
    assert_eq!(
        serde_json::to_value(b.snapshot()).unwrap()["manufacturer_library"]["pending"],
        true
    );
    assert!(mutate(&mut b, &row["token"], "reload", json!({"kind":"empty"})).is_err());
    let s = snap(&b);
    call(&mut b,json!({"type":"manufacturer_library","request":{"operation":"pending","pending":false,"expected":row["token"],"input":s["next_input"]}})).unwrap();
    assert!(!b.is_dirty());
}

#[test]
fn conflicting_manufacturer_import_preserves_project_and_uses_readable_error() {
    use ecad_app::VersionedManufacturerLibraryStore;
    use ecad_domain::{ManufacturerLibrary, ManufacturerPart};
    use std::sync::Arc;
    let (dir, _) = setup();
    let path = dir.path().join("project.json");
    let mut project = fixture::project();
    project.insert_manufacturer_part(fixture::part()).unwrap();
    JsonFile::new(&path).save(&project).unwrap();
    let mut content = fixture::part().content().clone();
    content.order_code = "CONFLICTING".into();
    let mut catalogue = ManufacturerLibrary::default();
    catalogue
        .publish(Arc::new(ManufacturerPart::new(content).unwrap()))
        .unwrap();
    ManufacturerLibraryFile::new(dir.path().join("parts.json"))
        .save_if_unchanged(&catalogue, None)
        .unwrap();
    let mut b = DesktopBridge::from_path(&path).unwrap();
    b.configure_manufacturer_store(dir.path().join("parts.json"))
        .unwrap();
    let row = query(&mut b);
    let before = snap(&b);
    let failure = mutate(
        &mut b,
        &row["token"],
        "import",
        json!({"kind":"selected","key":row["parts"][0]["key"]}),
    )
    .unwrap_err();
    assert!(failure.message.contains("Publish a new revision"));
    assert!(
        !failure
            .message
            .contains(&fixture::reference().definition.to_string())
    );
    assert_eq!(snap(&b)["revision"], before["revision"]);
    assert_eq!(JsonFile::new(path).load().unwrap(), project);
}

#[test]
fn manufacturer_series_and_reference_pictures_survive_publication_reload_and_revision() {
    let (dir, mut b) = setup();
    let png =
        import_picture(include_bytes!("../../../apps/desktop/tests/fixtures/picture.png").to_vec())
            .unwrap();
    let picture = json!({"data":picture_base64(&png),"mime":"image/png"});
    let details = json!({"series":"Reference series","picture":picture});
    let row = query(&mut b);
    let before = snap(&b);
    let first = mutate(
        &mut b,
        &row["token"],
        "publish",
        json!({"kind":"publish","base":null,"part":part(),"details":details}),
    )
    .unwrap()["manufacturer_library"]
        .clone();
    let pin = first["parts"][0]["key"].as_str().unwrap();
    assert_eq!(first["details"][pin]["series"], details["series"]);
    assert_eq!(first["details"][pin]["picture"], details["picture"]);
    assert_eq!(snap(&b)["revision"], before["revision"]);
    let second = mutate(&mut b,&first["token"],"publish",json!({"kind":"publish","base":pin,"part":part(),"details":{"series":"Other series","picture":null}})).unwrap()["manufacturer_library"].clone();
    assert_eq!(second["details"][pin]["series"], details["series"]);
    assert_eq!(second["details"][pin]["picture"], details["picture"]);
    let mut reopened = DesktopBridge::from_path(&dir.path().join("project.json")).unwrap();
    reopened
        .configure_manufacturer_store(dir.path().join("parts.json"))
        .unwrap();
    assert_eq!(query(&mut reopened)["details"], second["details"]);
    assert!(mutate(&mut b,&second["token"],"publish",json!({"kind":"publish","base":null,"part":part(),"details":{"series":"Invalid","picture":{"data":"broken","mime":"image/png"}}})).is_err());
    assert_eq!(query(&mut b)["details"], second["details"]);
    let s = snap(&b);
    call(&mut b,json!({"type":"manufacturer_library","request":{"operation":"pending","pending":true,"expected":second["token"],"input":s["next_input"]}})).unwrap();
    let imported = call(
        &mut b,
        json!({"type":"import_picture","data":picture_base64(&png)}),
    )
    .unwrap();
    assert_eq!(
        imported["imported_picture"]["picture"]["data"],
        picture["data"]
    );
}

#[test]
fn structured_catalogue_information_preserves_project_and_exact_default_symbol() {
    let (dir, mut b) = setup();
    let row = query(&mut b);
    let before = snap(&b);
    let record = json!({"model":"Model X","internal_part_number":"000123","internal_details":"Internal record","datasheets":[{"label":"Datasheet","location":"https://example.invalid/data.pdf"}],"suppliers":[{"name":"Supplier","part_number":"000456","location":"https://example.invalid/order","details":"Supplier notes"}],"connections":[{"id":format!("{:032x}",1),"reference":"1","details":"24V"}],"links":[{"kind":"drawing_2d","label":"Constant outline","location":"cad/outline.dxf"},{"kind":"model_3d","label":"Body","location":"models/body.step"}],"default_symbol":{"definition":format!("{:032x}",1),"revision":format!("{:032x}",2),"label":"Default symbol"}});
    let published=mutate(&mut b,&row["token"],"publish",json!({"kind":"publish","part":part(),"base":null,"details":{"series":"Series A","picture":null,"record":record}})).unwrap()["manufacturer_library"].clone();
    let pin = published["parts"][0]["key"].as_str().unwrap();
    assert_eq!(published["details"][pin]["record"], record);
    assert_eq!(snap(&b)["revision"], before["revision"]);
    let mut other = DesktopBridge::from_path(&dir.path().join("project.json")).unwrap();
    other
        .configure_manufacturer_store(dir.path().join("parts.json"))
        .unwrap();
    assert_eq!(query(&mut other)["details"], published["details"]);
    let mut invalid = record.clone();
    invalid["connections"][0]["id"] = "not an identity".into();
    assert!(mutate(&mut b,&published["token"],"publish",json!({"kind":"publish","part":part(),"base":null,"details":{"series":"Series B","picture":null,"record":invalid}})).is_err());
    assert_eq!(query(&mut b)["details"], published["details"]);
}

#[test]
fn captured_catalogue_assignment_bundles_exact_source_and_mapping_in_one_undo() {
    use ecad_app::VersionedManufacturerLibraryStore;
    use ecad_domain::ManufacturerLibrary;
    let (dir, mut b) = setup();
    let mut catalogue = ManufacturerLibrary::default();
    catalogue.publish(fixture::part()).unwrap();
    ManufacturerLibraryFile::new(dir.path().join("parts.json"))
        .save_if_unchanged(&catalogue, None)
        .unwrap();
    let review = action(&mut b, "project.manufacturer_parts.edit")["manufacturer_parts"].clone();
    let key = format!(
        "{}:{}",
        fixture::reference().definition,
        fixture::reference().revision
    );
    assert!(
        review["catalogue_parts"]
            .as_array()
            .unwrap()
            .contains(&json!(key))
    );
    let state = json!({"requirements":{"kind":"connector","interface":review["parts"][0]["interface"],"terminals":(1..=2).map(|n|json!({"terminal":fixture::terminal(n).to_string(),"role":"signal","voltage_mv":"24000","current_ma":"1000"})).collect::<Vec<_>>()},"assignment":{"part":key,"terminals":[[fixture::contact(101).to_string(),fixture::terminal(2).to_string()],[fixture::contact(102).to_string(),fixture::terminal(1).to_string()],[fixture::contact(103).to_string(),null]],"allow_unverified":false}});
    let preview=call(&mut b,json!({"type":"manufacturer_parts","request":{"operation":"preview","review":review["review"],"edit":{"device":fixture::device().to_string(),"source":null,"state":state}}})).unwrap()["manufacturer_parts"].clone();
    assert!(preview["token"].is_string(), "{preview}");
    // Applying a closed proposal uses the captured body even if the external catalogue disappears.
    std::fs::remove_file(dir.path().join("parts.json")).unwrap();
    let input = snap(&b)["next_input"].clone();
    call(&mut b,json!({"type":"manufacturer_parts","request":{"operation":"commit","token":preview["token"],"input":input}})).unwrap();
    action(&mut b, "document.save");
    let saved = JsonFile::new(dir.path().join("project.json"))
        .load()
        .unwrap();
    assert_eq!(
        saved.manufacturer_part(fixture::reference()),
        Some(&fixture::part())
    );
    assert_eq!(
        saved.device_part_state(fixture::device()),
        Some(&fixture::state())
    );
    action(&mut b, "document.undo");
    action(&mut b, "document.save");
    let undone = JsonFile::new(dir.path().join("project.json"))
        .load()
        .unwrap();
    assert_eq!(undone.manufacturer_parts().len(), 0);
    assert_eq!(undone.device_part_states().len(), 0);
    assert_eq!(query(&mut b)["parts"].as_array().unwrap().len(), 1);
}
