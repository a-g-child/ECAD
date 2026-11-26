//! Unfinished drafts never cross the strict immutable-publication boundary.
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn ctx(b: &DesktopBridge) -> Value {
    let s = snap(b);
    json!({"revision":s["revision"],"editor":s["symbol_editor"]["revision"],"selection":[],"focus":"canvas"})
}
fn call(b: &mut DesktopBridge, mut r: Value) -> Result<Value, ecad_bridge::BridgeError> {
    if r["type"] == "symbol_library" {
        r["request"]["input"] = snap(b)["next_input"].clone();
    } else if r["type"] != "symbol_actions" {
        r["input"] = snap(b)["next_input"].clone();
    }
    b.handle(serde_json::from_value::<Request>(r).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(b: &mut DesktopBridge, a: &str) -> Result<Value, ecad_bridge::BridgeError> {
    let c = ctx(b);
    call(b, json!({"type":"action","action":a,"context":c}))
}
fn edit(b: &mut DesktopBridge, e: Value) {
    let c = ctx(b);
    call(b, json!({"type":"symbol_edit","context":c,"edit":e})).unwrap();
}
#[test]
fn blank_new_stays_retained_and_cannot_publish_until_all_issues_are_fixed() {
    let mut b = DesktopBridge::demo().unwrap();
    let before = snap(&b);
    action(&mut b, "symbol.new").unwrap();
    let blank = snap(&b);
    assert_eq!(blank["symbol_editor"]["pins"], json!([]));
    assert_eq!(blank["symbol_editor"]["artwork"], json!([]));
    assert_eq!(
        blank["symbol_editor"]["issues"].as_array().unwrap().len(),
        2
    );
    let c = ctx(&b);
    let availability = call(&mut b, json!({"type":"symbol_actions","context":c})).unwrap();
    assert_eq!(availability["symbol_actions"]["document.save"], false);
    assert!(action(&mut b, "symbol.save").is_err());
    assert_eq!(snap(&b)["symbol_editor"], blank["symbol_editor"]);
    edit(
        &mut b,
        json!({"kind":"ellipse","start":["0","0"],"end":["10000","5000"]}),
    );
    edit(
        &mut b,
        json!({"kind":"add_pin","label":"","position":["0","0"]}),
    );
    let s = snap(&b);
    let pin = s["symbol_editor"]["pins"][0]["id"].clone();
    assert_eq!(s["symbol_editor"]["issues"][0]["pin"], pin);
    edit(
        &mut b,
        json!({"kind":"properties","name":"","pin":pin,"position":["0","0"],"label":"1"}),
    );
    assert_eq!(snap(&b)["symbol_editor"]["issues"][0]["field"], "name");
    assert!(action(&mut b, "symbol.save").is_err());
    edit(&mut b, json!({"kind":"properties","name":"Complete"}));
    action(&mut b, "symbol.save").unwrap();
    assert_eq!(snap(&b)["symbol_editor"]["issues"], json!([]));
    assert_eq!(snap(&b)["symbol_editor"]["dirty"], false);
    let saved = snap(&b)["symbol_editor"].clone();
    let mut c = ctx(&b);
    c["symbol_selections"] = json!([
        {"kind":"pin","id":pin},{"kind":"artwork","id":saved["artwork"][0]["id"]}
    ]);
    call(
        &mut b,
        json!({"type":"action","action":"drawing.selection.delete","context":c}),
    )
    .unwrap();
    assert_eq!(
        snap(&b)["symbol_editor"]["issues"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert!(action(&mut b, "symbol.save").is_err());
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["symbol_editor"]["artwork"], saved["artwork"]);
    assert_eq!(snap(&b)["symbol_editor"]["dirty"], false);
    assert_eq!(snap(&b)["scene"], before["scene"]);
}
#[test]
fn library_new_is_blank_and_failed_publication_never_creates_a_library_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("symbols.json");
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_symbol_store(&file).unwrap();
    let c = ctx(&b);
    call(&mut b,json!({"type":"symbol_library","request":{"operation":"mutate","action":"library.symbols.new","context":c,"values":{}}})).unwrap();
    let blank = snap(&b);
    assert_eq!(blank["symbol_editor"]["artwork"], json!([]));
    let c = ctx(&b);
    assert!(call(&mut b,json!({"type":"symbol_library","request":{"operation":"mutate","action":"symbol.library.publish","context":c,"values":{}}})).is_err());
    assert!(!file.exists());
    assert_eq!(snap(&b)["symbol_editor"], blank["symbol_editor"]);
    action(&mut b, "symbol.new").unwrap();
    assert_eq!(snap(&b)["symbol_tabs"].as_array().unwrap().len(), 2);
    assert!(b.is_dirty());
}
