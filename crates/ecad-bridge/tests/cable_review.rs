//! Captured cable transfer reviews protect lifecycle, stale proposals, input replay and exact history.
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn ctx(b: &DesktopBridge) -> Value {
    json!({"revision":snap(b)["revision"],"view":null,"sheet":null,"selection":[],"focus":"workspace"})
}
fn call(b: &mut DesktopBridge, v: Value) -> Result<Value, ecad_bridge::BridgeError> {
    b.handle(serde_json::from_value::<Request>(v).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn begin(b: &mut DesktopBridge) -> Value {
    let request = json!({"type":"action","action":"project.cables.edit","context":ctx(b),"input":snap(b)["next_input"]});
    call(b, request).unwrap()["cables"].clone()
}
fn op(b: &mut DesktopBridge, mut request: Value) -> Result<Value, ecad_bridge::BridgeError> {
    if matches!(request["operation"].as_str(), Some("commit" | "cancel")) {
        request["input"] = snap(b)["next_input"].clone();
    }
    call(b, json!({"type":"cables","request":request}))
}
fn edit(row: &Value) -> Value {
    let source = &row["cables"][0];
    json!({"kind":"upsert","id":row["new_id"],"designation":"-Transferred\nα","endpoints":source["endpoints"],"conductors":[source["conductors"][0]],"transfers":[source["conductors"][0]]})
}
fn transferred_scene(before: &Value) -> Value {
    let mut scene = before["scene"].clone();
    for row in scene.as_array_mut().unwrap() {
        if row["route_cable"] == "-C1" {
            row["route_cable"] = json!("-Transferred\nα");
        }
    }
    scene
}

#[test]
fn transfer_retains_empty_source_wiring_and_exact_undo_with_shared_replay_protection() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("p.json");
    let mut b = DesktopBridge::demo().unwrap();
    b.save_as(&path).unwrap();
    let before = snap(&b);
    let lifecycle = b.revision_key();
    let row = begin(&mut b);
    assert!(b.is_dirty());
    assert_ne!(b.revision_key(), lifecycle);
    assert!(b.open(&path).is_err());
    assert!(b.save_as(&dir.path().join("other.json")).is_err());
    let context = ctx(&b);
    assert!(call(&mut b, json!({"type":"new_sheet","context":context})).is_err());
    let preview = op(
        &mut b,
        json!({"operation":"preview","review":row["review"],"edit":edit(&row)}),
    )
    .unwrap()["cables"]
        .clone();
    assert_eq!(preview["changes"].as_array().unwrap().len(), 2);
    assert_eq!(snap(&b)["revision"], before["revision"]);
    let request = json!({"type":"cables","request":{"operation":"commit","token":preview["token"],"input":snap(&b)["next_input"]}});
    call(&mut b, request.clone()).unwrap();
    assert_eq!(call(&mut b, request).unwrap_err().code, "replayed");
    let after = snap(&b);
    assert_eq!(after["scene"], transferred_scene(&before));
    let request = json!({"type":"action","action":"document.undo","context":ctx(&b),"input":snap(&b)["next_input"]});
    call(&mut b, request).unwrap();
    assert_eq!(snap(&b)["objects"], before["objects"]);
    assert_eq!(snap(&b)["scene"], before["scene"]);
    let request = json!({"type":"action","action":"document.redo","context":ctx(&b),"input":snap(&b)["next_input"]});
    call(&mut b, request).unwrap();
    assert_eq!(snap(&b)["objects"], after["objects"]);
    let request = json!({"type":"action","action":"document.save","context":ctx(&b),"input":snap(&b)["next_input"]});
    call(&mut b, request).unwrap();
    let reopened = DesktopBridge::from_path(&path).unwrap();
    assert_eq!(snap(&reopened)["objects"], after["objects"]);
    assert_eq!(snap(&reopened)["scene"], after["scene"]);
}
#[test]
fn missing_duplicate_foreign_and_malformed_proposals_invalidate_old_commit_tokens() {
    let mut b = DesktopBridge::demo().unwrap();
    let before = snap(&b);
    let row = begin(&mut b);
    let valid = op(
        &mut b,
        json!({"operation":"preview","review":row["review"],"edit":edit(&row)}),
    )
    .unwrap()["cables"]
        .clone();
    let mut wrong = edit(&row);
    wrong["transfers"] = json!([]);
    assert!(
        op(
            &mut b,
            json!({"operation":"preview","review":row["review"],"edit":wrong})
        )
        .is_err()
    );
    assert!(op(&mut b, json!({"operation":"commit","token":valid["token"]})).is_err());
    let mut wrong = edit(&row);
    wrong["conductors"] = json!([wrong["conductors"][0], wrong["conductors"][0]]);
    assert!(
        op(
            &mut b,
            json!({"operation":"preview","review":row["review"],"edit":wrong})
        )
        .is_err()
    );
    let mut wrong = edit(&row);
    wrong["id"] = json!("0000000000000000000000000000fefe");
    assert!(
        op(
            &mut b,
            json!({"operation":"preview","review":row["review"],"edit":wrong})
        )
        .is_err()
    );
    let valid = op(
        &mut b,
        json!({"operation":"preview","review":row["review"],"edit":edit(&row)}),
    )
    .unwrap()["cables"]
        .clone();
    assert!(op(&mut b,json!({"operation":"preview","review":row["review"],"edit":{"kind":"upsert","unknown":true}})).is_err());
    assert!(op(&mut b, json!({"operation":"commit","token":valid["token"]})).is_err());
    op(&mut b, json!({"operation":"cancel","review":row["review"]})).unwrap();
    assert_eq!(snap(&b)["revision"], before["revision"]);
    assert_eq!(snap(&b)["objects"], before["objects"]);
    let new = begin(&mut b);
    assert!(op(&mut b, json!({"operation":"cancel","review":row["review"]})).is_err());
    op(&mut b, json!({"operation":"cancel","review":new["review"]})).unwrap();
}

#[test]
fn spare_pool_is_stable_across_previews_and_growth_with_closed_atomic_commit() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("spares.json");
    let mut b = DesktopBridge::demo().unwrap();
    b.save_as(&path).unwrap();
    let before = snap(&b);
    let row = begin(&mut b);
    let preview = |b: &mut DesktopBridge, count: &str| {
        let mut e = edit(&row);
        e["new_spares"] = json!(count);
        op(
            b,
            json!({"operation":"preview","review":row["review"],"edit":e}),
        )
        .map(|r| r["cables"].clone())
    };
    let first = preview(&mut b, "2").unwrap();
    let again = preview(&mut b, "2").unwrap();
    assert_eq!(again["new_spares"], first["new_spares"]);
    assert_ne!(again["token"], first["token"]);
    assert!(op(&mut b, json!({"operation":"commit","token":first["token"]})).is_err());
    let shrunk = preview(&mut b, "1").unwrap();
    assert!(
        first["new_spares"]
            .as_array()
            .unwrap()
            .contains(&shrunk["new_spares"][0])
    );
    let grown = preview(&mut b, "3").unwrap();
    assert!(
        first["new_spares"]
            .as_array()
            .unwrap()
            .iter()
            .all(|id| grown["new_spares"].as_array().unwrap().contains(id))
    );
    assert_eq!(snap(&b)["objects"], before["objects"]);
    for invalid in ["129", "-1", "1.5", ""] {
        assert!(preview(&mut b, invalid).is_err());
    }
    assert!(op(&mut b, json!({"operation":"commit","token":grown["token"]})).is_err());
    let proposal = preview(&mut b, "2").unwrap();
    assert_eq!(proposal["new_spares"], first["new_spares"]);
    op(
        &mut b,
        json!({"operation":"commit","token":proposal["token"]}),
    )
    .unwrap();
    let after = snap(&b);
    assert_eq!(after["scene"], transferred_scene(&before));
    assert_eq!(
        after["objects"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|o| o["target"]["kind"] == "conductor")
            .count(),
        before["objects"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|o| o["target"]["kind"] == "conductor")
            .count()
            + 2
    );
    let request = json!({"type":"action","action":"document.undo","context":ctx(&b),"input":snap(&b)["next_input"]});
    call(&mut b, request).unwrap();
    assert_eq!(snap(&b)["objects"], before["objects"]);
    let request = json!({"type":"action","action":"document.redo","context":ctx(&b),"input":snap(&b)["next_input"]});
    call(&mut b, request).unwrap();
    assert_eq!(snap(&b)["objects"], after["objects"]);
}
#[test]
fn cancelled_or_zeroed_spare_previews_create_no_physical_objects() {
    let mut b = DesktopBridge::demo().unwrap();
    let before = snap(&b);
    let row = begin(&mut b);
    let mut e = edit(&row);
    e["new_spares"] = json!("2");
    let first = op(
        &mut b,
        json!({"operation":"preview","review":row["review"],"edit":e}),
    )
    .unwrap()["cables"]
        .clone();
    op(&mut b, json!({"operation":"cancel","review":row["review"]})).unwrap();
    assert_eq!(snap(&b)["objects"], before["objects"]);
    let row = begin(&mut b);
    let original = &row["cables"][0];
    let mut e = json!({"kind":"upsert","id":original["id"],"designation":original["designation"],"endpoints":original["endpoints"],"conductors":original["conductors"],"transfers":[],"new_spares":"2"});
    let new = op(
        &mut b,
        json!({"operation":"preview","review":row["review"],"edit":e}),
    )
    .unwrap()["cables"]
        .clone();
    assert!(
        new["new_spares"]
            .as_array()
            .unwrap()
            .iter()
            .all(|id| !first["new_spares"].as_array().unwrap().contains(id))
    );
    e["new_spares"] = json!("0");
    let noop = op(
        &mut b,
        json!({"operation":"preview","review":row["review"],"edit":e}),
    )
    .unwrap()["cables"]
        .clone();
    assert!(noop["changes"].as_array().unwrap().is_empty());
    assert!(noop["new_spares"].as_array().unwrap().is_empty());
    op(&mut b, json!({"operation":"commit","token":noop["token"]})).unwrap();
    assert_eq!(snap(&b)["revision"], before["revision"]);
    assert_eq!(snap(&b)["objects"], before["objects"]);
}
