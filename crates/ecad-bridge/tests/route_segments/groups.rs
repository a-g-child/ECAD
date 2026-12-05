//! Group transport captures original spans, revokes invalid previews and protects whole-object actions.
use super::*;
fn wired() -> (DesktopBridge, Value) {
    let mut b = setup();
    let before = snap(&b);
    let session = begin(&mut b);
    let p = proposal(&mut b, &session, Value::Null);
    commit(&mut b, p["token"].clone()).unwrap();
    let s = snap(&b);
    let route = s["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| {
            r["target"]["kind"] == "route"
                && !before["scene"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|old| old["target"] == r["target"])
        })
        .unwrap()["target"]
        .clone();
    (b, route)
}
fn group_context(b: &DesktopBridge, route: &Value) -> Value {
    let mut c = ctx(b, json!([route]));
    c["route_segments"] = json!({route["id"].as_str().unwrap():[0,1]});
    c
}
fn request(b: &mut DesktopBridge, r: Value) -> Result<Value, ecad_bridge::BridgeError> {
    call(b, json!({"type":"route_segment","request":r}))
}
#[test]
fn grouped_span_tokens_commit_once_keep_real_ends_and_reject_superseded_geometry() {
    let (mut b, route) = wired();
    let c = group_context(&b, &route);
    let before = snap(&b);
    let row = request(
        &mut b,
        json!({"operation":"begin","context":c,"start":null,"reference":route["id"]}),
    )
    .unwrap()["route_segment"]
        .clone();
    assert_eq!(row["group_count"], 2);
    assert_eq!(snap(&b)["scene"], before["scene"]);
    let p=request(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"position","point":["5000","7000"]}})).unwrap()["route_segment"].clone();
    let dir = tempfile::tempdir().unwrap();
    assert!(b.save_as(&dir.path().join("pending.json")).is_err());
    assert!(
        request(
            &mut b,
            json!({"operation":"preview","session":row["session"],"placement":{"kind":"remove"}})
        )
        .is_err()
    );
    let input = snap(&b)["next_input"].clone();
    assert!(
        request(
            &mut b,
            json!({"operation":"commit","token":p["token"],"input":input})
        )
        .is_err()
    );
    let latest=request(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"position","point":["6000","8000"]}})).unwrap()["route_segment"].clone();
    let input = snap(&b)["next_input"].clone();
    request(
        &mut b,
        json!({"operation":"commit","token":latest["token"],"input":input}),
    )
    .unwrap();
    let after = snap(&b);
    assert_ne!(after["scene"], before["scene"]);
    assert_eq!(after["objects"], before["objects"]);
    let actual = after["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["target"] == route)
        .unwrap();
    assert_eq!(actual, &latest["scene"][0]);
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
    action(&mut b, "document.redo").unwrap();
    assert_eq!(snap(&b)["scene"], after["scene"]);
}
#[test]
fn group_context_rejects_forged_indices_or_owners_and_blocks_whole_wire_delete_and_move() {
    let (mut b, route) = wired();
    let c = group_context(&b, &route);
    let before = snap(&b);
    let state = call(&mut b, json!({"type":"drawing_actions","context":c})).unwrap();
    assert_eq!(state["drawing_actions"]["drawing.route.edit_segment"], true);
    for id in [
        "drawing.selection.delete",
        "drawing.selection.remove_from_drawing",
        "drawing.selection.move",
    ] {
        assert_eq!(state["drawing_actions"][id], false);
        assert!(call(&mut b, json!({"type":"action","context":c,"action":id})).is_err());
    }
    for change in 0..4 {
        let mut bad = c.clone();
        match change {
            0 => bad["route_segments"] = json!({route["id"].as_str().unwrap():[999]}),
            1 => bad["route_segments"] = json!({route["id"].as_str().unwrap():[]}),
            2 => bad["selection"] = json!([]),
            _ => bad["route_segment"] = json!(0),
        }
        assert!(call(&mut b, json!({"type":"inspect","context":bad})).is_err());
    }
    let row = request(
        &mut b,
        json!({"operation":"begin","context":c,"start":null}),
    )
    .unwrap()["route_segment"]
        .clone();
    request(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"position","point":["1000","2000"]}})).unwrap();
    action(&mut b, "placement.cancel").unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
    assert_eq!(snap(&b)["revision"], before["revision"]);
}
