//! Wire previews and sheet deletion exercise real identities, lifecycle guards and document history.
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn ctx(b: &DesktopBridge, selection: Value) -> Value {
    let s = snap(b);
    json!({"revision":s["revision"],"selection":selection,"view":s["views"][0]["id"],"sheet":s["sheets"][0]["id"],"focus":"canvas"})
}
fn call(b: &mut DesktopBridge, mut r: Value) -> Result<Value, ecad_bridge::BridgeError> {
    if r["type"] == "wire" && r["request"]["operation"] == "commit" {
        r["request"]["input"] = snap(b)["next_input"].clone();
    } else if matches!(
        r["type"].as_str(),
        Some("action" | "key" | "new_project" | "activate_editor" | "place_symbol")
    ) {
        r["input"] = snap(b)["next_input"].clone();
    }
    b.handle(serde_json::from_value::<Request>(r).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(b: &mut DesktopBridge, id: &str) -> Result<Value, ecad_bridge::BridgeError> {
    let c = ctx(b, json!([]));
    call(b, json!({"type":"action","action":id,"context":c}))
}
fn setup() -> DesktopBridge {
    let mut b = DesktopBridge::demo().unwrap();
    for (name, x, y) in [("-WIRE-A", "20000", "20000"), ("-WIRE-B", "90000", "40000")] {
        let c = ctx(&b, json!([]));
        call(&mut b,json!({"type":"place_symbol","context":c,"device":null,"designation":name,"position":[x,y],"symbol":null})).unwrap();
    }
    b
}
fn anchor(b: &DesktopBridge, x: f64, y: f64) -> String {
    snap(b)["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| {
            r["shape"] == "anchor"
                && r["points"][0][0].as_f64() == Some(x)
                && r["points"][0][1].as_f64() == Some(y)
        })
        .unwrap()["target"]["id"]
        .as_str()
        .unwrap()
        .into()
}
fn begin(b: &mut DesktopBridge) -> String {
    let c = ctx(b, json!([]));
    call(
        b,
        json!({"type":"wire","request":{"operation":"begin","context":c}}),
    )
    .unwrap()["wire"]["session"]
        .as_str()
        .unwrap()
        .into()
}
fn proposal(b: &mut DesktopBridge, session: &str, choice: Value) -> Value {
    let a = anchor(b, 45., 25.);
    let z = anchor(b, 85., 45.);
    call(b,json!({"type":"wire","request":{"operation":"preview","session":session,"placement":{"source":a,"destination":z,"points":[{"point":["60000","30000"],"vertical_first":false}],"vertical_first":true,"choice":choice,"cursor":{"x":"85000","y":"45000","exact":true,"suppressed":false,"candidate":null,"tolerance_um":0}}}})).unwrap()["wire"].clone()
}
fn commit(b: &mut DesktopBridge, token: Value) -> Result<Value, ecad_bridge::BridgeError> {
    call(
        b,
        json!({"type":"wire","request":{"operation":"commit","token":token}}),
    )
}
fn near(
    b: &mut DesktopBridge,
    session: &str,
    source: Value,
    x: i64,
    y: i64,
    suppressed: bool,
) -> Value {
    call(b,json!({"type":"wire","request":{"operation":"preview","session":session,"placement":{"source":source,"destination":null,"points":[],"vertical_first":false,"choice":null,"cursor":{"x":x.to_string(),"y":y.to_string(),"exact":false,"suppressed":suppressed,"candidate":null,"tolerance_um":2500}}}})).unwrap()["wire"].clone()
}
#[test]
fn blocked_boundary_connection_names_the_terminal_and_subsystem() {
    let mut bridge = DesktopBridge::demo().unwrap();
    let before = snap(&bridge);
    let session = begin(&mut bridge);
    let source = anchor(&bridge, 0., 0.);
    let destination = anchor(&bridge, 100., 0.);
    let error = call(
        &mut bridge,
        json!({"type":"wire","request":{"operation":"preview","session":session,"placement":{
            "source":source,"destination":destination,"points":[],"vertical_first":false,"choice":null,
            "cursor":{"x":"100000","y":"0","exact":true,"suppressed":false,"candidate":null,"tolerance_um":0}
        }}}),
    )
    .unwrap_err();
    assert_eq!(
        error.message,
        "Expose -Sensor:1 on the Conveyor interface to connect."
    );
    assert_eq!(snap(&bridge), before);
}
#[test]
fn connector_magnet_uses_inclusive_real_pin_radius_and_never_connects_on_hover() {
    let mut b = setup();
    let before = snap(&b);
    let session = begin(&mut b);
    let a = anchor(&b, 45., 25.);
    let z = anchor(&b, 85., 45.);
    let start = near(&mut b, &session, Value::Null, 47500, 25000, false);
    assert_eq!(start["connector"]["target"]["id"], a);
    assert_eq!(start["connector"]["position"], json!(["45000", "25000"]));
    assert_eq!(start["valid"], false);
    assert!(commit(&mut b, start["token"].clone()).is_err());
    assert!(near(&mut b, &session, Value::Null, 47501, 25000, false)["connector"].is_null());
    assert!(near(&mut b, &session, Value::Null, 47500, 25000, true)["connector"].is_null());
    let floating = near(&mut b, &session, json!(a), 47500, 25000, false);
    assert!(floating["connector"].is_null());
    assert!(
        floating["scene"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["target"]["id"] == a
                && row["shape"] == "anchor"
                && row["colour"] == "#176ca3"),
        "A real source remains visibly accepted while the other end floats"
    );
    let end = near(&mut b, &session, json!(a), 87500, 45000, false);
    assert_eq!(end["connector"]["target"]["id"], z);
    assert_eq!(end["valid"], true);
    let scene = end["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["target"]["kind"] == "route")
        .unwrap();
    assert_eq!(
        scene["points"].as_array().unwrap().last().unwrap(),
        &json!([85.0, 45.0])
    );
    assert_eq!(snap(&b)["revision"], before["revision"]);
    assert_eq!(snap(&b)["scene"], before["scene"]);
    // Leaving the magnet invalidates the old closed endpoint; a grid coincidence is insufficient.
    assert!(near(&mut b, &session, json!(a), 87501, 45000, false)["connector"].is_null());
    assert!(commit(&mut b, end["token"].clone()).is_err());
}
#[test]
fn connector_magnet_excludes_every_representation_of_the_selected_real_terminal() {
    let mut b = setup();
    let a = anchor(&b, 45., 25.);
    let s = snap(&b);
    let symbol = s["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["label"] == "-WIRE-A" && r["shape"] == "symbol")
        .unwrap();
    let label = s["objects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["target"]["id"] == a)
        .unwrap()["label"]
        .clone();
    let c = ctx(&b, json!([]));
    call(&mut b,json!({"type":"place_symbol","context":c,"device":symbol["symbol"]["device"],"designation":"ignored","position":["130000","20000"],"symbol":symbol["symbol"]["source"]})).unwrap();
    let s = snap(&b);
    let duplicate = s["objects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["target"]["kind"] == "anchor" && r["label"] == label && r["target"]["id"] != a)
        .unwrap();
    let position = s["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["target"] == duplicate["target"])
        .unwrap()["points"][0]
        .clone();
    let session = begin(&mut b);
    let row = near(
        &mut b,
        &session,
        json!(a),
        (position[0].as_f64().unwrap() * 1000.) as i64 + 2000,
        (position[1].as_f64().unwrap() * 1000.) as i64,
        false,
    );
    assert!(row["connector"].is_null());
    // Excluding the duplicate pin still permits an explicitly floating finish.
    assert_eq!(row["valid"], true);
}
#[test]
fn closed_latest_wire_preview_commits_once_and_history_save_reopen_preserve_real_ends() {
    let mut b = setup();
    let before = snap(&b);
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("wire.json");
    b.save_as(&file).unwrap();
    let clean = snap(&b);
    assert!(!b.is_dirty());
    assert_eq!(
        action(&mut b, "drawing.conductor.create").unwrap()["request"],
        "connect_terminals"
    );
    let session = begin(&mut b);
    assert!(b.is_dirty());
    assert_eq!(snap(&b)["dirty"], false);
    assert!(b.save_as(&directory.path().join("blocked.json")).is_err());
    let c = ctx(&b, json!([]));
    assert!(
        call(
            &mut b,
            json!({"type":"new_project","context":c,"discard":true})
        )
        .is_err()
    );
    let old = proposal(&mut b, &session, Value::Null);
    let latest = proposal(&mut b, &session, Value::Null);
    assert_eq!(snap(&b)["scene"], clean["scene"]);
    assert_eq!(snap(&b)["revision"], clean["revision"]);
    assert!(commit(&mut b, old["token"].clone()).is_err());
    let reply = commit(&mut b, latest["token"].clone()).unwrap();
    let selected = reply["select"][0].clone();
    assert_eq!(selected["kind"], "route");
    assert!(commit(&mut b, latest["token"].clone()).is_err());
    let after = snap(&b);
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
    action(&mut b, "document.redo").unwrap();
    assert_eq!(snap(&b)["scene"], after["scene"]);
    action(&mut b, "document.save").unwrap();
    let saved = ecad_adapters::decode_project(&std::fs::read_to_string(&file).unwrap()).unwrap();
    let route = saved
        .drawing()
        .route(selected["id"].as_str().unwrap().parse().unwrap())
        .unwrap();
    let conductor = saved.conductor(route.conductor).unwrap();
    assert_eq!(
        conductor.endpoint(ecad_domain::End::A),
        Some(
            saved
                .drawing()
                .terminal_anchor(route.anchors[0].unwrap())
                .unwrap()
                .terminal
        )
    );
    assert_eq!(
        conductor.endpoint(ecad_domain::End::B),
        Some(
            saved
                .drawing()
                .terminal_anchor(route.anchors[1].unwrap())
                .unwrap()
                .terminal
        )
    );
    assert_eq!(
        snap(&DesktopBridge::from_path(&file).unwrap())["scene"],
        snap(&b)["scene"]
    );
}
#[test]
fn existing_matches_require_a_choice_route_selection_has_no_edit_and_parallel_creation_is_explicit()
{
    let mut b = setup();
    let session = begin(&mut b);
    let row = proposal(&mut b, &session, Value::Null);
    commit(&mut b, row["token"].clone()).unwrap();
    let connected = snap(&b);
    let session = begin(&mut b);
    let matches = proposal(&mut b, &session, Value::Null);
    assert_eq!(matches["valid"], false);
    assert_eq!(matches["matches"].as_array().unwrap().len(), 1);
    assert!(commit(&mut b, matches["token"].clone()).is_err());
    let existing = proposal(&mut b, &session, matches["matches"][0]["id"].clone());
    commit(&mut b, existing["token"].clone()).unwrap();
    assert_eq!(snap(&b)["revision"], connected["revision"]);
    assert_eq!(snap(&b)["scene"], connected["scene"]);
    let session = begin(&mut b);
    let another = proposal(&mut b, &session, json!("new"));
    commit(&mut b, another["token"].clone()).unwrap();
    assert_eq!(
        snap(&b)["objects"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["target"]["kind"] == "conductor")
            .count(),
        connected["objects"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["target"]["kind"] == "conductor")
            .count()
            + 1
    );
}
#[test]
fn invalid_preview_and_cancellation_cannot_commit_old_geometry_and_delete_keys_remove_equipment() {
    let mut b = setup();
    let session = begin(&mut b);
    let valid = proposal(&mut b, &session, Value::Null);
    assert!(call(&mut b,json!({"type":"wire","request":{"operation":"preview","session":session,"placement":{"source":"bad","destination":null,"points":[],"vertical_first":false,"choice":null,"cursor":{"x":"0","y":"0","exact":true,"suppressed":false,"candidate":null,"tolerance_um":0}}}})).is_err());
    assert!(commit(&mut b, valid["token"].clone()).is_err());
    action(&mut b, "placement.cancel").unwrap();
    let session = begin(&mut b);
    let valid = proposal(&mut b, &session, Value::Null);
    action(&mut b, "placement.cancel").unwrap();
    assert!(commit(&mut b, valid["token"].clone()).is_err());
    let s = snap(&b);
    let symbol = s["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["shape"] == "symbol")
        .unwrap()["target"]
        .clone();
    let mut c = ctx(&b, json!([symbol]));
    c["focus"] = json!("text");
    call(&mut b,json!({"type":"key","context":c,"key":"Delete","control":false,"meta":false,"alt":false,"shift":false,"repeat":false,"composing":false,"now_ms":0})).unwrap();
    assert_eq!(snap(&b)["revision"], s["revision"]);
    c["focus"] = json!("canvas");
    call(&mut b,json!({"type":"key","context":c,"key":"Delete","control":false,"meta":false,"alt":false,"shift":false,"repeat":false,"composing":false,"now_ms":1})).unwrap();
    assert_eq!(
        snap(&b)["objects"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["target"]["kind"] == "device")
            .count(),
        s["objects"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["target"]["kind"] == "device")
            .count()
            - 1
    );
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["scene"], s["scene"]);
    assert_eq!(snap(&b)["objects"], s["objects"]);
    action(&mut b, "document.redo").unwrap();
    assert!(
        !snap(&b)["objects"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["target"] == symbol)
    );
}

#[path = "route_segments/cases.rs"]
mod route_segments;

#[path = "electrical_review/cases.rs"]
mod electrical_review;

#[path = "floating_wire/cases.rs"]
mod floating_wire;

#[path = "wire_joins/cases.rs"]
mod wire_joins;

#[test]
fn deleting_existing_equipment_clears_tree_anchors_cables_and_persists_with_exact_undo() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("deleted.json");
    let mut b = DesktopBridge::demo().unwrap();
    b.save_as(&path).unwrap();
    let before = snap(&b);
    let device = before["objects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["target"]["kind"] == "device" && r["label"] == "-Controller")
        .unwrap()["target"]
        .clone();
    let terminal_targets: Vec<_> = before["objects"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["parent"] == device)
        .map(|r| r["target"].clone())
        .collect();
    let context = ctx(&b, json!([device]));
    let available = call(&mut b, json!({"type":"drawing_actions","context":context})).unwrap();
    assert_eq!(
        available["drawing_actions"]["drawing.selection.delete"],
        true
    );
    assert_eq!(
        available["drawing_actions"]["drawing.selection.remove_from_drawing"],
        false
    );
    call(
        &mut b,
        json!({"type":"action","context":context,"action":"drawing.selection.delete"}),
    )
    .unwrap();
    let after = snap(&b);
    assert!(
        !after["objects"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["target"] == device || terminal_targets.contains(&r["target"]))
    );
    let missing = ctx(&b, json!([device]));
    assert!(call(&mut b, json!({"type":"inspect","context":missing})).is_err());
    action(&mut b, "document.save").unwrap();
    let reopened = DesktopBridge::from_path(&path).unwrap();
    assert_eq!(snap(&reopened)["objects"], after["objects"]);
    assert_eq!(snap(&reopened)["scene"], after["scene"]);
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["objects"], before["objects"]);
    assert_eq!(snap(&b)["scene"], before["scene"]);
    action(&mut b, "document.redo").unwrap();
    assert_eq!(snap(&b)["objects"], after["objects"]);
    assert_eq!(snap(&b)["scene"], after["scene"]);
    let revision = snap(&b)["revision"].clone();
    assert!(
        call(
            &mut b,
            json!({"type":"action","context":context,"action":"drawing.selection.delete"})
        )
        .is_err()
    );
    assert_eq!(snap(&b)["revision"], revision);
}

#[path = "route_segments/groups.rs"]
mod segment_groups;
