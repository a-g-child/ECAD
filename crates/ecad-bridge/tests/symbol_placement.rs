//! Visible symbol authoring uses real equipment, shared property commands and exact move proposals.
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};
fn snapshot(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn context(b: &DesktopBridge, selection: Value) -> Value {
    let s = snapshot(b);
    json!({"revision":s["revision"],"selection":selection,"view":s["views"][0]["id"],"sheet":s["sheets"][0]["id"],"focus":"canvas"})
}
fn call(b: &mut DesktopBridge, mut value: Value) -> Result<Value, ecad_bridge::BridgeError> {
    if matches!(
        value["type"].as_str(),
        Some("action" | "new_project" | "place_symbol" | "commit_move")
    ) {
        value["input"] = snapshot(b)["next_input"].clone();
    }
    b.handle(serde_json::from_value::<Request>(value).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(b: &mut DesktopBridge, name: &str) -> Value {
    let ctx = context(b, json!([]));
    call(b, json!({"type":"action", "context":ctx,"action":name})).unwrap()
}
fn empty() -> DesktopBridge {
    let mut b = DesktopBridge::demo().unwrap();
    let mut ctx = context(&b, json!([]));
    ctx["sheet"] = Value::Null;
    ctx["view"] = Value::Null;
    call(
        &mut b,
        json!({"type":"new_project","context":ctx,"discard":false}),
    )
    .unwrap();
    b
}
fn place(
    b: &mut DesktopBridge,
    device: Value,
    name: &str,
    x: &str,
) -> Result<Value, ecad_bridge::BridgeError> {
    let ctx = context(b, json!([]));
    call(
        b,
        json!({"type":"place_symbol","context":ctx,"device":device,"designation":name,"position":[x,"0"]}),
    )
}
fn rows(b: &DesktopBridge, kind: &str) -> Vec<Value> {
    snapshot(b)["scene"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["target"]["kind"] == kind)
        .cloned()
        .collect()
}
#[test]
fn placement_live_properties_repeated_representation_and_offline_reopen() {
    let mut b = empty();
    let before = snapshot(&b);
    assert_eq!(
        action(&mut b, "drawing.device.place")["request"],
        "symbol_library_place"
    );
    assert_eq!(snapshot(&b)["revision"], before["revision"]); // opening/cancelling allocates no equipment
    place(&mut b, Value::Null, "-X1", "20000").unwrap();
    let first = rows(&b, "symbol")[0].clone();
    let anchors = rows(&b, "anchor");
    assert!(
        anchors
            .iter()
            .any(|a| a["points"] == json!([[15.0, 5.0]]) && a["label"] == "1")
    );
    assert!(
        anchors
            .iter()
            .any(|a| a["points"] == json!([[45.0, 5.0]]) && a["label"] == "2")
    );
    assert_eq!(first["symbol"]["strokes"].as_array().unwrap().len(), 3);
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("placed.json");
    b.save_as(&file).unwrap();
    let model = ecad_adapters::decode_project(&std::fs::read_to_string(&file).unwrap()).unwrap();
    let device = model.devices().next().unwrap().id().to_string();
    place(&mut b, json!(device), "ignored", "80000").unwrap();
    let ctx = context(&b, json!([first["target"]]));
    call(
        &mut b,
        json!({"type":"edit","context":ctx,"property":"designation","value":"-RENAMED"}),
    )
    .unwrap();
    assert!(rows(&b, "symbol").iter().all(|r| r["label"] == "-RENAMED"));
    let ctx = context(&b, json!([first["target"]]));
    call(&mut b, json!({"type":"edit_appearance","context":ctx,"changes":{"font_family":"serif","text_height":"4000","text_bold":"true","symbol_text_colour":"#bb2200","drawing_colour":"#0044bb"}})).unwrap();
    let symbols = rows(&b, "symbol");
    let changed = symbols
        .iter()
        .find(|r| r["target"] == first["target"])
        .unwrap();
    assert_eq!(changed["symbol"]["text_colour"], "#bb2200");
    assert_eq!(changed["colour"], "#0044bb");
    assert_eq!(changed["text_format"]["bold"], true);
    assert_eq!(changed["text_height"], 4.0);
    assert_ne!(
        symbols[0]["symbol"]["text_colour"],
        symbols[1]["symbol"]["text_colour"]
    );
    action(&mut b, "document.undo");
    action(&mut b, "document.redo");
    action(&mut b, "document.save");
    let loaded = DesktopBridge::from_path(&file).unwrap();
    assert_eq!(snapshot(&loaded)["scene"], snapshot(&b)["scene"]);
    let p = ecad_adapters::decode_project(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(p.devices().count(), 1);
    assert_eq!(p.symbol_representations().len(), 2);
    assert_eq!(p.symbol_revisions().len(), 1);
}
#[test]
fn failed_placement_and_stale_reply_leave_no_partial_equipment_and_retain_redo() {
    let mut b = empty();
    place(&mut b, Value::Null, "-X1", "0").unwrap();
    let old = context(&b, json!([]));
    place(&mut b, Value::Null, "-X2", "50000").unwrap();
    action(&mut b, "document.undo");
    let before = snapshot(&b);
    assert!(place(&mut b, Value::Null, "-X1", "80000").is_err());
    assert!(place(&mut b, Value::Null, "-OVERFLOW", &i64::MAX.to_string()).is_err());
    assert!(
        place(
            &mut b,
            json!("00000000000000000000000000000999"),
            "ignored",
            "0"
        )
        .is_err()
    );
    assert!(call(&mut b,json!({"type":"place_symbol","context":old,"device":null,"designation":"stale","position":["0","0"]})).is_err());
    assert_eq!(snapshot(&b)["scene"], before["scene"]);
    assert_eq!(snapshot(&b)["revision"], before["revision"]);
    action(&mut b, "document.redo");
    assert_eq!(rows(&b, "symbol").len(), 2);
}
#[test]
fn symbol_movement_previews_owned_pins_and_undo_restores_exact_scene() {
    let mut b = empty();
    place(&mut b, Value::Null, "-X1", "0").unwrap();
    let original = snapshot(&b)["scene"].clone();
    let symbol = rows(&b, "symbol")[0]["target"].clone();
    let mut selection = vec![symbol.clone()];
    selection.extend(rows(&b, "anchor").iter().map(|a| a["target"].clone()));
    let ctx = context(&b, json!(selection));
    let move_row = call(
        &mut b,
        json!({"type":"begin_move","context":ctx,"reference":symbol}),
    )
    .unwrap()["movement"]
        .clone();
    assert_eq!(move_row["scene"].as_array().unwrap().len(), 3);
    let preview = call(&mut b,json!({"type":"preview_move","session":move_row["session"],"x":"40000","y":"10000","exact":true,"suppressed":false,"candidate":null,"tolerance_um":1000})).unwrap()["movement"].clone();
    assert_eq!(snapshot(&b)["scene"], original);
    call(
        &mut b,
        json!({"type":"commit_move","token":preview["token"]}),
    )
    .unwrap();
    assert_eq!(rows(&b, "symbol")[0]["points"], json!([[40.0, 10.0]]));
    action(&mut b, "document.undo");
    assert_eq!(snapshot(&b)["scene"], original);
    action(&mut b, "document.redo");
    assert_eq!(rows(&b, "symbol")[0]["points"], json!([[40.0, 10.0]]));
}

#[test]
fn placement_cannot_bypass_live_tools_or_pending_inspector_fields() {
    let mut b = empty();
    let ctx = context(&b, json!([]));
    call(&mut b, json!({"type":"begin_annotation","context":ctx})).unwrap();
    let before = snapshot(&b);
    assert!(place(&mut b, Value::Null, "-X1", "0").is_err());
    assert_eq!(snapshot(&b)["revision"], before["revision"]);
    action(&mut b, "placement.cancel");
    place(&mut b, Value::Null, "-X1", "0").unwrap();
    let ctx = context(&b, json!([rows(&b, "symbol")[0]["target"]]));
    let input = snapshot(&b)["next_input"].clone();
    call(
        &mut b,
        json!({"type":"inspector_pending","context":ctx,"pending":true,"input":input}),
    )
    .unwrap();
    let before = snapshot(&b);
    assert!(place(&mut b, Value::Null, "-X2", "50000").is_err());
    assert_eq!(snapshot(&b)["scene"], before["scene"]);
}
