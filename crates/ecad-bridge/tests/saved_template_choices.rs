//! Saved chooser captures are read-only; selected bodies and assignments commit together.
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};
const LIBRARY: &str =
    include_str!("../../ecad-adapters/tests/fixtures/authoring-saved-templates-v1.json");
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn ctx(b: &DesktopBridge) -> Value {
    json!({"revision":snap(b)["revision"],"view":null,"sheet":null,"selection":[],"focus":"workspace"})
}
fn call(b: &mut DesktopBridge, mut v: Value) -> Result<Value, ecad_bridge::BridgeError> {
    if matches!(
        v["type"].as_str(),
        Some("action" | "update_metadata" | "commit_sheet")
    ) {
        v["input"] = snap(b)["next_input"].clone();
    }
    b.handle(serde_json::from_value::<Request>(v).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(b: &mut DesktopBridge, id: &str) -> Value {
    let c = ctx(b);
    call(b, json!({"type":"action","action":id,"context":c})).unwrap()
}
fn choices(b: &mut DesktopBridge) -> Value {
    let c = ctx(b);
    call(b, json!({"type":"saved_templates","context":c})).unwrap()["project_templates"].clone()
}
fn library_choice(c: &Value) -> Value {
    c["saved"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["source"] == "Library")
        .unwrap()
        .clone()
}
fn setup() -> (tempfile::TempDir, std::path::PathBuf, DesktopBridge) {
    let dir = tempfile::tempdir().unwrap();
    let library = dir.path().join("templates.json");
    std::fs::write(&library, LIBRARY).unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_template_store(&library).unwrap();
    (dir, library, b)
}
fn preview(b: &mut DesktopBridge, c: &Value, choice: &Value) -> Value {
    let mut sheet = snap(b)["sheets"][0].clone();
    sheet["template"] = choice["key"].clone();
    sheet["inherited_variant"] = Value::Null;
    for key in ["width", "height", "left", "right", "top", "bottom"] {
        sheet[key] = choice[key].clone();
    }
    let context = ctx(b);
    call(b,json!({"type":"preview_sheet","context":context,"template_catalog":c["token"],"sheet":sheet,"create":false})).unwrap()["sheet_preview"].clone()
}
#[test]
fn saved_choices_expose_recorded_publication_labels_and_group_variants_by_family() {
    let (_dir, path, mut bridge) = setup();
    let old = choices(&mut bridge);
    assert!(library_choice(&old)["publication_number"].is_null());
    let mut file: Value = serde_json::from_str(LIBRARY).unwrap();
    file["schema_version"] = json!(2);
    let revision = &file["revisions"][0];
    let definition = revision["definition"].clone();
    file["publication_order"] = json!([{"definition":definition,"revision":revision["revision"]}]);
    std::fs::write(path, file.to_string()).unwrap();
    let catalog = choices(&mut bridge);
    let rows: Vec<_> = catalog["saved"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["definition"] == definition && !r["publication_number"].is_null())
        .collect();
    assert!(!rows.is_empty());
    assert!(
        rows.iter()
            .all(|r| r["family"] == rows[0]["family"] && r["publication_number"] == "1")
    );
}
#[test]
fn reassignment_uses_captured_saved_body_and_exact_undo_without_opening_a_draft() {
    let (dir, library, mut b) = setup();
    b.save_as(&dir.path().join("project.json")).unwrap();
    let before = snap(&b);
    let catalog = choices(&mut b);
    let choice = library_choice(&catalog);
    assert_eq!(snap(&b)["revision"], before["revision"]);
    assert_eq!(snap(&b)["dirty"], before["dirty"]);
    assert!(snap(&b)["template_tab"].is_null());
    assert!(choice["preview"]["tables"].is_array());
    assert!(
        choice["definition"].is_string()
            && choice["revision"].is_string()
            && choice["variant"].is_string()
    );
    // Even before Preview, a disappearing source cannot replace the displayed immutable body.
    std::fs::remove_file(&library).unwrap();
    let p = preview(&mut b, &catalog, &choice);
    assert_eq!(snap(&b)["template_choices"], before["template_choices"]);
    call(&mut b, json!({"type":"cancel_sheet"})).unwrap();
    assert!(call(&mut b, json!({"type":"commit_sheet","token":p["token"]})).is_err());
    let p = preview(&mut b, &catalog, &choice);
    call(&mut b, json!({"type":"commit_sheet","token":p["token"]})).unwrap();
    let after = snap(&b);
    assert_eq!(after["scene"], before["scene"]);
    for key in [
        "id",
        "number",
        "title",
        "view",
        "paper_x",
        "paper_y",
        "source_x",
        "source_y",
        "numerator",
        "denominator",
    ] {
        assert_eq!(after["sheets"][0][key], before["sheets"][0][key]);
    }
    assert_eq!(after["sheets"][0]["template"], choice["key"]);
    for i in 1..before["sheets"].as_array().unwrap().len() {
        assert_eq!(after["sheets"][i], before["sheets"][i]);
    }
    action(&mut b, "document.undo");
    assert_eq!(snap(&b)["sheets"], before["sheets"]);
    assert_eq!(snap(&b)["template_choices"], before["template_choices"]);
    action(&mut b, "document.redo");
    action(&mut b, "document.save");
    let reopened = DesktopBridge::from_path(&dir.path().join("project.json")).unwrap();
    assert_eq!(snap(&reopened)["sheets"], after["sheets"]);
    assert_eq!(snap(&reopened)["scene"], before["scene"]);
}
#[test]
fn default_imports_metadata_and_future_choices_are_one_edit_while_existing_sheets_keep_their_pins()
{
    let (_dir, library, mut b) = setup();
    let before = snap(&b);
    let catalog = action(&mut b, "document.metadata.edit")["project_templates"].clone();
    let choice = library_choice(&catalog);
    let mut defaults = catalog["defaults"].clone();
    defaults["cover"] = choice["key"].clone();
    let c = ctx(&b);
    assert!(call(&mut b,json!({"type":"update_metadata","context":c,"template_catalog":catalog["token"],"template_defaults":defaults,"values":{"unknown":"Must fail"}})).is_err());
    assert_eq!(snap(&b)["revision"], before["revision"]);
    assert_eq!(snap(&b)["template_choices"], before["template_choices"]);
    std::fs::remove_file(&library).unwrap();
    let c = ctx(&b);
    call(&mut b,json!({"type":"update_metadata","context":c,"template_catalog":catalog["token"],"template_defaults":defaults,"values":{"company.name":"Chosen company"}})).unwrap();
    let after = snap(&b);
    assert_eq!(after["sheets"], before["sheets"]);
    assert_eq!(after["scene"], before["scene"]);
    let c = ctx(&b);
    let draft = call(
        &mut b,
        json!({"type":"new_sheet","context":c,"kind":"cover"}),
    )
    .unwrap();
    assert_eq!(draft["sheet_draft"]["template"], choice["key"]);
    action(&mut b, "document.undo");
    assert_eq!(snap(&b)["template_choices"], before["template_choices"]);
    action(&mut b, "document.redo");
    assert_eq!(snap(&b)["template_choices"], after["template_choices"]);
}
#[test]
fn superseded_and_stale_catalogs_reject_without_import_and_broken_libraries_leave_project_copies_visible()
 {
    let (_dir, library, mut b) = setup();
    let before = snap(&b);
    let first = choices(&mut b);
    let choice = library_choice(&first);
    let second = choices(&mut b);
    let mut sheet = before["sheets"][0].clone();
    sheet["template"] = choice["key"].clone();
    sheet["inherited_variant"] = Value::Null;
    for key in ["width", "height", "left", "right", "top", "bottom"] {
        sheet[key] = choice[key].clone();
    }
    let c = ctx(&b);
    assert_eq!(call(&mut b,json!({"type":"preview_sheet","context":c,"template_catalog":first["token"],"sheet":sheet,"create":false})).unwrap_err().code,"stale");
    let c = ctx(&b);
    call(
        &mut b,
        json!({"type":"update_metadata","context":c,"values":{"project.title":"New revision"}}),
    )
    .unwrap();
    let changed = snap(&b);
    let c = ctx(&b);
    assert_eq!(call(&mut b,json!({"type":"preview_sheet","context":c,"template_catalog":second["token"],"sheet":sheet,"create":false})).unwrap_err().code,"stale");
    assert_eq!(snap(&b)["template_choices"], before["template_choices"]);
    assert_eq!(snap(&b)["revision"], changed["revision"]);
    std::fs::write(&library, "broken").unwrap();
    let offline = choices(&mut b);
    assert!(
        offline["library_error"]
            .as_str()
            .unwrap()
            .contains("unavailable")
    );
    assert!(
        offline["saved"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["source"] == "Project")
    );
    assert_eq!(snap(&b)["revision"], changed["revision"]);
}

#[test]
fn conflicting_external_bodies_do_not_replace_project_copies_or_import_unrelated_revisions() {
    let (_dir, library, mut b) = setup();
    let catalog = choices(&mut b);
    let choice = library_choice(&catalog);
    let p = preview(&mut b, &catalog, &choice);
    call(&mut b, json!({"type":"commit_sheet","token":p["token"]})).unwrap();
    let before = snap(&b);
    let mut external: Value = serde_json::from_str(LIBRARY).unwrap();
    for revision in external["revisions"].as_array_mut().unwrap() {
        for variant in revision["variants"].as_array_mut().unwrap() {
            variant["name"] = json!("Changed immutable content");
        }
    }
    let bytes = serde_json::to_vec(&external).unwrap();
    std::fs::write(&library, &bytes).unwrap();
    let catalog = choices(&mut b);
    assert!(
        catalog["library_error"]
            .as_str()
            .unwrap()
            .contains("conflicting immutable")
    );
    assert!(
        catalog["saved"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["source"] == "Project")
    );
    assert_eq!(snap(&b)["revision"], before["revision"]);
    assert_eq!(snap(&b)["template_choices"], before["template_choices"]);
    assert_eq!(std::fs::read(&library).unwrap(), bytes);
}
