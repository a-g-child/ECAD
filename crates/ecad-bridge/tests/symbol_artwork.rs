//! Rich artwork travels as exact values and group proposals retain their captured targets.
#[path = "support/symbol_fixture.rs"]
mod fixture;
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn context(b: &DesktopBridge, targets: Value) -> Value {
    let s = snap(b);
    json!({"revision":s["revision"],"editor":s["symbol_editor"]["revision"],"selection":[],"symbol_selections":targets,"focus":"canvas"})
}
fn call(b: &mut DesktopBridge, mut r: Value) -> Result<Value, ecad_bridge::BridgeError> {
    if r["type"] != "symbol_preview" {
        r["input"] = snap(b)["next_input"].clone();
    }
    b.handle(serde_json::from_value::<Request>(r).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn edit(b: &mut DesktopBridge, e: Value) {
    let c = context(b, json!([]));
    call(b, json!({"type":"symbol_edit","context":c,"edit":e})).unwrap();
}
fn action(b: &mut DesktopBridge, a: &str) {
    let c = context(b, json!([]));
    call(b, json!({"type":"action","action":a,"context":c})).unwrap();
}
#[test]
fn identified_mixed_preview_is_transient_exact_and_cannot_commit_after_another_edit() {
    let mut b = DesktopBridge::demo().unwrap();
    action(&mut b, "symbol.new");
    fixture::seed(&mut b);
    edit(
        &mut b,
        json!({"kind":"ellipse","start":["1000","2000"],"end":["5000","6000"]}),
    );
    edit(
        &mut b,
        json!({"kind":"text","position":["9000","10000"],"content":"Signal {literal}\n第二行"}),
    );
    let mut text = snap(&b)["symbol_editor"]["artwork"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["shape"]["kind"] == "text")
        .unwrap()
        .clone();
    text["shape"]["format"] =
        json!({"bold":false,"italic":true,"horizontal":"center","vertical":"middle"});
    text["shape"]["height"] = json!("3500");
    edit(
        &mut b,
        json!({"kind":"artwork","id":text["id"],"shape":text["shape"]}),
    );
    let before = snap(&b)["symbol_editor"].clone();
    assert!(before["artwork"].as_array().unwrap().contains(&text));
    let pin = before["pins"][0]["id"].clone();
    let ellipse = before["artwork"]
        .as_array()
        .unwrap()
        .iter()
        .position(|a| a["shape"]["kind"] == "ellipse")
        .unwrap();
    let selection =
        json!([{ "kind":"artwork","id":before["artwork"][ellipse]["id"]},{"kind":"pin","id":pin}]);
    let c = context(&b, selection);
    call(
        &mut b,
        json!({"type":"symbol_pending","context":c,"pending":false,"gesture":true}),
    )
    .unwrap();
    let proposal = call(&mut b,json!({"type":"symbol_preview","context":c,"edit":{"kind":"arrange","operation":"move","values":["1000","-2000"]}})).unwrap()["symbol_primitive"].clone();
    assert_eq!(snap(&b)["symbol_editor"], before);
    assert_eq!(
        proposal["artwork"][ellipse]["shape"]["a"],
        json!(["2000", "0"])
    );
    assert!(proposal["artwork"].as_array().unwrap().contains(&text));
    call(
        &mut b,
        json!({"type":"commit_symbol_primitive","token":proposal["token"]}),
    )
    .unwrap();
    let moved = snap(&b)["symbol_editor"].clone();
    action(&mut b, "document.undo");
    assert_eq!(snap(&b)["symbol_editor"]["artwork"], before["artwork"]);
    assert_eq!(snap(&b)["symbol_editor"]["pins"], before["pins"]);
    action(&mut b, "document.redo");
    assert_eq!(snap(&b)["symbol_editor"]["artwork"], moved["artwork"]);
    assert!(
        call(
            &mut b,
            json!({"type":"commit_symbol_primitive","token":proposal["token"]})
        )
        .is_err()
    );
    assert!(call(&mut b,json!({"type":"symbol_edit","context":c,"edit":{"kind":"arrange","operation":"move","values":["1","0"]}})).is_err());
    let current = context(
        &b,
        json!([{ "kind":"artwork","id":"0000000000000000000000000000ffffff"}]),
    );
    assert!(call(&mut b,json!({"type":"symbol_preview","context":current,"edit":{"kind":"arrange","operation":"move","values":["1","0"]}})).is_err());
    assert_eq!(snap(&b)["symbol_editor"]["artwork"], moved["artwork"]);
}
#[test]
fn pin_properties_are_atomic_and_never_move_the_electrical_connection_point() {
    let mut b = DesktopBridge::demo().unwrap();
    action(&mut b, "symbol.new");
    fixture::seed(&mut b);
    let before = snap(&b)["symbol_editor"].clone();
    let pin = before["pins"][0].clone();
    edit(
        &mut b,
        json!({"kind":"properties","name":before["name"],"pin":pin["id"],"position":pin["position"],"facing":"up","lead_length":"3000"}),
    );
    let after = snap(&b)["symbol_editor"].clone();
    assert_eq!(after["pins"][0]["position"], pin["position"]);
    assert_eq!(after["pins"][0]["facing"], "up");
    assert_eq!(after["pins"][0]["lead_length"], "3000");
    let mut c = context(&b, json!([]));
    c["focus"] = json!("tree");
    call(
        &mut b,
        json!({"type":"symbol_pending","context":c,"pending":true,"gesture":false}),
    )
    .unwrap();
    assert!(call(&mut b, json!({"type":"symbol_edit","context":c,"edit":{"kind":"properties","name":"Should not change","pin":pin["id"],"position":pin["position"],"facing":"sideways","lead_length":"3000"}})).is_err());
    assert_eq!(snap(&b)["symbol_editor"], after);
    call(
        &mut b,
        json!({"type":"symbol_pending","context":c,"pending":false,"gesture":false}),
    )
    .unwrap();
    action(&mut b, "document.undo");
    assert_eq!(snap(&b)["symbol_editor"]["pins"], before["pins"]);
}

#[test]
fn pin_graphics_and_label_pointer_preview_are_exact_and_do_not_move_the_connector() {
    let mut b = DesktopBridge::demo().unwrap();
    action(&mut b, "symbol.new");
    fixture::seed(&mut b);
    let before = snap(&b)["symbol_editor"].clone();
    // Fixture pin IDs are random and projected in identity order. Choose the
    // left connector explicitly rather than assuming it sorts first.
    let pin_index = before["pins"]
        .as_array()
        .unwrap()
        .iter()
        .position(|p| p["label"] == "1")
        .unwrap();
    let pin = before["pins"][pin_index].clone();
    edit(
        &mut b,
        json!({"kind":"properties","name":before["name"],"pin":pin["id"],"position":pin["position"],"marker":"square","label_offset":["3000","-2000"]}),
    );
    let style = snap(&b)["symbol_editor"].clone();
    assert_eq!(style["pins"][pin_index]["position"], pin["position"]);
    assert_eq!(style["pins"][pin_index]["marker"], "square");
    let c = context(&b, json!([{ "kind":"pin","id":pin["id"] }]));
    call(
        &mut b,
        json!({"type":"symbol_pending","context":c,"pending":false,"gesture":true}),
    )
    .unwrap();
    let edit = json!({"kind":"pin_label_position","pin":pin["id"],"position":["-1800","9100"],"pointer_grid":[{"field":"position","capture":{"grid":{"enabled":true,"spacing":"1000"},"tolerance_um":500,"suppressed":false}}]});
    let preview = call(
        &mut b,
        json!({"type":"symbol_preview","context":c,"edit":edit}),
    )
    .unwrap()["symbol_primitive"]
        .clone();
    assert_eq!(snap(&b)["symbol_editor"], style);
    assert_eq!(preview["pin_rows"][pin_index]["position"], pin["position"]);
    assert_eq!(
        preview["pin_rows"][pin_index]["label_offset"],
        json!(["3000", "4000"])
    ); // absolute (-2,9), relative to (-5,5)
    call(
        &mut b,
        json!({"type":"commit_symbol_primitive","token":preview["token"]}),
    )
    .unwrap();
    assert_eq!(
        snap(&b)["symbol_editor"]["pins"][pin_index]["label_offset"],
        json!(["3000", "4000"])
    );
    action(&mut b, "document.undo");
    assert_eq!(snap(&b)["symbol_editor"]["pins"], style["pins"]);
    action(&mut b, "document.redo");
    let revision = snap(&b)["symbol_editor"]["revision"].clone();
    let c = context(&b, json!([]));
    assert!(call(&mut b,json!({"type":"symbol_edit","context":c,"edit":{"kind":"properties","name":before["name"],"pin":pin["id"],"position":pin["position"],"marker":"invalid"}})).is_err());
    assert_eq!(snap(&b)["symbol_editor"]["revision"], revision);
}
