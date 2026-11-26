//! Grid preferences accompany pointer proposals; exact edits and project history remain independent.
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn call(b: &mut DesktopBridge, r: Value) -> Result<Value, ecad_bridge::BridgeError> {
    b.handle(serde_json::from_value::<Request>(r).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn context(b: &DesktopBridge) -> Value {
    let s = snap(b);
    json!({"revision":s["revision"],"view":s["views"][0]["id"],"selection":[],"focus":"canvas"})
}
fn action(b: &mut DesktopBridge, id: &str) -> Value {
    let c = context(b);
    let input = snap(b)["next_input"].clone();
    call(
        b,
        json!({"type":"action","action":id,"context":c,"input":input}),
    )
    .unwrap()
}
#[test]
fn configured_grid_drives_shared_cursor_and_move_while_exact_and_suppressed_bypass_it() {
    let mut b = DesktopBridge::demo().unwrap();
    let before = snap(&b);
    let c = context(&b);
    let seed = call(&mut b, json!({"type":"begin_annotation","context":c})).unwrap();
    let session = seed["annotation"]["session"].clone();
    let mut placement = json!({"text":"Grid","x":"11100","y":"-19100","exact":false,"suppressed":false,"candidate":null,"tolerance_um":3000,"grid":{"enabled":true,"spacing":"2000"}});
    let update = |b: &mut DesktopBridge, p: &Value| {
        call(
            b,
            json!({"type":"preview_annotation","session":session,"placement":p}),
        )
    };
    let row = update(&mut b, &placement).unwrap()["annotation"].clone();
    assert_eq!(
        (row["x"].clone(), row["y"].clone()),
        (json!("12000"), json!("-20000"))
    );
    assert_eq!(row["snap"], "Grid");
    placement["grid"]["enabled"] = json!(false);
    let off = update(&mut b, &placement).unwrap();
    assert_eq!(off["annotation"]["x"], "11100");
    placement["grid"]["enabled"] = json!(true);
    placement["suppressed"] = json!(true);
    assert_eq!(
        update(&mut b, &placement).unwrap()["annotation"]["x"],
        "11100"
    );
    placement["suppressed"] = json!(false);
    placement["exact"] = json!(true);
    let exact = update(&mut b, &placement).unwrap();
    assert_eq!(exact["annotation"]["x"], "11100");
    placement["grid"]["spacing"] = json!("0");
    assert!(update(&mut b, &placement).is_err());
    let input = snap(&b)["next_input"].clone();
    assert!(
        call(
            &mut b,
            json!({"type":"commit_annotation","token":exact["annotation"]["token"],"input":input})
        )
        .is_err()
    );
    action(&mut b, "placement.cancel");
    assert_eq!(snap(&b)["scene"], before["scene"]);
    assert_eq!(snap(&b)["revision"], before["revision"]);
    let label = before["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["target"]["kind"] == "label")
        .unwrap()["target"]
        .clone();
    let mut c = context(&b);
    c["selection"] = json!([label]);
    let seed = call(
        &mut b,
        json!({"type":"begin_move","context":c,"reference":label}),
    )
    .unwrap();
    let row=call(&mut b,json!({"type":"preview_move","session":seed["movement"]["session"],"x":"11100","y":"-19100","exact":false,"suppressed":false,"candidate":null,"tolerance_um":3000,"grid":{"enabled":true,"spacing":"2000"}})).unwrap();
    assert_eq!(row["movement"]["x"], "12000");
    assert_eq!(row["movement"]["y"], "-20000");
}
#[test]
fn registered_grid_actions_request_workspace_changes_without_project_edits() {
    let mut b = DesktopBridge::demo().unwrap();
    let before = snap(&b);
    assert_eq!(
        action(&mut b, "drawing.grid.toggle")["request"],
        "grid_toggle"
    );
    assert_eq!(
        action(&mut b, "drawing.grid.settings")["request"],
        "grid_settings"
    );
    assert_eq!(snap(&b)["revision"], before["revision"]);
    assert_eq!(snap(&b)["scene"], before["scene"]);
}
