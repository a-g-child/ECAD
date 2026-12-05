//! Pointer cable intent stays typed, transient and revision-bound inside the ordinary wire tool.
use ecad_adapters::*;
use ecad_app::*;
use ecad_bridge::{DesktopBridge, Request};
use ecad_domain::*;
use serde_json::{Value, json};
use std::sync::Arc;
#[path = "../../ecad-adapters/tests/connectors/fixtures.rs"]
#[allow(dead_code)]
mod fixtures;
#[path = "../../ecad-adapters/tests/symbols/support.rs"]
#[allow(dead_code)]
mod support;
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn context(b: &DesktopBridge) -> Value {
    let s = snap(b);
    json!({"revision":s["revision"],"view":s["views"][0]["id"],"sheet":s["sheets"][0]["id"],"selection":[],"focus":"canvas"})
}
fn call(b: &mut DesktopBridge, v: Value) -> Result<Value, ecad_bridge::BridgeError> {
    b.handle(serde_json::from_value::<Request>(v).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn setup() -> (tempfile::TempDir, DesktopBridge) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cable.json");
    let mut p = fixtures::fixture();
    p.insert_symbol_representation(support::representation(
        3,
        2,
        DrawingPoint { x: 200000, y: 0 },
    ))
    .unwrap();
    std::fs::write(&path, encode_project(&p).unwrap()).unwrap();
    (dir, DesktopBridge::from_path(&path).unwrap())
}
fn begin(b: &mut DesktopBridge) -> String {
    let c = context(b);
    call(
        b,
        json!({"type":"wire","request":{"operation":"begin","context":c}}),
    )
    .unwrap()["wire"]["session"]
        .as_str()
        .unwrap()
        .into()
}
fn input() -> Value {
    json!({"source":null,"destination":null,"points":[],"origin":null,"cursor":{"grid":{"enabled":false,"spacing":"5000"},"x":"100000","y":"0","exact":false,"suppressed":false,"candidate":null,"tolerance_um":1000},"vertical_first":false,"choice":null})
}
fn preview(b: &mut DesktopBridge, s: &str, v: Value) -> Value {
    call(
        b,
        json!({"type":"wire","request":{"operation":"preview","session":s,"placement":v}}),
    )
    .unwrap()["wire"]
        .clone()
}
fn commit(b: &mut DesktopBridge, row: &Value) -> Result<Value, ecad_bridge::BridgeError> {
    let n = snap(b)["next_input"].clone();
    call(
        b,
        json!({"type":"wire","request":{"operation":"commit","token":row["token"],"input":n}}),
    )
}
#[test]
fn cable_pointer_preview_does_not_mutate_and_commits_one_cable_with_stable_core_ids() {
    let (_dir, mut b) = setup();
    let before = snap(&b);
    let s = begin(&mut b);
    let mut v = input();
    v["destination_symbol"] = fixtures::sid(1).to_string().into();
    let hover = preview(&mut b, &s, v.clone());
    assert_eq!(hover["connector"]["kind"], "cable_connector");
    assert_eq!(hover["valid"], false);
    assert_eq!(snap(&b)["revision"], before["revision"]);
    v["source_connector"] = fixtures::sid(1).to_string().into();
    v["destination_symbol"] = fixtures::sid(2).to_string().into();
    let a = preview(&mut b, &s, v.clone());
    let next = preview(&mut b, &s, v);
    assert_eq!(next["valid"], true);
    assert_eq!(a["scene"], next["scene"]);
    assert_eq!(snap(&b)["revision"], before["revision"]);
    assert!(commit(&mut b, &a).is_err());
    commit(&mut b, &next).unwrap();
    let after = snap(&b);
    assert_eq!(
        after["scene"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["cable_symbols"].is_array())
            .count(),
        1
    );
    assert!(commit(&mut b, &next).is_err());
    let c = context(&b);
    let n = snap(&b)["next_input"].clone();
    call(
        &mut b,
        json!({"type":"action","context":c,"action":"document.undo","input":n}),
    )
    .unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
    let c = context(&b);
    let n = snap(&b)["next_input"].clone();
    call(
        &mut b,
        json!({"type":"action","context":c,"action":"document.redo","input":n}),
    )
    .unwrap();
    assert_eq!(snap(&b)["scene"], after["scene"]);
    // Repeating the same physical attachment cannot allocate another cable or change its map.
    let s = begin(&mut b);
    let mut v = input();
    v["source_connector"] = fixtures::sid(2).to_string().into();
    v["destination_symbol"] = fixtures::sid(1).to_string().into();
    let row = preview(&mut b, &s, v);
    commit(&mut b, &row).unwrap();
    assert_eq!(snap(&b)["objects"], after["objects"]);
}
#[test]
fn mixed_cable_pin_targets_are_blocked_without_creating_a_bus_and_normal_wires_still_work() {
    let (_dir, mut b) = setup();
    let before = snap(&b);
    let s = begin(&mut b);
    let mut v = input();
    v["source_connector"] = fixtures::sid(1).to_string().into();
    v["destination"] = AnchorId::new(31).unwrap().to_string().into();
    let row = preview(&mut b, &s, v);
    assert_eq!(row["valid"], false);
    assert!(row["message"].as_str().unwrap().contains("fan-out"));
    assert!(commit(&mut b, &row).is_err());
    let mut v = input();
    v["source"] = AnchorId::new(31).unwrap().to_string().into();
    v["destination_symbol"] = fixtures::sid(1).to_string().into();
    let row = preview(&mut b, &s, v);
    assert_eq!(row["valid"], false);
    assert_eq!(row["connector"]["available"], false);
    assert_eq!(snap(&b)["revision"], before["revision"]);
    let mut v = input();
    v["source"] = AnchorId::new(31).unwrap().to_string().into();
    v["destination"] = AnchorId::new(32).unwrap().to_string().into();
    let row = preview(&mut b, &s, v);
    assert_eq!(row["valid"], true);
    assert_eq!(row["cable"], false);
    commit(&mut b, &row).unwrap();
}
#[test]
fn cancelled_cable_and_old_tokens_leave_the_document_unchanged() {
    let (_dir, mut b) = setup();
    let before = snap(&b);
    let s = begin(&mut b);
    let mut v = input();
    v["source_connector"] = fixtures::sid(1).to_string().into();
    v["destination_symbol"] = fixtures::sid(2).to_string().into();
    let row = preview(&mut b, &s, v);
    let c = context(&b);
    let n = snap(&b)["next_input"].clone();
    call(
        &mut b,
        json!({"type":"action","action":"placement.cancel","context":c,"input":n}),
    )
    .unwrap();
    assert!(commit(&mut b, &row).is_err());
    assert_eq!(snap(&b)["revision"], before["revision"]);
    assert_eq!(snap(&b)["objects"], before["objects"]);
}
#[test]
fn moving_off_a_valid_cable_target_invalidates_the_closed_proposal() {
    let (_dir, mut b) = setup();
    let before = snap(&b);
    let s = begin(&mut b);
    let mut v = input();
    v["source_connector"] = fixtures::sid(1).to_string().into();
    v["destination_symbol"] = fixtures::sid(2).to_string().into();
    let valid = preview(&mut b, &s, v);
    assert_eq!(valid["valid"], true);
    let mut v = input();
    v["source_connector"] = fixtures::sid(1).to_string().into();
    v["cursor"]["x"] = "500000".into();
    v["cursor"]["y"] = "500000".into();
    let invalid = preview(&mut b, &s, v);
    assert_eq!(invalid["valid"], false);
    assert!(commit(&mut b, &valid).is_err());
    assert!(commit(&mut b, &invalid).is_err());
    assert_eq!(snap(&b)["revision"], before["revision"]);
}
#[test]
fn nearby_ports_resolve_as_cable_targets_and_foreign_views_invalidate_the_proposal() {
    let (_dir, mut b) = setup();
    let s = begin(&mut b);
    let hover = preview(&mut b, &s, input());
    assert_eq!(hover["connector"]["kind"], "cable_connector");
    assert_eq!(
        hover["connector"]["target"]["id"],
        fixtures::sid(2).to_string()
    );
    let mut v = input();
    v["cursor"]["suppressed"] = true.into();
    let unsnapped = preview(&mut b, &s, v);
    assert_eq!(unsnapped["cable"], false);
    let mut v = input();
    v["source_connector"] = fixtures::sid(1).to_string().into();
    let ready = preview(&mut b, &s, v.clone());
    assert_eq!(ready["valid"], true);
    v["destination_symbol"] = fixtures::sid(11).to_string().into();
    assert!(
        call(
            &mut b,
            json!({"type":"wire","request":{"operation":"preview","session":s,"placement":v}})
        )
        .is_err()
    );
    assert!(commit(&mut b, &ready).is_err());
}

#[path = "cable_paths/editing.rs"]
mod path_editing;
