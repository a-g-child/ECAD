//! Captured numbering protocol, replay/invalid-preview guards and exact shared action dispatch.
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};
fn snapshot(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn context(b: &DesktopBridge, ids: &[u128]) -> Value {
    json!({"revision":snapshot(b)["revision"],"selection":ids.iter().map(|n| json!({"kind":"conductor","id":format!("{n:032x}")})).collect::<Vec<_>>(),"view":null,"sheet":null,"focus":"workspace"})
}
fn call(b: &mut DesktopBridge, v: Value) -> Result<Value, ecad_bridge::BridgeError> {
    b.handle(serde_json::from_value::<Request>(v).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(
    b: &mut DesktopBridge,
    name: &str,
    ctx: Value,
) -> Result<Value, ecad_bridge::BridgeError> {
    let input = snapshot(b)["next_input"].clone();
    call(
        b,
        json!({"type":"action","action":name,"context":ctx,"input":input}),
    )
}
fn begin(b: &mut DesktopBridge) -> Value {
    let ctx = context(b, &[2, 1, 2]);
    action(b, "project.wires.number", ctx).unwrap()["wire_numbering"].clone()
}
fn options() -> Value {
    json!({"prefix":"W","suffix":"","start":"1","step":"1","min_digits":"3","replace_existing":false})
}
fn preview(
    b: &mut DesktopBridge,
    review: &Value,
    opts: Value,
) -> Result<Value, ecad_bridge::BridgeError> {
    call(b,json!({"type":"wire_numbering","request":{"operation":"preview","review":review["review"],"options":opts}})).map(|r|r["wire_numbering"].clone())
}
fn commit(b: &mut DesktopBridge, token: Value) -> Result<Value, ecad_bridge::BridgeError> {
    let input = snapshot(b)["next_input"].clone();
    call(
        b,
        json!({"type":"wire_numbering","request":{"operation":"commit","token":token,"input":input}}),
    )
}
fn cancel(b: &mut DesktopBridge, review: &Value) -> Result<Value, ecad_bridge::BridgeError> {
    let input = snapshot(b)["next_input"].clone();
    call(
        b,
        json!({"type":"wire_numbering","request":{"operation":"cancel","review":review["review"],"input":input}}),
    )
}

#[test]
fn review_is_read_only_lifecycle_protected_and_commits_sorted_captured_numbers_with_exact_history()
{
    let mut b = DesktopBridge::demo().unwrap();
    let initial = snapshot(&b);
    let key = b.revision_key();
    let review = begin(&mut b);
    assert!(b.is_dirty());
    assert_ne!(b.revision_key(), key);
    assert_eq!(review["rows"].as_array().unwrap().len(), 2);
    assert_eq!(review["rows"][0]["conductor"], format!("{:032x}", 1));
    assert_eq!(snapshot(&b)["revision"], initial["revision"]);
    assert_eq!(snapshot(&b)["dirty"], false);
    let dir = tempfile::tempdir().unwrap();
    assert!(b.save_as(&dir.path().join("blocked.json")).is_err());
    let ctx = context(&b, &[1]);
    assert!(
        call(
            &mut b,
            json!({"type":"edit","context":ctx,"property":"wire_number","value":"bypass"})
        )
        .is_err()
    );
    let proposal = preview(&mut b, &review, options()).unwrap();
    assert_eq!(proposal["changed"], "2");
    assert_eq!(proposal["rows"][0]["after"], "W001");
    assert_eq!(proposal["rows"][1]["after"], "W002");
    assert_eq!(snapshot(&b)["revision"], initial["revision"]);
    commit(&mut b, proposal["token"].clone()).unwrap();
    assert!(commit(&mut b, proposal["token"].clone()).is_err());
    let mut expected_scene = initial["scene"].clone();
    for row in expected_scene.as_array_mut().unwrap() {
        let number = if row["route_conductor"] == format!("{:032x}", 1) {
            "W001"
        } else if row["route_conductor"] == format!("{:032x}", 2) {
            "W002"
        } else {
            continue;
        };
        row["route_wire_number"] = json!(number);
        row["label"] = json!(format!("Route · Wire {number}"));
    }
    assert_eq!(snapshot(&b)["scene"], expected_scene);
    let path = dir.path().join("numbers.json");
    b.save_as(&path).unwrap();
    let saved: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(saved["wire_numbers"][0]["number"], "W001");
    let ctx = context(&b, &[]);
    action(&mut b, "document.undo", ctx).unwrap();
    assert_eq!(snapshot(&b)["dirty"], true);
    let ctx = context(&b, &[]);
    action(&mut b, "document.redo", ctx).unwrap();
    assert_eq!(snapshot(&b)["dirty"], false);
}

#[test]
fn failed_previews_invalidate_old_tokens_before_parsing_and_replays_cannot_apply() {
    let mut b = DesktopBridge::demo().unwrap();
    let initial = snapshot(&b);
    let review = begin(&mut b);
    for (key, value) in [
        ("start", json!("+1")),
        ("start", json!("0")),
        ("step", json!("-1")),
        ("step", json!("1.5")),
        ("min_digits", json!("21")),
        ("start", json!(1)),
        ("unknown", json!(true)),
        ("prefix", json!(" bad")),
    ] {
        let good = preview(&mut b, &review, options()).unwrap();
        let mut bad = options();
        bad[key] = value;
        assert!(preview(&mut b, &review, bad).is_err());
        assert!(commit(&mut b, good["token"].clone()).is_err());
        assert_eq!(snapshot(&b)["revision"], initial["revision"]);
    }
    let good = preview(&mut b, &review, options()).unwrap();
    let input = snapshot(&b)["next_input"].clone();
    let bad = call(
        &mut b,
        json!({"type":"wire_numbering","request":{"operation":"commit","token":"wrong","input":input}}),
    );
    assert!(bad.is_err());
    assert_eq!(call(&mut b,json!({"type":"wire_numbering","request":{"operation":"commit","token":good["token"],"input":input}})).unwrap_err().code,"replayed");
    cancel(&mut b, &review).unwrap();
    assert!(!b.is_dirty());
}

#[test]
fn cancellation_replacement_and_equal_content_undo_never_rebase_old_reviews() {
    let mut b = DesktopBridge::demo().unwrap();
    let initial = snapshot(&b);
    let captured = context(&b, &[1, 2]);
    let review = begin(&mut b);
    let proposal = preview(&mut b, &review, options()).unwrap();
    cancel(&mut b, &review).unwrap();
    let next = begin(&mut b);
    assert_ne!(review["review"], next["review"]);
    assert!(preview(&mut b, &review, options()).is_err());
    assert!(commit(&mut b, proposal["token"].clone()).is_err());
    assert!(cancel(&mut b, &review).is_err());
    cancel(&mut b, &next).unwrap();
    assert_eq!(snapshot(&b)["revision"], initial["revision"]);
    let ctx = context(&b, &[1]);
    call(
        &mut b,
        json!({"type":"edit","context":ctx,"property":"wire_number","value":"Temporary"}),
    )
    .unwrap();
    let ctx = context(&b, &[]);
    action(&mut b, "document.undo", ctx).unwrap();
    assert_eq!(
        action(&mut b, "project.wires.number", captured)
            .unwrap_err()
            .code,
        "stale"
    );
    let current = begin(&mut b);
    let proposal = preview(&mut b, &current, options()).unwrap();
    cancel(&mut b, &current).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("p.json");
    b.save_as(&path).unwrap();
    b.open(&path).unwrap();
    assert!(commit(&mut b, proposal["token"].clone()).is_err());
}

#[test]
fn registry_queries_follow_actual_conductor_selection_and_noop_reviews_preserve_undo_redo() {
    let mut b = DesktopBridge::demo().unwrap();
    for ids in [vec![], vec![1, 2]] {
        let ctx = context(&b, &ids);
        let q = call(&mut b, json!({"type":"drawing_actions","context":ctx})).unwrap();
        assert_eq!(
            q["drawing_actions"]["project.wires.number"],
            !ids.is_empty()
        );
    }
    let review = begin(&mut b);
    let p = preview(&mut b, &review, options()).unwrap();
    commit(&mut b, p["token"].clone()).unwrap();
    let ctx = context(&b, &[1]);
    call(
        &mut b,
        json!({"type":"edit","context":ctx,"property":"wire_number","value":"Other"}),
    )
    .unwrap();
    let ctx = context(&b, &[]);
    action(&mut b, "document.undo", ctx).unwrap();
    let before = snapshot(&b);
    let review = begin(&mut b);
    let p = preview(&mut b, &review, options()).unwrap();
    assert_eq!(p["changed"], "0");
    commit(&mut b, p["token"].clone()).unwrap();
    assert_eq!(snapshot(&b)["revision"], before["revision"]);
    let ctx = context(&b, &[]);
    action(&mut b, "document.redo", ctx).unwrap();
    let ctx = context(&b, &[1]);
    let rows = call(&mut b, json!({"type":"inspect","context":ctx})).unwrap();
    assert_eq!(
        rows["properties"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["key"] == "wire_number")
            .unwrap()["value"],
        "Other"
    );
}
