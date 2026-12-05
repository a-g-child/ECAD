//! Placed tags share physical membership across drawing views and survive storage.
use ecad_bridge::DesktopBridge;
use serde_json::{Value, json};

#[test]
fn placements_reject_conflicting_and_stale_assignments_and_round_trip() {
    let mut bridge = DesktopBridge::demo().unwrap();
    let snap = |b: &DesktopBridge| serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone();
    let initial = snap(&bridge);
    let route = initial["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["target"]["kind"] == "route")
        .unwrap();
    let mut seq = 0;
    let mut edit = |b: &mut DesktopBridge, mut value: Value, rev: Option<Value>| {
        seq += 1;
        value["input"] = json!(seq.to_string());
        value["context"] = json!({"revision":rev.unwrap_or_else(||snap(b)["revision"].clone()),"selection":[],"view":route["view"],"focus":"canvas"});
        b.handle(serde_json::from_value(value).unwrap())
            .map(|r| serde_json::to_value(r).unwrap())
    };
    for name in ["Run", "Stop"] {
        edit(
            &mut bridge,
            json!({"type":"edit_named_net","name":name}),
            None,
        )
        .unwrap();
    }
    let snapshot = snap(&bridge);
    let id = |name: &str| {
        snapshot["named_nets"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r[1] == name)
            .unwrap()[0]
            .clone()
    };
    let attached = json!({"kind":"wire","route":route["target"]["id"],"along":"2500"});
    let place = |net: Value, attachment: Value| json!({"type":"edit_global_label","net":net,"attachment":attachment});
    edit(&mut bridge, place(id("Run"), attached.clone()), None).unwrap();
    assert!(
        edit(
            &mut bridge,
            place(id("Run"), attached.clone()),
            Some(snapshot["revision"].clone())
        )
        .is_err()
    );
    assert!(edit(&mut bridge, place(id("Stop"), attached.clone()), None).is_err());
    assert!(
        edit(
            &mut bridge,
            json!({"type":"edit_named_net","id":id("Run")}),
            None
        )
        .is_err()
    );
    let before = snap(&bridge);
    let rejected = edit(
        &mut bridge,
        json!({"type":"place_named_label","name":"Spare","attachment":attached}),
        None,
    );
    assert!(rejected.is_err());
    assert_eq!(snap(&bridge)["named_nets"], before["named_nets"]);
    assert_eq!(snap(&bridge)["revision"], before["revision"]);
    let free = json!({"kind":"free","x":"1500","y":"-4000"});
    edit(&mut bridge, place(id("Run"), free.clone()), None).unwrap();
    let label = snap(&bridge)["global_labels"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["attachment"] == free)
        .unwrap()["id"]
        .clone();
    let mut move_tag = place(id("Run"), attached);
    move_tag["id"] = label.clone();
    edit(&mut bridge, move_tag, None).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("placed.ecad");
    bridge.save_as(&path).unwrap();
    let restored = snap(&DesktopBridge::from_path(&path).unwrap());
    assert_eq!(restored["global_labels"], snap(&bridge)["global_labels"]);
    assert_eq!(restored["global_labels"].as_array().unwrap().len(), 2);
    assert_eq!(restored["scene"], initial["scene"]);

    // A rejected rename on a shared conductor must not leak the proposed net.
    let rename = |name: &str, attachment: Value| {
        json!({
            "type":"edit_global_label", "id":label, "name":name, "attachment":attachment
        })
    };
    let run_attachment = restored["global_labels"][0]["attachment"].clone();
    let revision = snap(&bridge)["revision"].clone();
    assert!(edit(&mut bridge, rename("Ready", run_attachment), None).is_err());
    assert_eq!(snap(&bridge)["revision"], revision);
    assert_eq!(snap(&bridge)["named_nets"], restored["named_nets"]);

    // Splitting one placement keeps the shared original and the unrelated unused Stop net.
    edit(&mut bridge, rename("Ready", free.clone()), None).unwrap();
    assert_eq!(snap(&bridge)["named_nets"].as_array().unwrap().len(), 3);
    edit(&mut bridge, rename("Stop", free), None).unwrap();
    assert_eq!(snap(&bridge)["named_nets"], restored["named_nets"]);
    edit(
        &mut bridge,
        json!({"type":"edit_global_label", "id":label}),
        None,
    )
    .unwrap();
    assert_eq!(snap(&bridge)["named_nets"], json!([[id("Run"), "Run"]]));
}
