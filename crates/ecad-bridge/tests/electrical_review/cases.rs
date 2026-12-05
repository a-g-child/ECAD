//! End-to-end R1 acceptance plus conductor-first rejection/cancellation/no-op behavior.
use super::*;
fn begin_route(b: &mut DesktopBridge) -> Value {
    let c = ctx(b, json!([]));
    call(
        b,
        json!({"type":"wire","request":{"operation":"begin","route_existing":true,"context":c}}),
    )
    .unwrap()["wire"]
        .clone()
}
fn choose(b: &mut DesktopBridge, session: &Value, conductor: &Value) -> Value {
    call(b, json!({"type":"wire","request":{"operation":"choose","session":session,"conductor":conductor}})).unwrap()
}
fn connect(b: &mut DesktopBridge) -> Value {
    let s = begin(b);
    let p = proposal(b, &s, Value::Null);
    commit(b, p["token"].clone()).unwrap()["select"][0].clone()
}
#[test]
fn two_device_acceptance_includes_drafts_reshape_history_reopen_and_exact_export() {
    let mut b = DesktopBridge::demo().unwrap();
    let c = ctx(&b, json!([]));
    call(
        &mut b,
        json!({"type":"new_project","context":c,"discard":false}),
    )
    .unwrap();
    for (name, x, y) in [("-WIRE-A", "20000", "20000"), ("-WIRE-B", "90000", "40000")] {
        let c = ctx(&b, json!([]));
        call(&mut b,json!({"type":"place_symbol","context":c,"device":null,"designation":name,"position":[x,y],"symbol":null})).unwrap();
    }
    let selected = connect(&mut b);
    let before = snap(&b);
    let review = action(&mut b, "reports.diagnostics").unwrap()["diagnostics"].clone();
    assert_eq!(review["revision"], before["revision"]);
    assert_eq!(review["drafts"].as_array().unwrap().len(), 2);
    for row in review["drafts"].as_array().unwrap() {
        assert_eq!(row["target"]["kind"], "terminal");
        assert_eq!(row["locations"].as_array().unwrap().len(), 1);
        assert_eq!(row["locations"][0]["target"]["kind"], "anchor");
    }
    assert_eq!(snap(&b)["revision"], before["revision"]);
    let c = ctx(&b, json!([selected]));
    let row = call(&mut b,json!({"type":"route_segment","request":{"operation":"begin","context":c,"start":null,"tolerance_um":0}})).unwrap()["route_segment"].clone();
    let row = call(&mut b,json!({"type":"route_segment","request":{"operation":"preview","session":row["session"],"placement":{"kind":"coordinate","value":"35000"}}})).unwrap()["route_segment"].clone();
    let input = snap(&b)["next_input"].clone();
    call(&mut b,json!({"type":"route_segment","request":{"operation":"commit","token":row["token"],"input":input}})).unwrap();
    let after = snap(&b);
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
    action(&mut b, "document.redo").unwrap();
    assert_eq!(snap(&b)["scene"], after["scene"]);
    // Even equal-content undo/redo makes captured diagnostic targets stale.
    let mut stale = ctx(&b, json!([review["drafts"][0]["target"]]));
    stale["revision"] = review["revision"].clone();
    assert_eq!(
        call(&mut b, json!({"type":"inspect","context":stale}))
            .unwrap_err()
            .code,
        "stale"
    );
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("two devices.json");
    b.save_as(&path).unwrap();
    let saved = ecad_adapters::decode_project(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(saved.devices().count(), 2);
    assert_eq!(saved.devices().flat_map(|d| d.terminals()).count(), 4);
    assert_eq!(saved.conductors().count(), 1);
    let mut reopened = DesktopBridge::from_path(&path).unwrap();
    assert_eq!(snap(&reopened)["scene"], after["scene"]);
    assert_eq!(
        action(&mut reopened, "reports.diagnostics").unwrap()["diagnostics"]["drafts"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let export = action(&mut reopened, "reports.wires.export").unwrap();
    let input = snap(&reopened)["next_input"].clone();
    let csv = call(&mut reopened,json!({"type":"report_export","token":export["wire_export"]["token"],"cancel":false,"input":input})).unwrap()["wire_export"]["csv"].as_str().unwrap().to_owned();
    assert!(csv.contains("-WIRE-A") && csv.contains("-WIRE-B"));
    let conductor = saved.conductors().next().unwrap();
    for end in [ecad_domain::End::A, ecad_domain::End::B] {
        assert!(csv.contains(&conductor.endpoint(end).unwrap().to_string()));
    }
    assert!(!snap(&reopened)["dirty"].as_bool().unwrap());
}
#[test]
fn conductor_first_selects_existing_route_and_reroutes_without_new_connectivity() {
    let mut b = setup();
    let selected = connect(&mut b);
    let connected = snap(&b);
    let first = begin_route(&mut b);
    let conductor = first["route_choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["label"].as_str().unwrap().contains("-WIRE-A"))
        .unwrap()["id"]
        .clone();
    let chosen = choose(&mut b, &first["session"], &conductor);
    assert!(chosen["wire"]["existing_route"].is_string());
    assert_eq!(
        commit(&mut b, chosen["wire"]["token"].clone()).unwrap()["select"][0],
        selected
    );
    assert_eq!(snap(&b)["revision"], connected["revision"]);
    let c = ctx(&b, json!([selected]));
    call(
        &mut b,
        json!({"type":"action","context":c,"action":"drawing.selection.remove_from_drawing"}),
    )
    .unwrap();
    let unrouted = snap(&b);
    let first = begin_route(&mut b);
    assert!(b.is_dirty());
    choose(&mut b, &first["session"], &conductor);
    let p = proposal(&mut b, first["session"].as_str().unwrap(), Value::Null);
    assert_eq!(p["valid"], true);
    assert_eq!(snap(&b)["revision"], unrouted["revision"]);
    commit(&mut b, p["token"].clone()).unwrap();
    let routed = snap(&b);
    let equipment = |s: &Value| {
        s["objects"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| {
                ["device", "terminal", "conductor"].contains(&r["target"]["kind"].as_str().unwrap())
            })
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(equipment(&routed), equipment(&unrouted));
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["scene"], unrouted["scene"]);
    action(&mut b, "document.redo").unwrap();
    assert_eq!(snap(&b)["scene"], routed["scene"]);
    action(&mut b, "document.undo").unwrap();
    let first = begin_route(&mut b);
    choose(&mut b, &first["session"], &conductor);
    let p = proposal(&mut b, first["session"].as_str().unwrap(), Value::Null);
    action(&mut b, "placement.cancel").unwrap();
    assert!(commit(&mut b, p["token"].clone()).is_err());
    action(&mut b, "document.redo").unwrap();
    assert_eq!(snap(&b)["scene"], routed["scene"]);
}
#[test]
fn routing_requires_selected_conductor_and_rejects_wrong_endpoints_or_new_choice() {
    let mut b = setup();
    let selected = connect(&mut b);
    let c = ctx(&b, json!([selected]));
    call(
        &mut b,
        json!({"type":"action","context":c,"action":"drawing.selection.remove_from_drawing"}),
    )
    .unwrap();
    let first = begin_route(&mut b);
    let conductor = first["route_choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["label"].as_str().unwrap().contains("-WIRE-A"))
        .unwrap()["id"]
        .clone();
    choose(&mut b, &first["session"], &conductor);
    let valid = proposal(&mut b, first["session"].as_str().unwrap(), Value::Null);
    let wrong = anchor(&b, 15., 25.);
    let end = anchor(&b, 85., 45.);
    assert!(call(&mut b,json!({"type":"wire","request":{"operation":"preview","session":first["session"],"placement":{"source":wrong,"destination":end,"points":[],"vertical_first":false,"choice":null,"cursor":{"x":"85000","y":"45000","exact":true,"suppressed":false,"candidate":null,"tolerance_um":0}}}})).is_err());
    assert!(commit(&mut b, valid["token"].clone()).is_err());
    let a = anchor(&b, 45., 25.);
    assert!(call(&mut b,json!({"type":"wire","request":{"operation":"preview","session":first["session"],"placement":{"source":a,"destination":end,"points":[],"vertical_first":false,"choice":"new","cursor":{"x":"85000","y":"45000","exact":true,"suppressed":false,"candidate":null,"tolerance_um":0}}}})).is_err());
    action(&mut b, "placement.cancel").unwrap();
}
