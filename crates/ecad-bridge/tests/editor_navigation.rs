//! Mixed editor activation preserves independent histories, dirty guards and captured targets.
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};
fn snapshot(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn context(b: &DesktopBridge) -> Value {
    let s = snapshot(b);
    json!({"revision":s["revision"],"editor":s["template_editor"]["revision"],"selection":[],"view":null,"sheet":null,"focus":"canvas"})
}
fn call(b: &mut DesktopBridge, request: Value) -> Result<Value, ecad_bridge::BridgeError> {
    b.handle(serde_json::from_value::<Request>(request).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(b: &mut DesktopBridge, action: &str) -> Value {
    call(b, json!({"type":"action","context":context(b),"action":action,"input":snapshot(b)["next_input"]})).unwrap()
}
fn activate(b: &mut DesktopBridge, target: Value) -> Result<Value, ecad_bridge::BridgeError> {
    call(
        b,
        json!({"type":"activate_editor","context":context(b),"target":target,"input":snapshot(b)["next_input"]}),
    )
}
fn sheet(s: &Value) -> Value {
    json!({"kind":"sheet","project":s["project_handle"],"sheet":s["sheets"][0]["id"]})
}
#[test]
fn inactive_template_keeps_history_and_dirty_guard_while_project_save_and_undo_target_the_project()
{
    let dir = tempfile::tempdir().unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_template_store(dir.path().join("templates.json"))
        .unwrap();
    let path = dir.path().join("project.json");
    b.save_as(&path).unwrap();
    let initial = snapshot(&b);
    action(&mut b, "library.templates");
    action(&mut b, "template.new");
    let draft = snapshot(&b)["template_editor"].clone();
    let destination = json!({"kind":"template","session":snapshot(&b)["template_tab"]["session"]});
    let old_template = context(&b);
    activate(&mut b, sheet(&initial)).unwrap();
    assert!(snapshot(&b)["template_editor"].is_null());
    assert_eq!(snapshot(&b)["template_tab"]["dirty"], true);
    assert_eq!(snapshot(&b)["revision"], initial["revision"]);
    assert!(b.is_dirty());
    assert_eq!(snapshot(&b)["dirty"], false);
    let request = json!({"type":"action","context":old_template,"action":"template.discard","input":snapshot(&b)["next_input"]});
    assert!(call(&mut b, request).is_err());
    let request = json!({"type":"update_metadata","context":context(&b),"values":{"project.title":"Edited project"},"input":snapshot(&b)["next_input"]});
    call(&mut b, request).unwrap();
    action(&mut b, "document.undo");
    assert_eq!(snapshot(&b)["dirty"], false);
    action(&mut b, "document.save");
    assert!(b.is_dirty());
    assert!(!dir.path().join("templates.json").exists());
    // Saving an inactive project by another chosen location does not publish/discard a draft.
    b.save_as(&dir.path().join("copy.json")).unwrap();
    let old_project = context(&b);
    activate(&mut b, destination).unwrap();
    assert_eq!(snapshot(&b)["template_editor"], draft);
    let request = json!({"type":"action","context":old_project,"action":"document.undo","input":snapshot(&b)["next_input"]});
    assert!(call(&mut b, request).is_err());
    action(&mut b, "template.discard");
    assert!(!b.is_dirty());
    assert!(snapshot(&b)["template_tab"].is_null());
}
#[test]
fn activation_rejects_wrong_closed_pending_replayed_and_stale_targets_without_changing_history() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_template_store(dir.path().join("templates.json"))
        .unwrap();
    let initial = snapshot(&b);
    let mut wrong = sheet(&initial);
    wrong["project"] = "0".into();
    assert!(activate(&mut b, wrong).is_err());
    action(&mut b, "library.templates");
    let old = snapshot(&b);
    let destination = sheet(&old);
    let request =
        json!({"type":"template_pending","context":context(&b),"input":old["next_input"]});
    call(&mut b, request).unwrap();
    assert!(activate(&mut b, destination.clone()).is_err());
    assert_eq!(
        snapshot(&b)["template_editor"]["revision"],
        old["template_editor"]["revision"]
    );
    action(&mut b, "template.properties.revert");
    let request = json!({"type":"activate_editor","context":context(&b),"target":destination,"input":snapshot(&b)["next_input"]});
    call(&mut b, request.clone()).unwrap();
    assert!(call(&mut b, request).is_err());
    let template = json!({"kind":"template","session":old["template_tab"]["session"]});
    let mut annotation_context = context(&b);
    annotation_context["view"] = snapshot(&b)["views"][0]["id"].clone();
    call(
        &mut b,
        json!({"type":"begin_annotation","context":annotation_context}),
    )
    .unwrap();
    assert!(activate(&mut b, template.clone()).is_err());
    let request = json!({"type":"action","context":context(&b),"action":"library.templates","input":snapshot(&b)["next_input"]});
    assert!(call(&mut b, request).is_err());
    assert!(snapshot(&b)["template_editor"].is_null());
    action(&mut b, "placement.cancel");
    activate(&mut b, template.clone()).unwrap();
    action(&mut b, "template.close");
    assert!(activate(&mut b, template).is_err());
    assert_eq!(snapshot(&b)["revision"], initial["revision"]);
    for action_name in [
        "workspace.editor.close",
        "workspace.editor.next",
        "workspace.editor.previous",
        "workspace.editor.move_left",
        "workspace.editor.move_right",
    ] {
        let result = action(&mut b, action_name);
        assert!(result["request"].as_str().unwrap().starts_with("editor_"));
        assert_eq!(snapshot(&b)["revision"], initial["revision"]);
    }
    // A foreign project with identical saved object IDs has a different runtime handle.
    let path = dir.path().join("copy.json");
    b.save_as(&path).unwrap();
    let mut copy = DesktopBridge::from_path(&path).unwrap();
    assert_ne!(
        snapshot(&copy)["project_handle"],
        snapshot(&b)["project_handle"]
    );
    assert!(activate(&mut copy, sheet(&snapshot(&b))).is_err());
}

#[test]
fn named_camera_action_is_read_only_for_sheet_and_template_contexts() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_template_store(dir.path().join("templates.json"))
        .unwrap();
    let before = snapshot(&b);
    assert_eq!(
        action(&mut b, "workspace.camera_views")["request"],
        "camera_views"
    );
    for key in ["revision", "dirty", "scene"] {
        assert_eq!(snapshot(&b)[key], before[key]);
    }
    action(&mut b, "library.templates");
    let template = snapshot(&b);
    assert_eq!(
        action(&mut b, "workspace.camera_views")["request"],
        "camera_views"
    );
    assert_eq!(snapshot(&b)["template_editor"], template["template_editor"]);
    assert_eq!(snapshot(&b)["revision"], before["revision"]);
}
