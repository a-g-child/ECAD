//! Pending sheet fields protect lifecycle operations and commit atomically to captured targets.
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn context(b: &DesktopBridge) -> Value {
    let s = snap(b);
    json!({"revision":s["revision"],"selection":[{"kind":"label","id":format!("{:032x}",1)}],"view":s["views"][0]["id"],"sheet":s["sheets"][0]["id"],"focus":"inspector"})
}
fn call(b: &mut DesktopBridge, value: Value) -> Result<Value, ecad_bridge::BridgeError> {
    b.handle(serde_json::from_value::<Request>(value).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn pending(b: &mut DesktopBridge, ctx: &Value, value: bool) {
    call(b, json!({"type":"inspector_pending","context":ctx,"pending":value,"input":snap(b)["next_input"]})).unwrap();
}
fn commit(
    b: &mut DesktopBridge,
    ctx: &Value,
    changes: Value,
) -> Result<Value, ecad_bridge::BridgeError> {
    call(
        b,
        json!({"type":"edit_properties","context":ctx,"changes":changes,"picture":null,"input":snap(b)["next_input"]}),
    )
}
fn action(b: &mut DesktopBridge, id: &str) -> Result<Value, ecad_bridge::BridgeError> {
    let mut ctx = context(b);
    ctx["focus"] = "canvas".into();
    call(
        b,
        json!({"type":"action","context":ctx,"action":id,"input":snap(b)["next_input"]}),
    )
}
#[test]
fn pending_fields_guard_native_lifecycle_and_bypass_mutations_without_changing_the_checkpoint() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("saved.json");
    let other = dir.path().join("other.json");
    let mut b = DesktopBridge::demo().unwrap();
    b.save_as(&path).unwrap();
    std::fs::copy(&path, &other).unwrap();
    let ctx = context(&b);
    let original = snap(&b);
    let bytes = std::fs::read(&path).unwrap();
    pending(&mut b, &ctx, true);
    assert!(b.is_dirty());
    assert_eq!(snap(&b)["revision"], original["revision"]);
    assert_eq!(snap(&b)["scene"], original["scene"]);
    assert_eq!(snap(&b)["inspector_pending"], ctx);
    for id in [
        "document.save",
        "document.undo",
        "document.redo",
        "library.templates",
    ] {
        assert!(action(&mut b, id).is_err(), "{id}");
    }
    assert!(b.save_as(&other).is_err());
    assert!(b.open(&other).is_err());
    assert!(
        call(
            &mut b,
            json!({"type":"edit","context":ctx,"property":"drawing_text","value":"bypass"})
        )
        .is_err()
    );
    let request = json!({"type":"activate_editor","context":ctx,"target":{"kind":"empty","project":snap(&b)["project_handle"]},"input":snap(&b)["next_input"]});
    assert!(call(&mut b, request).is_err());
    assert!(action(&mut b, "workspace.panes.properties").is_ok());
    // Registered navigation requests retain the pending draft until guarded activation completes it.
    assert_eq!(
        action(&mut b, "workspace.editor.next").unwrap()["request"],
        "editor_next"
    );
    let preferences = action(&mut b, "workspace.ribbon.customize").unwrap();
    assert_eq!(preferences["request"], "ribbon_settings");
    for (id, expected) in [
        ("workspace.appearance", "appearance_settings"),
        ("workspace.layout.ribbon", "layout_toggle_ribbon"),
        ("workspace.layout.drafting", "layout_drafting"),
        ("workspace.layout.inspecting", "layout_inspecting"),
        ("workspace.layout.reset", "layout_reset"),
    ] {
        assert_eq!(action(&mut b, id).unwrap()["request"], expected);
        assert_eq!(snap(&b)["inspector_pending"], ctx);
        assert_eq!(snap(&b)["scene"], original["scene"]);
    }
    assert_eq!(snap(&b)["revision"], original["revision"]);
    assert_eq!(snap(&b)["inspector_pending"], ctx);
    assert!(snap(&b)["inspector_pending"].is_object());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    pending(&mut b, &ctx, false);
    assert!(!b.is_dirty());
    assert_eq!(snap(&b)["revision"], original["revision"]);
    assert_eq!(snap(&b)["scene"], original["scene"]);
}
#[test]
fn complete_properties_validate_as_one_batch_and_undo_restores_exact_inheritance_and_content() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("saved.json");
    let mut b = DesktopBridge::demo().unwrap();
    b.save_as(&path).unwrap();
    let ctx = context(&b);
    let original = snap(&b);
    let bytes = std::fs::read(&path).unwrap();
    pending(&mut b, &ctx, true);
    assert!(
        commit(
            &mut b,
            &ctx,
            json!({"drawing_text":"Must roll back","text_height":"0"})
        )
        .is_err()
    );
    assert_eq!(snap(&b)["scene"], original["scene"]);
    assert_eq!(snap(&b)["revision"], original["revision"]);
    assert!(snap(&b)["inspector_pending"].is_object());
    let mut wrong = ctx.clone();
    wrong["selection"] = json!([{"kind":"route","id":format!("{:032x}",1)}]);
    assert!(commit(&mut b, &wrong, json!({"stroke_width":"800"})).is_err());
    assert!(
        commit(
            &mut b,
            &ctx,
            json!({"identity":"forged","drawing_text":"No partial edit"})
        )
        .is_err()
    );
    assert!(commit(&mut b, &ctx, json!({"drawing_text":null})).is_err());
    commit(&mut b, &ctx, json!({"drawing_text":"Atomic text","font_family":"serif","text_bold":"false","text_height":"4200"})).unwrap();
    assert!(snap(&b)["inspector_pending"].is_null());
    assert_ne!(snap(&b)["scene"], original["scene"]);
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["scene"], original["scene"]);
    assert!(!b.is_dirty());
    action(&mut b, "document.save").unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let stale = ctx;
    assert!(commit(&mut b, &stale, json!({"drawing_text":"old"})).is_err());
    action(&mut b, "document.redo").unwrap();
    let ctx = context(&b);
    pending(&mut b, &ctx, true);
    commit(&mut b, &ctx, json!({"font_family":null,"text_bold":null})).unwrap();
    action(&mut b, "document.undo").unwrap();
    assert!(
        snap(&b)["scene"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["font"] == "serif")
    );
}
