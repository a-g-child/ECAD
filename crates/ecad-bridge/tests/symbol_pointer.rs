//! Retained symbol previews, lifecycle protection and one closed-placement commit.
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn ctx(b: &DesktopBridge) -> Value {
    let s = snap(b);
    json!({"revision":s["revision"],"selection":[],"view":s["views"][0]["id"],"sheet":s["sheets"][0]["id"],"focus":"canvas"})
}
fn call(b: &mut DesktopBridge, mut r: Value) -> Result<Value, ecad_bridge::BridgeError> {
    if matches!(
        r["type"].as_str(),
        Some("action" | "commit_symbol" | "new_project")
    ) {
        r["input"] = snap(b)["next_input"].clone();
    }
    b.handle(serde_json::from_value::<Request>(r).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(b: &mut DesktopBridge, id: &str) -> Value {
    let c = ctx(b);
    call(b, json!({"type":"action","context":c,"action":id})).unwrap()
}
fn begin(b: &mut DesktopBridge) -> Value {
    let c = ctx(b);
    call(b,json!({"type":"begin_symbol","context":c,"device":null,"designation":"-POINTER","position":["20000","20000"]})).unwrap()["symbol_placement"].clone()
}
fn preview(
    b: &mut DesktopBridge,
    row: &Value,
    x: &str,
    text: &str,
    exact: bool,
) -> Result<Value, ecad_bridge::BridgeError> {
    call(b,json!({"type":"preview_symbol","session":row["session"],"placement":{"text":text,"x":x,"y":"20000","exact":exact,"suppressed":false,"candidate":null,"tolerance_um":5000}})).map(|r|r["symbol_placement"].clone())
}
#[test]
fn previews_allocate_once_reuse_ids_snap_and_commit_only_latest_complete_candidate() {
    let mut b = DesktopBridge::demo().unwrap();
    let before = snap(&b);
    let draft = begin(&mut b);
    let first = preview(&mut b, &draft, "21700", "-POINTER", false).unwrap();
    assert_eq!(first["x"], "20000");
    assert_eq!(first["snap"], "Grid");
    let final_row = preview(&mut b, &draft, "51001", "-POINTER", true).unwrap();
    assert_eq!(first["scene"][0]["target"], final_row["scene"][0]["target"]);
    assert_eq!(snap(&b)["scene"], before["scene"]);
    assert_eq!(snap(&b)["revision"], before["revision"]);
    assert!(
        call(
            &mut b,
            json!({"type":"commit_symbol","token":first["token"]})
        )
        .is_err()
    );
    call(
        &mut b,
        json!({"type":"commit_symbol","token":final_row["token"]}),
    )
    .unwrap();
    let committed = snap(&b);
    assert!(
        committed["scene"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["shape"] == "symbol" && r["points"] == json!([[51.001, 20.0]]))
    );
    action(&mut b, "document.undo");
    assert_eq!(snap(&b)["scene"], before["scene"]);
    action(&mut b, "document.redo");
    assert_eq!(snap(&b)["scene"], committed["scene"]);
}
#[test]
fn invalid_updates_cancel_and_lifecycle_guards_never_commit_old_geometry_or_equipment() {
    let mut b = DesktopBridge::demo().unwrap();
    let before = snap(&b);
    let draft = begin(&mut b);
    let valid = preview(&mut b, &draft, "30000", "-POINTER", true).unwrap();
    assert!(preview(&mut b, &draft, "40000", " ", true).is_err());
    assert!(
        call(
            &mut b,
            json!({"type":"commit_symbol","token":valid["token"]})
        )
        .is_err()
    );
    let c = ctx(&b);
    assert!(
        call(
            &mut b,
            json!({"type":"new_project","context":c,"discard":true})
        )
        .is_err()
    );
    assert!(
        b.save_as(&tempfile::tempdir().unwrap().path().join("blocked.json"))
            .is_err()
    );
    action(&mut b, "placement.cancel");
    assert!(preview(&mut b, &draft, "50000", "-POINTER", true).is_err());
    assert_eq!(snap(&b)["scene"], before["scene"]);
    assert_eq!(snap(&b)["revision"], before["revision"]);
    let next = begin(&mut b);
    assert_ne!(draft["session"], next["session"]);
    let row = preview(&mut b, &next, "30000", "-POINTER", true).unwrap();
    assert_ne!(row["scene"][0]["target"], valid["scene"][0]["target"]);
}

#[test]
fn repeated_new_device_placements_allocate_distinct_symbols_devices_and_real_terminals() {
    let mut b = DesktopBridge::demo().unwrap();
    let before = snap(&b);
    let first = begin(&mut b);
    let first = preview(&mut b, &first, "20000", "-REPEAT1", true).unwrap();
    call(
        &mut b,
        json!({"type":"commit_symbol","token":first["token"]}),
    )
    .unwrap();
    let once = snap(&b);
    let second = begin(&mut b);
    let second = preview(&mut b, &second, "50000", "-REPEAT2", true).unwrap();
    assert_ne!(first["scene"][0]["target"], second["scene"][0]["target"]);
    assert!(
        call(
            &mut b,
            json!({"type":"commit_symbol","token":first["token"]})
        )
        .is_err()
    );
    call(
        &mut b,
        json!({"type":"commit_symbol","token":second["token"]}),
    )
    .unwrap();
    let after = snap(&b);
    for (kind, extra) in [("device", 2), ("terminal", 4), ("symbol", 2), ("anchor", 4)] {
        let count = |s: &Value| {
            s["objects"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|r| r["target"]["kind"] == kind)
                .count()
        };
        assert_eq!(count(&after), count(&before) + extra);
    }
    action(&mut b, "document.undo");
    assert_eq!(snap(&b)["scene"], once["scene"]);
    action(&mut b, "document.undo");
    assert_eq!(snap(&b)["scene"], before["scene"]);
}
