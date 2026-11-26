//! Existing local geometry uses captured targets, transient candidates and closed exact commits.
#[path = "support/symbol_fixture.rs"]
mod fixture;
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn ctx(b: &DesktopBridge, selection: Value) -> Value {
    let s = snap(b);
    json!({"revision":s["revision"],"editor":s["symbol_editor"]["revision"],"selection":[],"symbol_selection":selection,"focus":"canvas"})
}
fn call(b: &mut DesktopBridge, mut r: Value) -> Result<Value, ecad_bridge::BridgeError> {
    if r["type"] != "symbol_preview" {
        r["input"] = snap(b)["next_input"].clone();
    }
    b.handle(serde_json::from_value::<Request>(r).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(b: &mut DesktopBridge, id: &str) {
    let context = ctx(b, Value::Null);
    call(b, json!({"type":"action","action":id,"context":context})).unwrap();
}
#[test]
fn pin_and_path_drags_validate_captured_selection_and_commit_only_latest_valid_geometry() {
    let mut b = DesktopBridge::demo().unwrap();
    let s = snap(&b);
    call(&mut b, json!({"type":"action","action":"symbol.new","context":{"revision":s["revision"],"selection":[],"focus":"canvas"}})).unwrap();
    fixture::seed(&mut b);
    let initial = snap(&b);
    let pin = initial["symbol_editor"]["pins"][0]["id"].clone();
    let selection = json!({"kind":"pin","id":pin});
    let c = ctx(&b, selection.clone());
    call(
        &mut b,
        json!({"type":"symbol_pending","context":c,"pending":false,"gesture":true}),
    )
    .unwrap();
    let edit = json!({"kind":"pin_position","pin":pin,"position":["-8000","9000"]});
    let wrong = ctx(&b, json!({"kind":"path","index":0}));
    assert!(
        call(
            &mut b,
            json!({"type":"symbol_preview","context":wrong,"edit":edit})
        )
        .is_err()
    );
    let c = ctx(&b, selection);
    let proposal = call(
        &mut b,
        json!({"type":"symbol_preview","context":c,"edit":edit}),
    )
    .unwrap()["symbol_primitive"]
        .clone();
    assert_eq!(snap(&b)["symbol_editor"], initial["symbol_editor"]);
    assert_eq!(
        proposal["pins"][pin.as_str().unwrap()],
        json!(["-8000", "9000"])
    );
    call(
        &mut b,
        json!({"type":"commit_symbol_primitive","token":proposal["token"]}),
    )
    .unwrap();
    let moved = snap(&b);
    assert_eq!(moved["revision"], initial["revision"]);
    assert_eq!(
        moved["symbol_editor"]["strokes"],
        initial["symbol_editor"]["strokes"]
    );
    action(&mut b, "document.undo");
    assert_eq!(
        snap(&b)["symbol_editor"]["pins"],
        initial["symbol_editor"]["pins"]
    );
    action(&mut b, "document.redo");
    assert_eq!(
        snap(&b)["symbol_editor"]["pins"],
        moved["symbol_editor"]["pins"]
    );
    let moved = snap(&b);

    let c = ctx(&b, json!({"kind":"path","index":0}));
    call(
        &mut b,
        json!({"type":"symbol_pending","context":c,"pending":false,"gesture":true}),
    )
    .unwrap();
    let points = json!([
        ["1000", "1000"],
        ["23000", "2000"],
        ["23000", "12000"],
        ["3000", "12000"],
        ["1000", "1000"]
    ]);
    let proposal = call(&mut b,json!({"type":"symbol_preview","context":c,"edit":{"kind":"path_geometry","path":0,"points":points}})).unwrap()["symbol_primitive"].clone();
    assert_eq!(snap(&b)["symbol_editor"], moved["symbol_editor"]);
    // Invalid candidates invalidate previously valid tokens without losing state or redo.
    assert!(call(&mut b,json!({"type":"symbol_preview","context":c,"edit":{"kind":"path_geometry","path":0,"points":[["0","0"],["0","0"]]}})).is_err());
    assert!(
        call(
            &mut b,
            json!({"type":"commit_symbol_primitive","token":proposal["token"]})
        )
        .is_err()
    );
    assert_eq!(snap(&b)["symbol_editor"], moved["symbol_editor"]);
    let latest = call(&mut b,json!({"type":"symbol_preview","context":c,"edit":{"kind":"path_geometry","path":0,"points":points}})).unwrap()["symbol_primitive"].clone();
    call(
        &mut b,
        json!({"type":"commit_symbol_primitive","token":latest["token"]}),
    )
    .unwrap();
    assert_eq!(snap(&b)["symbol_editor"]["strokes"][0], points);
    assert!(
        call(
            &mut b,
            json!({"type":"commit_symbol_primitive","token":latest["token"]})
        )
        .is_err()
    );
    action(&mut b, "document.undo");
    assert_eq!(
        snap(&b)["symbol_editor"]["strokes"],
        initial["symbol_editor"]["strokes"]
    );
    action(&mut b, "document.redo");
    assert_eq!(snap(&b)["symbol_editor"]["strokes"][0], points);
    // A stale captured revision cannot substitute a new target after editing.
    assert!(call(&mut b,json!({"type":"symbol_preview","context":c,"edit":{"kind":"path_geometry","path":0,"points":points}})).is_err());
}

#[test]
fn symbol_grid_actions_are_transient_and_snapped_previews_keep_exact_history() {
    let mut b = DesktopBridge::demo().unwrap();
    let s = snap(&b);
    call(&mut b,json!({"type":"action","action":"symbol.new","context":{"revision":s["revision"],"selection":[],"focus":"canvas"}})).unwrap();
    fixture::seed(&mut b);
    let before = snap(&b);
    action(&mut b, "drawing.grid.toggle");
    action(&mut b, "drawing.grid.settings");
    assert_eq!(snap(&b)["symbol_editor"], before["symbol_editor"]);
    let pin = before["symbol_editor"]["pins"][0]["id"].clone();
    let c = ctx(&b, json!({"kind":"pin","id":pin}));
    call(
        &mut b,
        json!({"type":"symbol_pending","context":c,"pending":false,"gesture":true}),
    )
    .unwrap();
    let p=call(&mut b,json!({"type":"symbol_preview","context":c,"edit":{"kind":"pin_position","pin":pin,"position":["3100","-1100"],"pointer_grid":[{"field":"position","capture":{"grid":{"enabled":true,"spacing":"2000"},"tolerance_um":1500,"suppressed":false}}]}})).unwrap()["symbol_primitive"].clone();
    assert_eq!(p["pins"][pin.as_str().unwrap()], json!(["4000", "-2000"]));
    call(
        &mut b,
        json!({"type":"commit_symbol_primitive","token":p["token"]}),
    )
    .unwrap();
    let after = snap(&b)["symbol_editor"].clone();
    action(&mut b, "document.undo");
    assert_eq!(
        snap(&b)["symbol_editor"]["pins"],
        before["symbol_editor"]["pins"]
    );
    action(&mut b, "document.redo");
    assert_eq!(snap(&b)["symbol_editor"]["pins"], after["pins"]);
    assert_eq!(snap(&b)["revision"], before["revision"]);
}
