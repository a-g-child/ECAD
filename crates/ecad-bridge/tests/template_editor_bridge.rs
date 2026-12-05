//! Independent template workspace targets, durable publication and explicit project import.
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};
fn snapshot(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn context(b: &DesktopBridge) -> Value {
    let s = snapshot(b);
    json!({"revision":s["revision"],"editor":s["template_editor"]["revision"],"selection":[],"view":null,"sheet":null,"focus":"canvas"})
}
fn call(b: &mut DesktopBridge, value: Value) -> Result<Value, ecad_bridge::BridgeError> {
    b.handle(serde_json::from_value::<Request>(value).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(b: &mut DesktopBridge, id: &str) -> Result<Value, ecad_bridge::BridgeError> {
    let r =
        json!({"type":"action","action":id,"context":context(b),"input":snapshot(b)["next_input"]});
    call(b, r)
}
fn proposal(b: &DesktopBridge) -> Value {
    let s = snapshot(b);
    let v = &s["template_editor"]["variants"][0];
    json!({"variant":v["id"],"name":v["name"],"paper":v["paper"],"content":v["content"],"cell":null})
}
fn apply(b: &mut DesktopBridge, value: Value) -> Result<Value, ecad_bridge::BridgeError> {
    let r = json!({"type":"template_operation","context":context(b),"action":"template.properties.apply","source":null,"values":value,"input":snapshot(b)["next_input"]});
    call(b, r)
}
#[test]
fn template_edit_save_and_project_import_have_separate_history_pins_and_native_dirty_guards() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    let library = dir.path().join("config").join("templates.json");
    b.configure_template_store(&library).unwrap();
    let project = dir.path().join("project.json");
    b.save_as(&project).unwrap();
    let before = snapshot(&b);
    assert!(
        before["actions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["id"] == "library.templates" && a["enabled"] == true)
    );
    action(&mut b, "library.templates").unwrap();
    let opened = snapshot(&b);
    assert!(!opened["template_editor"].is_null());
    assert_eq!(opened["revision"], before["revision"]);
    assert_eq!(opened["scene"], before["scene"]);
    assert!(!library.exists());
    assert!(!library.parent().unwrap().exists());
    assert!(!b.is_dirty());
    for (id, request) in [
        ("workspace.panes.explorer", "toggle_explorer"),
        ("workspace.panes.properties", "toggle_properties"),
    ] {
        assert_eq!(action(&mut b, id).unwrap()["request"], request);
        assert_eq!(snapshot(&b)["template_editor"], opened["template_editor"]);
        assert_eq!(snapshot(&b)["revision"], before["revision"]);
        assert!(!b.is_dirty());
    }
    let old = context(&b);
    let mut edited = proposal(&b);
    edited["name"] = "Edited\nTitle block".into();
    apply(&mut b, edited).unwrap();
    assert!(b.is_dirty());
    assert_eq!(snapshot(&b)["dirty"], false);
    assert_eq!(snapshot(&b)["sheets"], before["sheets"]);
    assert!(b.open(&project).is_err());
    assert!(b.save_as(&dir.path().join("wrong.json")).is_err());
    assert!(action(&mut b, "template.close").is_err());
    let stale = json!({"type":"action","context":old,"action":"document.save","input":snapshot(&b)["next_input"]});
    assert!(call(&mut b, stale).is_err());
    action(&mut b, "document.save").unwrap();
    assert!(library.exists());
    assert!(!b.is_dirty());
    let saved = snapshot(&b)["template_editor"]["published"].clone();
    action(&mut b, "document.undo").unwrap();
    assert!(b.is_dirty());
    assert_eq!(snapshot(&b)["revision"], before["revision"]);
    action(&mut b, "document.redo").unwrap();
    assert!(!b.is_dirty());
    assert_eq!(snapshot(&b)["template_editor"]["published"], saved);
    action(&mut b, "template.import").unwrap();
    let imported = snapshot(&b);
    assert_eq!(imported["dirty"], true);
    assert_eq!(imported["sheets"], before["sheets"]);
    assert_eq!(imported["sheet_frames"], before["sheet_frames"]);
    action(&mut b, "template.close").unwrap();
    assert!(snapshot(&b)["template_editor"].is_null());
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snapshot(&b)["dirty"], false);
    assert_eq!(snapshot(&b)["template_choices"], before["template_choices"]);
    assert!(library.exists());
}
#[test]
fn pending_invalid_properties_stale_epochs_and_project_requests_never_retarget_an_editor() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_template_store(dir.path().join("templates.json"))
        .unwrap();
    let project_context = context(&b);
    let pending = json!({"type":"template_pending","context":project_context,"input":snapshot(&b)["next_input"]});
    assert!(call(&mut b, pending).is_err());
    assert!(!b.is_dirty());
    action(&mut b, "library.templates").unwrap();
    let pending =
        json!({"type":"template_pending","context":context(&b),"input":snapshot(&b)["next_input"]});
    call(&mut b, pending.clone()).unwrap();
    assert!(b.is_dirty());
    assert!(call(&mut b, pending).is_err());
    assert!(action(&mut b, "template.close").is_err());
    let before = snapshot(&b);
    let mut bad = proposal(&b);
    bad["paper"][0] = "0".into();
    assert!(apply(&mut b, bad).is_err());
    assert_eq!(
        snapshot(&b)["template_editor"]["revision"],
        before["template_editor"]["revision"]
    );
    assert!(b.is_dirty());
    let old = context(&b);
    action(&mut b, "template.properties.revert").unwrap();
    assert!(!b.is_dirty());
    action(&mut b, "template.new").unwrap();
    assert!(b.is_dirty());
    let stale = json!({"type":"action","context":old,"action":"document.undo","input":snapshot(&b)["next_input"]});
    assert!(call(&mut b, stale).is_err());
    let stale = json!({"type":"action","context":project_context,"action":"document.undo","input":snapshot(&b)["next_input"]});
    assert!(call(&mut b, stale).is_err());
    let edit = json!({"type":"edit","context":context(&b),"property":"designation","value":"must not edit"});
    assert!(call(&mut b, edit).is_err());
    assert!(
        b.configure_template_store(dir.path().join("other.json"))
            .is_err()
    );
    action(&mut b, "template.discard").unwrap();
    assert!(!b.is_dirty());
}
#[test]
fn failed_publication_retains_unsaved_draft_and_saved_library_reopens_independently() {
    let dir = tempfile::tempdir().unwrap();
    let library = dir.path().join("templates.json");
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_template_store(&library).unwrap();
    action(&mut b, "library.templates").unwrap();
    let mut value = proposal(&b);
    value["name"] = "Saved name".into();
    apply(&mut b, value).unwrap();
    action(&mut b, "document.save").unwrap();
    let mut value = proposal(&b);
    value["name"] = "Unsaved next name".into();
    apply(&mut b, value).unwrap();
    let before = snapshot(&b)["template_editor"].clone();
    let bytes = std::fs::read(&library).unwrap();
    std::fs::write(&library, "external invalid replacement").unwrap();
    assert!(action(&mut b, "document.save").is_err());
    assert_eq!(snapshot(&b)["template_editor"], before);
    assert!(b.is_dirty());
    assert!(action(&mut b, "template.library.reload").is_err());
    assert_eq!(snapshot(&b)["template_editor"], before);
    std::fs::write(&library, bytes).unwrap();
    action(&mut b, "template.library.reload").unwrap();
    action(&mut b, "document.save").unwrap();
    action(&mut b, "template.discard").unwrap();
    assert!(action(&mut b, "library.templates").is_ok()); // The existing publisher retains its observed validated catalogue; no silent reload.
    assert!(
        snapshot(&b)["template_editor"]["catalog"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["label"] == "Saved name")
    );
}

#[test]
fn caption_and_content_range_styles_validate_atomically_and_undo_as_one_edit() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_template_store(dir.path().join("templates.json"))
        .unwrap();
    action(&mut b, "library.templates").unwrap();
    action(&mut b, "template.new").unwrap();
    let before = snapshot(&b)["template_editor"]["variants"][0].clone();
    let cells = before["tables"][0]["cells"].as_array().unwrap();
    let mut style = cells[0]["text_styles"].clone();
    style["caption"]["bold"] = json!(true);
    style["content"]["height"] = json!("3200");
    let mut edit = proposal(&b);
    edit["cell_styles"] = json!([
        {"id": cells[0]["id"], "styles": style},
        {"id": cells[1]["id"], "styles": style}
    ]);
    let mut invalid = edit.clone();
    invalid["cell_styles"][1]["styles"]["content"]["height"] = json!("0");
    assert!(apply(&mut b, invalid).is_err());
    assert_eq!(snapshot(&b)["template_editor"]["variants"][0], before);
    apply(&mut b, edit).unwrap();
    let changed = snapshot(&b)["template_editor"]["variants"][0].clone();
    for i in 0..2 {
        assert_eq!(
            changed["tables"][0]["cells"][i]["text_styles"]["caption"]["bold"],
            true
        );
        assert_eq!(
            changed["tables"][0]["cells"][i]["text_styles"]["content"]["height"],
            "3200"
        );
        assert_eq!(
            changed["tables"][0]["cells"][i]["contents"],
            before["tables"][0]["cells"][i]["contents"]
        );
    }
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snapshot(&b)["template_editor"]["variants"][0], before);
    action(&mut b, "document.redo").unwrap();
    assert_eq!(snapshot(&b)["template_editor"]["variants"][0], changed);
}

#[test]
fn new_sheet_selects_library_template_without_manual_import_and_commits_one_closed_edit() {
    let dir = tempfile::tempdir().unwrap();
    let library = dir.path().join("templates.json");
    let project = dir.path().join("project.json");
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_template_store(&library).unwrap();
    action(&mut b, "library.templates").unwrap();
    action(&mut b, "template.new").unwrap();
    let mut values = proposal(&b);
    values["name"] = "Saved sheet choice".into();
    apply(&mut b, values).unwrap();
    action(&mut b, "document.save").unwrap();
    action(&mut b, "template.close").unwrap();
    b.save_as(&project).unwrap();
    let before = snapshot(&b);
    let ctx = context(&b);
    let draft = call(
        &mut b,
        json!({"type":"new_sheet", "context":ctx, "kind":"schematic"}),
    );
    let draft = draft.unwrap();
    let choice = draft["sheet_templates"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| {
            row["label"]
                .as_str()
                .unwrap()
                .starts_with("Saved sheet choice")
        })
        .unwrap();
    assert!(
        !before["template_choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["key"] == choice["key"])
    );
    let mut sheet = draft["sheet_draft"].clone();
    sheet["template"] = choice["key"].clone();
    for key in ["width", "height", "left", "right", "top", "bottom"] {
        sheet[key] = choice[key].clone();
    }
    // Invalid proposals and cancellation must not import a library body.
    let mut invalid = sheet.clone();
    invalid["width"] = "0".into();
    let ctx = context(&b);
    assert!(
        call(
            &mut b,
            json!({"type":"preview_sheet", "context":ctx, "sheet":invalid, "create":true})
        )
        .is_err()
    );
    let ctx = context(&b);
    let preview = call(
        &mut b,
        json!({"type":"preview_sheet", "context":ctx, "sheet":sheet, "create":true}),
    )
    .unwrap();
    assert_eq!(snapshot(&b)["revision"], before["revision"]);
    assert_eq!(snapshot(&b)["template_choices"], before["template_choices"]);
    call(&mut b, json!({"type":"cancel_sheet"})).unwrap();
    assert_eq!(snapshot(&b)["sheets"], before["sheets"]);
    let input = snapshot(&b)["next_input"].clone();
    assert!(
        call(
            &mut b,
            json!({"type":"commit_sheet", "token":preview["sheet_preview"]["token"], "input":input})
        )
        .is_err()
    );
    let ctx = context(&b);
    let next = call(
        &mut b,
        json!({"type":"new_sheet", "context":ctx, "kind":"schematic"}),
    )
    .unwrap();
    sheet = next["sheet_draft"].clone();
    sheet["template"] = choice["key"].clone();
    for key in ["width", "height", "left", "right", "top", "bottom"] {
        sheet[key] = choice[key].clone();
    }
    let ctx = context(&b);
    let preview = call(
        &mut b,
        json!({"type":"preview_sheet", "context":ctx, "sheet":sheet, "create":true}),
    )
    .unwrap();
    // Commit uses the reviewed body even if the source library disappears.
    std::fs::remove_file(&library).unwrap();
    let input = snapshot(&b)["next_input"].clone();
    call(
        &mut b,
        json!({"type":"commit_sheet", "token":preview["sheet_preview"]["token"], "input":input}),
    )
    .unwrap();
    let after = snapshot(&b);
    assert_eq!(
        after["sheets"].as_array().unwrap().len(),
        before["sheets"].as_array().unwrap().len() + 1
    );
    assert!(
        after["template_choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["key"] == choice["key"])
    );
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snapshot(&b)["sheets"], before["sheets"]);
    assert_eq!(snapshot(&b)["views"], before["views"]);
    assert_eq!(snapshot(&b)["template_choices"], before["template_choices"]);
    action(&mut b, "document.redo").unwrap();
    action(&mut b, "document.save").unwrap();
    b.open(&project).unwrap();
    assert_eq!(snapshot(&b)["sheets"], after["sheets"]);
    assert_eq!(snapshot(&b)["template_choices"], after["template_choices"]);
}

#[test]
fn template_copies_guard_dirty_pending_stale_and_failed_writes_without_changing_sheet_pins() {
    let dir = tempfile::tempdir().unwrap();
    let library = dir.path().join("templates.json");
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_template_store(&library).unwrap();
    action(&mut b, "library.templates").unwrap();
    let before = snapshot(&b);
    let stale = context(&b);
    action(&mut b, "template.duplicate").unwrap();
    let copy = snapshot(&b);
    assert_ne!(
        copy["template_editor"]["definition"],
        before["template_editor"]["definition"]
    );
    assert_eq!(
        copy["template_editor"]["variants"],
        before["template_editor"]["variants"]
    );
    assert_eq!(copy["template_editor"]["dirty"], true);
    assert_eq!(copy["template_editor"]["published"], Value::Null);
    assert!(!library.exists());
    assert!(action(&mut b, "template.duplicate").is_err());
    let input = snapshot(&b)["next_input"].clone();
    assert!(
        call(
            &mut b,
            json!({"type":"action","action":"template.save_as_new","context":stale,"input":input})
        )
        .is_err()
    );
    let pending =
        json!({"type":"template_pending","context":context(&b),"input":snapshot(&b)["next_input"]});
    call(&mut b, pending).unwrap();
    assert!(action(&mut b, "template.save_as_new").is_err());
    action(&mut b, "template.properties.revert").unwrap();
    let mut edit = proposal(&b);
    edit["name"] = "Independent template".into();
    apply(&mut b, edit).unwrap();
    action(&mut b, "document.save").unwrap();
    let source = snapshot(&b)["template_editor"].clone();
    let bytes = std::fs::read(&library).unwrap();
    let mut edit = proposal(&b);
    edit["name"] = "Current unsaved content".into();
    apply(&mut b, edit).unwrap();
    let draft = snapshot(&b)["template_editor"].clone();
    std::fs::write(&library, "external replacement").unwrap();
    assert!(action(&mut b, "template.save_as_new").is_err());
    assert_eq!(snapshot(&b)["template_editor"], draft);
    std::fs::write(&library, bytes).unwrap();
    action(&mut b, "template.library.reload").unwrap();
    action(&mut b, "template.save_as_new").unwrap();
    let saved = snapshot(&b);
    assert_eq!(saved["template_editor"]["dirty"], false);
    assert_ne!(saved["template_editor"]["definition"], source["definition"]);
    assert_eq!(saved["template_editor"]["variants"], draft["variants"]);
    for key in [
        "revision",
        "sheets",
        "sheet_frames",
        "template_choices",
        "dirty",
    ] {
        assert_eq!(saved[key], before[key], "project {key}");
    }
    action(&mut b, "document.undo").unwrap();
    assert_eq!(
        snapshot(&b)["template_editor"]["variants"],
        source["variants"]
    );
    action(&mut b, "document.redo").unwrap();
    assert_eq!(snapshot(&b)["template_editor"]["dirty"], false);
    action(&mut b, "template.close").unwrap();
    assert!(!b.is_dirty());
}
