//! Empty-project replacement guards, saved-template baseline and independent file lifecycle.
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};
fn snapshot(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn context(b: &DesktopBridge) -> Value {
    let s = snapshot(b);
    json!({"revision":s["revision"],"selection":[],"view":null,"sheet":null,"focus":"workspace"})
}
fn call(b: &mut DesktopBridge, r: Value) -> Result<Value, ecad_bridge::BridgeError> {
    b.handle(serde_json::from_value::<Request>(r).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(b: &mut DesktopBridge, id: &str) -> Result<Value, ecad_bridge::BridgeError> {
    let ctx = context(b);
    let input = snapshot(b)["next_input"].clone();
    call(
        b,
        json!({"type":"action","context":ctx,"action":id,"input":input}),
    )
}
fn create(
    b: &mut DesktopBridge,
    ctx: Value,
    discard: bool,
) -> Result<Value, ecad_bridge::BridgeError> {
    let input = snapshot(b)["next_input"].clone();
    call(
        b,
        json!({"type":"new_project","context":ctx,"discard":discard,"input":input}),
    )
}
#[test]
fn review_is_read_only_then_fresh_empty_project_has_saved_templates_and_a_dirty_baseline() {
    let mut b = DesktopBridge::demo().unwrap();
    let before = snapshot(&b);
    let old = context(&b);
    assert!(
        before["actions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["id"] == "document.new" && a["enabled"] == true)
    );
    assert_eq!(
        action(&mut b, "document.new").unwrap()["request"],
        "new_project"
    );
    assert_eq!(snapshot(&b)["revision"], before["revision"]);
    assert!(!b.is_dirty());
    let reply = create(&mut b, old.clone(), false).unwrap();
    let s = snapshot(&b);
    assert_ne!(s["revision"]["epoch"], before["revision"]["epoch"]);
    assert_ne!(s["project_handle"], before["project_handle"]);
    assert_eq!(s["name"], "Untitled project");
    assert!(s["path"].is_null());
    assert!(b.needs_save_as());
    assert!(b.is_dirty());
    assert_eq!(s["sheets"].as_array().unwrap().len(), 1);
    assert_eq!(s["views"].as_array().unwrap().len(), 1);
    assert_eq!(s["drawing_documents"].as_array().unwrap().len(), 1);
    assert_eq!(s["scene"], json!([]));
    assert!(s["objects"].as_array().unwrap().iter().all(|r| {
        !["device", "terminal", "conductor", "cable", "subsystem"]
            .contains(&r["target"]["kind"].as_str().unwrap())
    }));
    assert_eq!(reply["activate_sheet"], s["sheets"][0]["id"]);
    assert!(
        s["sheets"][0]["template"]
            .as_str()
            .unwrap()
            .starts_with("saved:")
    );
    assert!(
        s["actions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["id"] == "document.undo" && a["enabled"] == false)
    );
    let revision = s["revision"].clone();
    assert_eq!(
        action(&mut b, "document.save").unwrap()["request"],
        "save_as"
    );
    assert_eq!(snapshot(&b)["revision"], revision);
    assert!(create(&mut b, old, true).is_err());
    assert_eq!(snapshot(&b)["revision"], revision);
}
#[test]
fn dirty_review_rejects_implicit_loss_and_failed_save_as_preserves_the_new_session() {
    let dir = tempfile::tempdir().unwrap();
    let old_file = dir.path().join("old.json");
    let new_file = dir.path().join("new.json");
    let mut b = DesktopBridge::demo().unwrap();
    b.save_as(&old_file).unwrap();
    let ctx = context(&b);
    let input = snapshot(&b)["next_input"].clone();
    call(&mut b, json!({"type":"update_metadata","context":ctx,"values":{"project.title":"Retain this edit"},"input":input})).unwrap();
    let before = snapshot(&b);
    let ctx = context(&b);
    assert!(create(&mut b, ctx.clone(), false).is_err());
    assert_eq!(snapshot(&b)["revision"], before["revision"]);
    assert!(b.is_dirty());
    // Saving the old project permits a captured clean replacement; save never changes its revision.
    action(&mut b, "document.save").unwrap();
    let saved_old = std::fs::read(&old_file).unwrap();
    create(&mut b, ctx, false).unwrap();
    let fresh = snapshot(&b);
    assert!(b.save_as(&old_file).is_err()); // unobserved existing destination
    assert!(
        b.save_as(&dir.path().join("missing").join("new.json"))
            .is_err()
    );
    assert_eq!(snapshot(&b)["revision"], fresh["revision"]);
    assert!(b.is_dirty());
    assert!(b.needs_save_as());
    assert_eq!(std::fs::read(&old_file).unwrap(), saved_old);
    b.save_as(&new_file).unwrap();
    assert!(!b.is_dirty());
    assert!(!b.needs_save_as());
    let stored = std::fs::read_to_string(&new_file).unwrap();
    let p = ecad_adapters::decode_project(&stored).unwrap();
    p.validate().unwrap();
    assert_eq!(p.devices().count(), 0);
    assert_eq!(p.conductors().count(), 0);
    assert_eq!(p.sheets().len(), 1);
    assert_eq!(p.drawing().views().count(), 1);
    assert!(p.template_revisions().next().is_some());
    b.open(&new_file).unwrap();
    assert_eq!(snapshot(&b)["sheets"], fresh["sheets"]);
    assert!(!b.is_dirty());
    assert_eq!(std::fs::read(&old_file).unwrap(), saved_old);
}
#[test]
fn explicit_discard_creates_a_fresh_identity_and_retained_template_sessions_cannot_be_bypassed() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_template_store(dir.path().join("templates.json"))
        .unwrap();
    let ctx = context(&b);
    create(&mut b, ctx, false).unwrap();
    let first = snapshot(&b);
    let ctx = context(&b);
    assert!(create(&mut b, ctx.clone(), false).is_err());
    create(&mut b, ctx, true).unwrap();
    let second = snapshot(&b);
    assert_ne!(first["sheets"][0]["id"], second["sheets"][0]["id"]);
    assert_ne!(first["views"][0]["id"], second["views"][0]["id"]);
    assert_ne!(first["project_handle"], second["project_handle"]);
    b.save_as(&dir.path().join("new.json")).unwrap();
    action(&mut b, "library.templates").unwrap();
    let template = snapshot(&b)["template_editor"].clone();
    let input = snapshot(&b)["next_input"].clone();
    let state = snapshot(&b);
    call(&mut b, json!({"type":"activate_editor","context":{"revision":state["revision"],"editor":template["revision"],"selection":[],"view":null,"sheet":null,"focus":"workspace"},"target":{"kind":"sheet","project":state["project_handle"],"sheet":state["sheets"][0]["id"]},"input":input})).unwrap();
    let before = snapshot(&b);
    let ctx = context(&b);
    assert!(create(&mut b, ctx, true).is_err());
    assert_eq!(snapshot(&b)["revision"], before["revision"]);
    assert_eq!(snapshot(&b)["template_tab"], before["template_tab"]);
}

#[test]
fn new_project_cannot_bypass_pending_inspector_or_live_tools_even_with_discard() {
    let mut b = DesktopBridge::demo().unwrap();
    let before = snapshot(&b);
    let label = before["objects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["target"]["kind"] == "label")
        .unwrap()["target"]
        .clone();
    let mut captured = context(&b);
    captured["view"] = before["views"][0]["id"].clone();
    captured["sheet"] = before["sheets"][0]["id"].clone();
    captured["selection"] = json!([label]);
    captured["focus"] = "canvas".into();
    let input = before["next_input"].clone();
    call(
        &mut b,
        json!({"type":"inspector_pending","context":captured,"pending":true,"input":input}),
    )
    .unwrap();
    let ctx = context(&b);
    assert!(create(&mut b, ctx, true).is_err());
    assert_eq!(snapshot(&b)["revision"], before["revision"]);
    assert!(snapshot(&b)["inspector_pending"].is_object());
    let input = snapshot(&b)["next_input"].clone();
    call(
        &mut b,
        json!({"type":"inspector_pending","context":captured,"pending":false,"input":input}),
    )
    .unwrap();
    captured["selection"] = json!([]);
    call(
        &mut b,
        json!({"type":"begin_annotation","context":captured}),
    )
    .unwrap();
    let ctx = context(&b);
    assert!(create(&mut b, ctx, true).is_err());
    assert_eq!(snapshot(&b)["revision"], before["revision"]);
    action(&mut b, "placement.cancel").unwrap();
    let ctx = context(&b);
    create(&mut b, ctx, false).unwrap();
    assert_ne!(snapshot(&b)["project_handle"], before["project_handle"]);
}

#[test]
fn close_save_requires_a_destination_and_preserves_conflicted_edits() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("new.json");
    let mut b = DesktopBridge::demo().unwrap();
    let ctx = context(&b);
    create(&mut b, ctx, false).unwrap();
    assert!(b.save_for_close(None).is_err());
    assert!(b.is_dirty());
    b.save_for_close(Some(&path)).unwrap();
    assert!(!b.is_dirty());
    let ctx = context(&b);
    let input = snapshot(&b)["next_input"].clone();
    call(&mut b, json!({"type":"update_metadata","context":ctx,"values":{"project.title":"Retained edit"},"input":input})).unwrap();
    let edited = snapshot(&b);
    std::fs::write(&path, "external replacement").unwrap();
    assert!(b.save_for_close(None).is_err());
    assert!(b.is_dirty());
    assert_eq!(snapshot(&b)["revision"], edited["revision"]);
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "external replacement"
    );
}

#[test]
fn user_defaults_survive_restart_and_seed_independent_new_projects() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("configuration/object-defaults.json");
    let mut bridge = DesktopBridge::demo().unwrap();
    bridge.configure_user_defaults(&path);
    let expected =
        call(&mut bridge, json!({"type":"load_user_defaults"})).unwrap()["defaults"].clone();
    let old = action(&mut bridge, "drawing.styles.edit").unwrap()["defaults"].clone();
    let mut next = expected.clone();
    next["route_creation"]["stroke_width"] = json!("875");
    next["text_creation"]["font"] = json!("monospace");
    let input = snapshot(&bridge)["next_input"].clone();
    let rev = context(&bridge)["revision"].clone();
    call(
        &mut bridge,
        json!({"type":"save_user_defaults","defaults":next,"expected":expected,"input":input}),
    )
    .unwrap();
    assert_eq!(context(&bridge)["revision"], rev);
    assert_eq!(
        action(&mut bridge, "drawing.styles.edit").unwrap()["defaults"],
        old
    );

    let mut reopened = DesktopBridge::demo().unwrap();
    reopened.configure_user_defaults(&path);
    for _ in 0..2 {
        let ctx = context(&reopened);
        create(&mut reopened, ctx, true).unwrap();
        assert_eq!(
            action(&mut reopened, "drawing.styles.edit").unwrap()["defaults"],
            next
        );
    }
    let saved = dir.path().join("independent.json");
    reopened.save_as(&saved).unwrap();
    let input = snapshot(&reopened)["next_input"].clone();
    call(
        &mut reopened,
        json!({"type":"save_user_defaults","defaults":expected,"expected":next,"input":input}),
    )
    .unwrap();
    assert_eq!(
        action(&mut reopened, "drawing.styles.edit").unwrap()["defaults"],
        next
    );
    let mut independent = DesktopBridge::from_path(&saved).unwrap();
    independent.configure_user_defaults(&path);
    assert_eq!(
        action(&mut independent, "drawing.styles.edit").unwrap()["defaults"],
        next
    );
}

#[test]
fn unreadable_future_defaults_preserve_the_active_project_and_stored_preferences() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("object-defaults.json");
    let future = br#"{"version":2,"drawing":{}}"#;
    std::fs::write(&path, future).unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_user_defaults(&path);
    let before = context(&b);
    assert!(create(&mut b, before.clone(), true).is_err());
    assert_eq!(context(&b), before);
    assert_eq!(std::fs::read(path).unwrap(), future);
}
