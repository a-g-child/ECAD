//! Floating creation and canonical free-end extension share the real closed-preview/history path.
use super::*;
fn floating(
    b: &mut DesktopBridge,
    session: &str,
    origin: Value,
    source: Value,
    destination: Value,
    end: [&str; 2],
) -> Value {
    call(b,json!({"type":"wire","request":{"operation":"preview","session":session,"placement":{"origin":origin,"source":source,"destination":destination,"points":[],"vertical_first":false,"choice":null,"cursor":{"x":end[0],"y":end[1],"exact":true,"suppressed":true,"candidate":null,"tolerance_um":0}}}})).unwrap()["wire"].clone()
}
fn resume(
    b: &mut DesktopBridge,
    route: Value,
    end: &str,
    start: Value,
) -> Result<Value, ecad_bridge::BridgeError> {
    let context = ctx(b, json!([route.clone()]));
    call(
        b,
        json!({"type":"wire","request":{"operation":"continue","context":context,"route":route["id"],"end":end,"start":start,"tolerance_um":0}}),
    )
}
fn route(s: &Value, id: &Value) -> Value {
    s["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["target"] == *id)
        .unwrap()
        .clone()
}
#[test]
fn fully_floating_wire_extends_both_ends_without_new_equipment_and_exact_undo() {
    let mut b = setup();
    let before = snap(&b);
    let session = begin(&mut b);
    let preview = floating(
        &mut b,
        &session,
        json!(["110000", "60000"]),
        Value::Null,
        Value::Null,
        ["130000", "70000"],
    );
    assert_eq!(preview["valid"], true);
    assert_eq!(snap(&b)["scene"], before["scene"]);
    let id = commit(&mut b, preview["token"].clone()).unwrap()["select"][0].clone();
    let created = snap(&b);
    assert_eq!(route(&created, &id)["route_free_ends"], json!([true, true]));
    assert_eq!(route(&created, &id)["route_terminals"], json!([null, null]));
    assert!(resume(&mut b, id.clone(), "B", json!(["130001", "70000"])).is_err());
    for (end, start, finish) in [
        ("B", json!(["130000", "70000"]), ["150000", "80000"]),
        ("A", json!(["110000", "60000"]), ["100000", "50000"]),
    ] {
        let original = snap(&b);
        let row = resume(&mut b, id.clone(), end, start.clone()).unwrap()["wire"].clone();
        assert_eq!(row["continuing"], true);
        assert_eq!(row["origin"], start);
        let preview = floating(
            &mut b,
            row["session"].as_str().unwrap(),
            Value::Null,
            Value::Null,
            Value::Null,
            finish,
        );
        assert_eq!(preview["valid"], true);
        assert_eq!(snap(&b)["scene"], original["scene"]);
        commit(&mut b, preview["token"].clone()).unwrap();
        let changed = snap(&b);
        assert_eq!(changed["objects"], created["objects"]);
        let old = route(&original, &id)["points"].as_array().unwrap().clone();
        let new = route(&changed, &id)["points"].as_array().unwrap().clone();
        assert!(new.windows(old.len()).any(|window| window == old));
        action(&mut b, "document.undo").unwrap();
        assert_eq!(snap(&b)["scene"], original["scene"]);
        action(&mut b, "document.redo").unwrap();
        assert_eq!(snap(&b)["scene"], changed["scene"]);
    }
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("floating.json");
    b.save_as(&file).unwrap();
    let final_scene = snap(&b)["scene"].clone();
    b.open(&file).unwrap();
    assert_eq!(snap(&b)["scene"], final_scene);
}
#[test]
fn floating_start_can_attach_to_real_pin_and_attached_end_cannot_resume() {
    let mut b = setup();
    let z = anchor(&b, 85., 45.);
    let session = begin(&mut b);
    let preview = floating(
        &mut b,
        &session,
        json!(["110000", "60000"]),
        Value::Null,
        json!(z),
        ["85000", "45000"],
    );
    let id = commit(&mut b, preview["token"].clone()).unwrap()["select"][0].clone();
    let before = snap(&b);
    assert_eq!(route(&before, &id)["route_free_ends"], json!([true, false]));
    let terminal_names = &route(&before, &id)["route_terminals"];
    assert!(terminal_names[0].is_null());
    assert!(terminal_names[1].as_str().unwrap().starts_with("-WIRE-B:"));
    assert!(resume(&mut b, id.clone(), "B", json!(["85000", "45000"])).is_err());
    let row = resume(&mut b, id.clone(), "A", json!(["110000", "60000"])).unwrap()["wire"].clone();
    let a = anchor(&b, 45., 25.);
    let preview = floating(
        &mut b,
        row["session"].as_str().unwrap(),
        Value::Null,
        Value::Null,
        json!(a),
        ["45000", "25000"],
    );
    commit(&mut b, preview["token"].clone()).unwrap();
    let attached = snap(&b);
    assert_eq!(
        route(&attached, &id)["route_free_ends"],
        json!([false, false])
    );
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
    action(&mut b, "document.redo").unwrap();
    assert_eq!(snap(&b)["scene"], attached["scene"]);
}
