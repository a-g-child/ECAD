//! Cable path proposals share the wire transport without changing physical terminations.
use super::*;
fn edit(b: &mut DesktopBridge, mut request: Value) -> Result<Value, ecad_bridge::BridgeError> {
    if request["operation"] == "commit" {
        request["input"] = snap(b)["next_input"].clone();
    }
    call(b, json!({"type":"route_segment","request":request})).map(|r| r["route_segment"].clone())
}
fn connected(b: &mut DesktopBridge) -> Value {
    let s = begin(b);
    let mut v = input();
    v["source_connector"] = fixtures::sid(1).to_string().into();
    v["destination_symbol"] = fixtures::sid(2).to_string().into();
    v["points"] = json!([{"point":["70000","20000"],"vertical_first":false}]);
    let row = preview(b, &s, v);
    assert_eq!(row["valid"], true);
    commit(b, &row).unwrap();
    snap(b)["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["cable_symbols"].is_array())
        .unwrap()["target"]
        .clone()
}
fn selected(b: &DesktopBridge, target: &Value) -> Value {
    let mut c = context(b);
    c["selection"] = json!([target]);
    c
}
fn action(b: &mut DesktopBridge, name: &str) {
    let c = context(b);
    let n = snap(b)["next_input"].clone();
    call(
        b,
        json!({"type":"action","action":name,"context":c,"input":n}),
    )
    .unwrap();
}
#[test]
fn cable_paths_support_numeric_span_and_bend_edits_collapse_and_exact_history() {
    let (_dir, mut b) = setup();
    let target = connected(&mut b);
    let before = snap(&b);
    let c = selected(&b, &target);
    let row = edit(
        &mut b,
        json!({"operation":"begin","context":c,"start":null}),
    )
    .unwrap();
    assert_eq!(row["cable"], true);
    let row = edit(
        &mut b,
        json!({"operation":"choose","session":row["session"],"index":1}),
    )
    .unwrap();
    let row=edit(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"coordinate","value":"80000"}})).unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
    edit(&mut b, json!({"operation":"commit","token":row["token"]})).unwrap();
    let moved = snap(&b);
    assert_ne!(moved["scene"], before["scene"]);
    assert_eq!(moved["objects"], before["objects"]);
    let c = selected(&b, &target);
    let row = edit(
        &mut b,
        json!({"operation":"begin","context":c,"vertex":1,"start":["80000","0"]}),
    )
    .unwrap();
    let row=edit(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"position","point":["75001","10001"]}})).unwrap();
    edit(&mut b, json!({"operation":"commit","token":row["token"]})).unwrap();
    let bent = snap(&b);
    let c = selected(&b, &target);
    let row = edit(
        &mut b,
        json!({"operation":"begin","context":c,"start":null}),
    )
    .unwrap();
    let row = edit(
        &mut b,
        json!({"operation":"choose","session":row["session"],"index":1}),
    )
    .unwrap();
    let row = edit(
        &mut b,
        json!({"operation":"preview","session":row["session"],"placement":{"kind":"remove"}}),
    )
    .unwrap();
    edit(&mut b, json!({"operation":"commit","token":row["token"]})).unwrap();
    action(&mut b, "document.undo");
    assert_eq!(snap(&b)["scene"], bent["scene"]);
    action(&mut b, "document.undo");
    assert_eq!(snap(&b)["scene"], moved["scene"]);
    action(&mut b, "document.undo");
    assert_eq!(snap(&b)["scene"], before["scene"]);
    action(&mut b, "document.redo");
    assert_eq!(snap(&b)["scene"], moved["scene"]);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("edited.json");
    b.save_as(&path).unwrap();
    let reopened = DesktopBridge::from_path(&path).unwrap();
    assert_eq!(snap(&reopened)["scene"], moved["scene"]);
}
#[test]
fn cable_drag_tokens_cancel_invalid_edits_and_keep_grab_offsets() {
    let (_dir, mut b) = setup();
    let target = connected(&mut b);
    let before = snap(&b);
    let c = selected(&b, &target);
    assert!(
        edit(
            &mut b,
            json!({"operation":"begin","context":c,"start":null,"vertex":0})
        )
        .is_err()
    );
    let row = edit(
        &mut b,
        json!({"operation":"begin","context":c,"start":["60000","1000"],"tolerance_um":2000}),
    )
    .unwrap();
    let old=edit(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"pointer","point":["62000","11000"]}})).unwrap();
    assert_eq!(old["coordinate"], "10000");
    let new=edit(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"coordinate","value":"12000"}})).unwrap();
    assert!(edit(&mut b, json!({"operation":"commit","token":old["token"]})).is_err());
    assert!(edit(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"coordinate","value":"invalid"}})).is_err());
    assert!(edit(&mut b, json!({"operation":"commit","token":new["token"]})).is_err());
    action(&mut b, "placement.cancel");
    assert_eq!(snap(&b)["scene"], before["scene"]);
    assert_eq!(snap(&b)["revision"], before["revision"]);
    let mut foreign = c.clone();
    foreign["view"] = ViewId::new(2).unwrap().to_string().into();
    assert!(
        edit(
            &mut b,
            json!({"operation":"begin","context":foreign,"start":null})
        )
        .is_err()
    );
}

#[test]
fn mixed_wire_cable_span_groups_and_cable_inspector_keep_real_connections_and_exact_history() {
    let (_dir, mut b) = setup();
    let cable = connected(&mut b);
    let s = begin(&mut b);
    let mut v = input();
    v["source"] = AnchorId::new(31).unwrap().to_string().into();
    v["destination"] = AnchorId::new(32).unwrap().to_string().into();
    let row = preview(&mut b, &s, v);
    commit(&mut b, &row).unwrap();
    let before = snap(&b);
    let wire = before["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["target"]["kind"] == "route")
        .unwrap()["target"]
        .clone();
    let mut c = context(&b);
    c["selection"] = json!([cable, wire]);
    c["route_segments"] = json!({wire["id"].as_str().unwrap():[0]});
    c["cable_segments"] = json!({cable["id"].as_str().unwrap():[0]});
    let row=edit(&mut b,json!({"operation":"begin","context":c,"start":["60000","0"],"reference":format!("cable:{}",cable["id"].as_str().unwrap()),"tolerance_um":1000})).unwrap();
    assert_eq!(row["group_count"], 2);
    let old=edit(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"position","point":["0","10000"]}})).unwrap();
    let new=edit(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"position","point":["0","15000"]}})).unwrap();
    assert_eq!(new["scene"].as_array().unwrap().len(), 2);
    assert_eq!(snap(&b)["scene"], before["scene"]);
    assert!(edit(&mut b, json!({"operation":"commit","token":old["token"]})).is_err());
    edit(&mut b, json!({"operation":"commit","token":new["token"]})).unwrap();
    let moved = snap(&b);
    assert_ne!(moved["scene"], before["scene"]);
    assert_eq!(moved["objects"], before["objects"]);
    action(&mut b, "document.undo");
    assert_eq!(snap(&b)["scene"], before["scene"]);
    action(&mut b, "document.redo");
    assert_eq!(snap(&b)["scene"], moved["scene"]);
    let c = selected(&b, &cable);
    let properties =
        call(&mut b, json!({"type":"inspect","context":c})).unwrap()["properties"].clone();
    assert!(
        properties
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["key"] == "drawing_colour" && r["editable"] == true)
    );
    call(&mut b,json!({"type":"edit_appearance","context":c,"changes":{"drawing_colour":"#e03070","stroke_width":"750","line_pattern":"dash_dot"}})).unwrap();
    let styled = snap(&b);
    let row = styled["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["target"] == cable)
        .unwrap();
    assert_eq!(row["colour"], "#e03070");
    assert_eq!(row["width"], 0.75);
    assert_eq!(row["line_pattern"], "dash_dot");
    assert_eq!(styled["objects"], moved["objects"]);
    action(&mut b, "document.undo");
    assert_eq!(snap(&b)["scene"], moved["scene"]);
}
