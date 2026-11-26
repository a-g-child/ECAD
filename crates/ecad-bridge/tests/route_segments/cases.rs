//! Segment edits reuse wiring fixtures and verify authoritative history and endpoint ownership.
use super::*;
fn edit(b: &mut DesktopBridge, mut request: Value) -> Result<Value, ecad_bridge::BridgeError> {
    if request["operation"] == "commit" {
        request["input"] = snap(b)["next_input"].clone();
    }
    call(b, json!({"type":"route_segment","request":request})).map(|r| r["route_segment"].clone())
}
fn straight() -> (DesktopBridge, Value) {
    let mut b = DesktopBridge::demo().unwrap();
    for (name, x) in [("-SEG-A", "20000"), ("-SEG-B", "90000")] {
        let c = ctx(&b, json!([]));
        call(&mut b,json!({"type":"place_symbol","context":c,"device":null,"designation":name,"position":[x,"20000"],"symbol":null})).unwrap();
    }
    let a = anchor(&b, 45., 25.);
    let z = anchor(&b, 85., 25.);
    let session = begin(&mut b);
    let row=call(&mut b,json!({"type":"wire","request":{"operation":"preview","session":session,"placement":{"source":a,"destination":z,"points":[],"vertical_first":false,"choice":null,"cursor":{"x":"85000","y":"25000","exact":true,"suppressed":false,"candidate":null,"tolerance_um":0}}}})).unwrap()["wire"].clone();
    let target = row["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["target"]["kind"] == "route")
        .unwrap()["target"]
        .clone();
    commit(&mut b, row["token"].clone()).unwrap();
    (b, target)
}
fn start(b: &mut DesktopBridge, target: &Value, point: Value) -> Value {
    let c = ctx(b, json!([target]));
    edit(
        b,
        json!({"operation":"begin","context":c,"start":point,"tolerance_um":3000}),
    )
    .unwrap()
}
fn points(b: &DesktopBridge, target: &Value) -> Value {
    snap(b)["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["target"] == *target)
        .unwrap()["points"]
        .clone()
}
#[test]
fn pulling_straight_and_terminal_legs_adds_elbows_with_exact_history_and_persistence() {
    let (mut b, target) = straight();
    let before = snap(&b);
    let row = start(&mut b, &target, json!(["65000", "27000"]));
    assert!(
        b.save_as(std::path::Path::new("unused-segment.json"))
            .is_err()
    );
    let p=edit(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"pointer","point":["68000","17000"]}})).unwrap();
    assert_eq!(p["coordinate"], "15000");
    assert_eq!(
        p["scene"][0]["points"],
        json!([[45., 25.], [45., 15.], [85., 15.], [85., 25.]])
    );
    assert_eq!(snap(&b)["revision"], before["revision"]);
    edit(&mut b, json!({"operation":"commit","token":p["token"]})).unwrap();
    let lifted = points(&b, &target);
    let row = start(&mut b, &target, json!(["45000", "20000"]));
    let p=edit(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"pointer","point":["55000","20000"]}})).unwrap();
    edit(&mut b, json!({"operation":"commit","token":p["token"]})).unwrap();
    assert_eq!(
        points(&b, &target),
        json!([[45., 25.], [55., 25.], [55., 15.], [85., 15.], [85., 25.]])
    );
    let left = points(&b, &target);
    let row = start(&mut b, &target, json!(["85000", "20000"]));
    let p=edit(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"pointer","point":["75000","20000"]}})).unwrap();
    edit(&mut b, json!({"operation":"commit","token":p["token"]})).unwrap();
    assert_eq!(
        points(&b, &target),
        json!([
            [45., 25.],
            [55., 25.],
            [55., 15.],
            [75., 15.],
            [75., 25.],
            [85., 25.]
        ])
    );
    let after = snap(&b);
    assert_eq!(after["objects"], before["objects"]);
    action(&mut b, "document.undo").unwrap();
    assert_eq!(points(&b, &target), left);
    action(&mut b, "document.undo").unwrap();
    assert_eq!(points(&b, &target), lifted);
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
    for _ in 0..3 {
        action(&mut b, "document.redo").unwrap();
    }
    assert_eq!(snap(&b)["scene"], after["scene"]);
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("segment.json");
    b.save_as(&file).unwrap();
    let mut reopened = DesktopBridge::demo().unwrap();
    reopened.open(&file).unwrap();
    assert_eq!(snap(&reopened)["scene"], after["scene"]);
    // A no-op does not discard redo, and cancellation never commits a preview.
    action(&mut b, "document.undo").unwrap();
    let old = snap(&b);
    let row = start(&mut b, &target, Value::Null);
    edit(&mut b, json!({"operation":"commit","token":row["token"]})).unwrap();
    assert_eq!(snap(&b)["revision"], old["revision"]);
    action(&mut b, "document.redo").unwrap();
    assert_eq!(snap(&b)["scene"], after["scene"]);
}
#[test]
fn only_latest_valid_proposal_can_commit_and_exact_edits_share_the_same_rule() {
    let (mut b, target) = straight();
    let before = snap(&b);
    let row = start(&mut b, &target, Value::Null);
    let p=edit(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"coordinate","value":"10000"}})).unwrap();
    assert!(edit(&mut b, json!({"operation":"commit","token":row["token"]})).is_err());
    assert!(edit(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"coordinate","value":"9223372036854775808"}})).is_err());
    assert!(edit(&mut b, json!({"operation":"commit","token":p["token"]})).is_err());
    assert!(
        edit(
            &mut b,
            json!({"operation":"choose","session":row["session"],"index":999})
        )
        .is_err()
    );
    let p = edit(
        &mut b,
        json!({"operation":"choose","session":row["session"],"index":0}),
    )
    .unwrap();
    assert_eq!(p["scene"][0]["points"], json!([[45., 25.], [85., 25.]]));
    let p=edit(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"coordinate","value":"-10000"}})).unwrap();
    assert_eq!(
        p["scene"][0]["points"],
        json!([[45., 25.], [45., -10.], [85., -10.], [85., 25.]])
    );
    action(&mut b, "placement.cancel").unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
    assert!(edit(&mut b, json!({"operation":"commit","token":p["token"]})).is_err());
    let row = start(&mut b, &target, json!(["65000", "25000"]));
    assert!(edit(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"pointer","point":["0","-9223372036854775808"]}})).is_ok());
    // Moving from an offset grab can overflow even when the pointer itself fits i64.
    action(&mut b, "placement.cancel").unwrap();
    let row = start(&mut b, &target, json!(["65000", "23000"]));
    assert!(edit(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"pointer","point":["0","9223372036854775807"]}})).is_err());
}

#[test]
fn grid_segment_snap_uses_perpendicular_coordinate_without_moving_pins_or_requerying_commit() {
    let (mut b, target) = straight();
    let row = start(&mut b, &target, json!(["65000", "25000"]));
    let preview = |b: &mut DesktopBridge, suppressed: bool| {
        edit(b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"pointer","point":["65000","13100"],"grid":{"enabled":true,"spacing":"2000"},"tolerance_um":1500,"suppressed":suppressed}})).unwrap()
    };
    assert_eq!(preview(&mut b, false)["coordinate"], "14000");
    assert_eq!(preview(&mut b, true)["coordinate"], "13100");
    let p = preview(&mut b, false);
    edit(&mut b, json!({"operation":"commit","token":p["token"]})).unwrap();
    assert_eq!(
        points(&b, &target),
        json!([[45., 25.], [45., 14.], [85., 14.], [85., 25.]])
    );
}

#[test]
fn vertex_proposals_capture_original_indices_and_preserve_endpoints_and_stale_guards() {
    let (mut b, target) = straight();
    let row = start(&mut b, &target, Value::Null);
    let p = edit(&mut b, json!({"operation":"preview","session":row["session"],"placement":{"kind":"coordinate","value":"15000"}})).unwrap();
    edit(&mut b, json!({"operation":"commit","token":p["token"]})).unwrap();
    let before = snap(&b);
    let c = ctx(&b, json!([target]));
    let row=edit(&mut b,json!({"operation":"begin","context":c,"vertex":1,"start":["46000","15000"],"tolerance_um":2000})).unwrap();
    assert_eq!(row["vertex"], 1);
    let p=edit(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"pointer","point":["48000","18100"],"grid":{"enabled":true,"spacing":"2000"},"tolerance_um":1500}})).unwrap();
    assert_eq!(p["position"], json!(["46000", "18000"]));
    let p=edit(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"pointer","point":["48000","18100"],"suppressed":true,"grid":{"enabled":true,"spacing":"2000"},"tolerance_um":1500}})).unwrap();
    assert_eq!(p["position"], json!(["47000", "18100"]));
    assert!(
        edit(
            &mut b,
            json!({"operation":"choose","session":row["session"],"index":0,"vertex":true})
        )
        .is_err()
    );
    assert!(edit(&mut b, json!({"operation":"commit","token":p["token"]})).is_err());
    let p = edit(
        &mut b,
        json!({"operation":"choose","session":row["session"],"index":1,"vertex":true}),
    )
    .unwrap();
    assert_eq!(p["position"], json!(["45000", "15000"]));
    let p=edit(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"position","point":["47001","18001"]}})).unwrap();
    assert_eq!(p["position"], json!(["47001", "18001"]));
    edit(&mut b, json!({"operation":"commit","token":p["token"]})).unwrap();
    let after = snap(&b);
    let vertices = points(&b, &target);
    assert_eq!(vertices[0], json!([45., 25.]));
    assert_eq!(
        vertices.as_array().unwrap().last().unwrap(),
        &json!([85., 25.])
    );
    assert_eq!(after["objects"], before["objects"]);
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
    action(&mut b, "document.redo").unwrap();
    assert_eq!(snap(&b)["scene"], after["scene"]);
}

#[test]
fn segment_removal_is_previewed_cancelable_and_one_exact_history_step() {
    let (mut b, target) = straight();
    let before = snap(&b);
    let row = start(&mut b, &target, Value::Null);
    let error = edit(
        &mut b,
        json!({"operation":"preview","session":row["session"],"placement":{"kind":"remove"}}),
    )
    .unwrap_err();
    assert_eq!(
        error.message,
        "This section is needed to keep the wire connected."
    );
    assert!(edit(&mut b, json!({"operation":"commit","token":row["token"]})).is_err());
    action(&mut b, "placement.cancel").unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
    let row = start(&mut b, &target, Value::Null);
    let row = edit(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"coordinate","value":"10000"}})).unwrap();
    edit(&mut b, json!({"operation":"commit","token":row["token"]})).unwrap();
    let lifted = snap(&b);
    for cancel in [true, false] {
        let row = start(&mut b, &target, Value::Null);
        let chosen = edit(
            &mut b,
            json!({"operation":"choose","session":row["session"],"index":1}),
        )
        .unwrap();
        let removed = edit(
            &mut b,
            json!({"operation":"preview","session":row["session"],"placement":{"kind":"remove"}}),
        )
        .unwrap();
        assert_eq!(
            removed["scene"][0]["points"],
            json!([[45., 25.], [85., 25.]])
        );
        assert_eq!(snap(&b)["scene"], lifted["scene"]);
        assert!(
            edit(
                &mut b,
                json!({"operation":"commit","token":chosen["token"]})
            )
            .is_err()
        );
        if cancel {
            action(&mut b, "placement.cancel").unwrap();
            assert_eq!(snap(&b)["revision"], lifted["revision"]);
        } else {
            edit(
                &mut b,
                json!({"operation":"commit","token":removed["token"]}),
            )
            .unwrap();
            assert_eq!(snap(&b)["scene"], before["scene"]);
            assert_eq!(snap(&b)["objects"], before["objects"]);
            action(&mut b, "document.undo").unwrap();
            assert_eq!(snap(&b)["scene"], lifted["scene"]);
            action(&mut b, "document.redo").unwrap();
            assert_eq!(snap(&b)["scene"], before["scene"]);
        }
    }
}

#[test]
fn captured_section_opens_exact_index_and_previews_a_real_cut() {
    let (mut b, target) = straight();
    let row = start(&mut b, &target, Value::Null);
    let moved = edit(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"coordinate","value":"10000"}})).unwrap();
    edit(&mut b, json!({"operation":"commit","token":moved["token"]})).unwrap();
    let before = snap(&b);
    let mut captured = ctx(&b, json!([target]));
    captured["route_segment"] = json!(1);
    let states = call(&mut b, json!({"type":"drawing_actions","context":captured})).unwrap();
    assert_eq!(states["drawing_actions"]["drawing.selection.delete"], true);
    let cut = call(
        &mut b,
        json!({"type":"action","action":"drawing.selection.delete","context":captured}),
    )
    .unwrap();
    assert_eq!(cut["route_cut"]["pieces"].as_array().unwrap().len(), 2);
    action(&mut b, "placement.cancel").unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
    assert_eq!(snap(&b)["revision"], before["revision"]);
    let opened = edit(
        &mut b,
        json!({"operation":"begin","context":captured,"start":null}),
    )
    .unwrap();
    assert_eq!(opened["segment"], 1);
    action(&mut b, "placement.cancel").unwrap();
    captured["route_segment"] = json!(99);
    assert!(call(&mut b, json!({"type":"drawing_actions","context":captured})).is_err());
    captured["route_segment"] = json!(0);
    captured["selection"] = json!([]);
    assert!(call(&mut b, json!({"type":"drawing_actions","context":captured})).is_err());
    assert_eq!(snap(&b)["scene"], before["scene"]);
}

#[test]
fn cut_commits_a_gap_with_fresh_ids_roundtrips_and_restores_exact_undo() {
    let (mut b, target) = straight();
    let row = start(&mut b, &target, Value::Null);
    let lifted=edit(&mut b,json!({"operation":"preview","session":row["session"],"placement":{"kind":"coordinate","value":"10000"}})).unwrap();
    edit(
        &mut b,
        json!({"operation":"commit","token":lifted["token"]}),
    )
    .unwrap();
    let before = snap(&b);
    let mut captured = ctx(&b, json!([target]));
    captured["route_segment"] = json!(1);
    let cut=call(&mut b,json!({"type":"key","context":captured,"key":"Delete","control":false,"meta":false,"alt":false,"shift":false,"repeat":false,"composing":false,"now_ms":42})).unwrap()["route_cut"].clone();
    assert_eq!(cut["pieces"][0]["points"], json!([[45., 25.], [45., 10.]]));
    assert_eq!(cut["pieces"][1]["points"], json!([[85., 10.], [85., 25.]]));
    assert_eq!(snap(&b)["scene"], before["scene"]);
    assert!(b.save_as(std::path::Path::new("unused-cut.json")).is_err());
    assert!(action(&mut b, "document.undo").is_err());
    let input = snap(&b)["next_input"].clone();
    assert!(
        call(
            &mut b,
            json!({"type":"commit_route_cut","token":"wrong","acknowledged":true,"input":input})
        )
        .is_err()
    );
    let input = snap(&b)["next_input"].clone();
    call(
        &mut b,
        json!({"type":"commit_route_cut","token":cut["token"],"acknowledged":true,"input":input}),
    )
    .unwrap();
    let after = snap(&b);
    let wires = |s: &Value| {
        s["objects"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["target"]["kind"] == "conductor")
            .count()
    };
    assert_eq!(wires(&after), wires(&before) + 1);
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
    action(&mut b, "document.redo").unwrap();
    assert_eq!(snap(&b)["scene"], after["scene"]);
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("cut.ecad.json");
    b.save_as(&path).unwrap();
    let mut reopened = DesktopBridge::demo().unwrap();
    reopened.open(&path).unwrap();
    assert_eq!(snap(&reopened)["scene"], after["scene"]);
    let input = snap(&b)["next_input"].clone();
    assert!(call(&mut b,json!({"type":"commit_route_cut","token":cut["token"],"acknowledged":true,"input":input})).is_err());
}

#[test]
fn cable_cut_requires_acknowledgement_and_old_reviews_cannot_commit() {
    let mut b = DesktopBridge::demo().unwrap();
    let before = snap(&b);
    let target = before["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["target"]["kind"] == "route" && r["points"].as_array().unwrap().len() >= 4)
        .unwrap()["target"]
        .clone();
    let mut captured = ctx(&b, json!([target]));
    captured["route_segment"] = json!(1);
    let first = call(
        &mut b,
        json!({"type":"action","action":"drawing.selection.delete","context":captured}),
    )
    .unwrap()["route_cut"]
        .clone();
    assert_eq!(first["pieces"][0]["route_cable"], "-C1");
    assert!(first["pieces"][1].get("route_cable").is_none());
    assert!(!first["notices"].as_array().unwrap().is_empty());
    let input = snap(&b)["next_input"].clone();
    assert!(call(&mut b,json!({"type":"commit_route_cut","token":first["token"],"acknowledged":false,"input":input})).is_err());
    assert_eq!(snap(&b)["scene"], before["scene"]);
    action(&mut b, "placement.cancel").unwrap();
    let second = call(
        &mut b,
        json!({"type":"action","action":"drawing.selection.delete","context":captured}),
    )
    .unwrap()["route_cut"]
        .clone();
    assert_ne!(first["token"], second["token"]);
    let input = snap(&b)["next_input"].clone();
    assert!(call(&mut b,json!({"type":"commit_route_cut","token":first["token"],"acknowledged":true,"input":input})).is_err());
    assert_eq!(snap(&b)["revision"], before["revision"]);
    action(&mut b, "placement.cancel").unwrap();
}
