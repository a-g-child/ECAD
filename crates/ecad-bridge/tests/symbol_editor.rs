//! Independent symbol drafts, immutable publication, exact bodies and lifecycle/tab guards.
#[path = "support/symbol_fixture.rs"]
mod fixture;
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn ctx(b: &DesktopBridge) -> Value {
    let s = snap(b);
    if !s["symbol_editor"].is_null() {
        json!({"revision":s["revision"],"editor":s["symbol_editor"]["revision"],"selection":[],"view":null,"sheet":null,"focus":"canvas"})
    } else {
        json!({"revision":s["revision"],"selection":[],"view":s["views"][0]["id"],"sheet":s["sheets"][0]["id"],"focus":"canvas"})
    }
}
fn call(b: &mut DesktopBridge, mut r: Value) -> Result<Value, ecad_bridge::BridgeError> {
    if !matches!(r["type"].as_str(), Some("snapshot" | "symbol_preview")) {
        r["input"] = snap(b)["next_input"].clone();
    }
    b.handle(serde_json::from_value::<Request>(r).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(b: &mut DesktopBridge, id: &str) -> Result<Value, ecad_bridge::BridgeError> {
    let c = ctx(b);
    call(b, json!({"type":"action","context":c,"action":id}))
}
fn edit(b: &mut DesktopBridge, value: Value) -> Result<Value, ecad_bridge::BridgeError> {
    let c = ctx(b);
    call(b, json!({"type":"symbol_edit","context":c,"edit":value}))
}
#[test]
fn definition_edits_have_independent_history_and_publish_bodies_without_changing_occurrences() {
    let mut b = DesktopBridge::demo().unwrap();
    let project = snap(&b);
    action(&mut b, "symbol.new").unwrap();
    fixture::seed(&mut b);
    let initial = snap(&b)["symbol_editor"].clone();
    let pin = initial["pins"][0]["id"].clone();
    let old = ctx(&b);
    edit(&mut b,json!({"kind":"properties","name":"Custom block","pin":pin,"position":["-9000","8000"],"path":null,"points":null})).unwrap();
    let edited = snap(&b)["symbol_editor"].clone();
    assert_eq!(edited["name"], "Custom block");
    assert_eq!(snap(&b)["revision"], project["revision"]);
    assert_eq!(snap(&b)["scene"], project["scene"]);
    assert!(
        call(
            &mut b,
            json!({"type":"symbol_edit","context":old,"edit":{"kind":"remove_path","path":0}})
        )
        .is_err()
    );
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["symbol_editor"]["name"], initial["name"]);
    action(&mut b, "document.redo").unwrap();
    assert_eq!(snap(&b)["symbol_editor"]["pins"], edited["pins"]);
    action(&mut b, "symbol.save").unwrap();
    let published = snap(&b)["symbol_editor"]["published"].clone();
    assert!(!published.is_null());
    assert_eq!(snap(&b)["symbol_editor"]["dirty"], false);
    assert_eq!(snap(&b)["scene"], project["scene"]);
    let count = snap(&b)["symbol_choices"].as_array().unwrap().len();
    action(&mut b, "symbol.save").unwrap();
    assert_eq!(snap(&b)["symbol_choices"].as_array().unwrap().len(), count);
    edit(&mut b,json!({"kind":"properties","name":"Custom next","pin":null,"position":null,"path":null,"points":null})).unwrap();
    action(&mut b, "symbol.save").unwrap();
    assert_ne!(snap(&b)["symbol_editor"]["published"], published);
    action(&mut b, "symbol.close").unwrap();
    let c = ctx(&b);
    call(&mut b,json!({"type":"place_symbol","context":c,"device":null,"designation":"-CUSTOM","position":["30000","30000"],"symbol":published})).unwrap();
    let symbol = snap(&b)["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["shape"] == "symbol")
        .unwrap()
        .clone();
    assert_eq!(symbol["symbol"]["strokes"].as_array().unwrap().len(), 3);
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("custom.json");
    b.save_as(&file).unwrap();
    let stored = ecad_adapters::decode_project(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(stored.symbol_revisions().len(), 2);
    assert_eq!(stored.symbol_representations().len(), 1);
    let loaded = DesktopBridge::from_path(&file).unwrap();
    assert_eq!(snap(&loaded)["scene"], snap(&b)["scene"]);
}
#[test]
fn invalid_compound_fields_and_last_path_removal_are_atomic_and_retain_redo() {
    let mut b = DesktopBridge::demo().unwrap();
    action(&mut b, "symbol.new").unwrap();
    fixture::seed(&mut b);
    edit(&mut b,json!({"kind":"properties","name":"Edited","pin":null,"position":null,"path":null,"points":null})).unwrap();
    action(&mut b, "document.undo").unwrap();
    let before = snap(&b);
    assert!(edit(&mut b,json!({"kind":"properties","name":"Should rollback","pin":null,"position":null,"path":0,"points":[["0","0"],["0","0"]]})).is_err());
    assert_eq!(snap(&b)["symbol_editor"], before["symbol_editor"]);
    action(&mut b, "document.redo").unwrap();
    assert_eq!(snap(&b)["symbol_editor"]["name"], "Edited");
    edit(&mut b, json!({"kind":"remove_path","path":2})).unwrap();
    edit(&mut b, json!({"kind":"remove_path","path":1})).unwrap();
    edit(&mut b, json!({"kind":"remove_path","path":0})).unwrap();
    assert!(action(&mut b, "symbol.save").is_err());
}
#[test]
fn retained_drafts_guard_closing_project_replacement_pending_fields_and_wrong_tab_targets() {
    let mut b = DesktopBridge::demo().unwrap();
    action(&mut b, "symbol.new").unwrap();
    fixture::seed(&mut b);
    let opened = snap(&b);
    assert!(b.is_dirty());
    assert!(action(&mut b, "symbol.close").is_err());
    let c = ctx(&b);
    call(
        &mut b,
        json!({"type":"symbol_pending","context":c,"pending":true,"gesture":false}),
    )
    .unwrap();
    assert!(action(&mut b, "symbol.save").is_err());
    let c = ctx(&b);
    assert!(call(&mut b,json!({"type":"activate_editor","context":c,"target":{"kind":"sheet","project":opened["project_handle"],"sheet":opened["sheets"][0]["id"]}})).is_err());
    let c = ctx(&b);
    call(
        &mut b,
        json!({"type":"symbol_pending","context":c,"pending":false,"gesture":false}),
    )
    .unwrap();
    let c = ctx(&b);
    call(&mut b,json!({"type":"activate_editor","context":c,"target":{"kind":"sheet","project":opened["project_handle"],"sheet":opened["sheets"][0]["id"]}})).unwrap();
    assert!(snap(&b)["symbol_editor"].is_null());
    assert_eq!(snap(&b)["symbol_tab"]["dirty"], true);
    let c = ctx(&b);
    assert!(
        call(
            &mut b,
            json!({"type":"new_project","context":c,"discard":true})
        )
        .is_err()
    );
    let c = ctx(&b);
    assert!(call(&mut b,json!({"type":"activate_editor","context":c,"target":{"kind":"symbol","session":"wrong"}})).is_err());
    let c = ctx(&b);
    call(&mut b,json!({"type":"activate_editor","context":c,"target":{"kind":"symbol","session":opened["symbol_tab"]["session"]}})).unwrap();
    action(&mut b, "symbol.discard").unwrap();
    assert!(snap(&b)["symbol_tab"].is_null());
}
#[test]
fn primitive_previews_use_shared_geometry_and_only_the_closed_latest_token_commits() {
    let mut b = DesktopBridge::demo().unwrap();
    action(&mut b, "symbol.new").unwrap();
    fixture::seed(&mut b);
    let original = snap(&b)["symbol_editor"].clone();
    let c = ctx(&b);
    call(
        &mut b,
        json!({"type":"symbol_pending","context":c,"pending":false,"gesture":true}),
    )
    .unwrap();
    let c = ctx(&b);
    let old=call(&mut b,json!({"type":"symbol_preview","context":c,"edit":{"kind":"primitive","primitive":"line","start":["0","0"],"end":["30000","20000"]}})).unwrap()["symbol_primitive"].clone();
    let c = ctx(&b);
    let latest=call(&mut b,json!({"type":"symbol_preview","context":c,"edit":{"kind":"primitive","primitive":"rectangle","start":["0","0"],"end":["40000","25000"]}})).unwrap()["symbol_primitive"].clone();
    assert_eq!(snap(&b)["symbol_editor"], original);
    assert!(
        call(
            &mut b,
            json!({"type":"commit_symbol_primitive","token":old["token"]})
        )
        .is_err()
    );
    call(
        &mut b,
        json!({"type":"commit_symbol_primitive","token":latest["token"]}),
    )
    .unwrap();
    assert_eq!(snap(&b)["symbol_editor"]["strokes"], latest["strokes"]);
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["symbol_editor"]["strokes"], original["strokes"]);
}

#[test]
fn undoing_project_publication_marks_retained_draft_unsaved_and_redo_restores_its_checkpoint() {
    let mut b = DesktopBridge::demo().unwrap();
    action(&mut b, "symbol.new").unwrap();
    fixture::seed(&mut b);
    action(&mut b, "symbol.save").unwrap();
    let opened = snap(&b);
    let c = ctx(&b);
    call(&mut b,json!({"type":"activate_editor","context":c,"target":{"kind":"sheet","project":opened["project_handle"],"sheet":opened["sheets"][0]["id"]}})).unwrap();
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["symbol_tab"]["dirty"], true);
    assert!(snap(&b)["symbol_choices"].as_array().unwrap().is_empty());
    action(&mut b, "document.redo").unwrap();
    assert_eq!(snap(&b)["symbol_tab"]["dirty"], false);
    assert_eq!(snap(&b)["symbol_choices"].as_array().unwrap().len(), 1);
}

#[test]
fn variable_pins_retain_identity_validate_labels_remove_undo_and_map_real_terminals_explicitly() {
    let mut b = DesktopBridge::demo().unwrap();
    action(&mut b, "symbol.new").unwrap();
    fixture::seed(&mut b);
    let two = snap(&b)["symbol_editor"]["pins"].clone();
    action(&mut b, "symbol.pin.add").unwrap();
    let three = snap(&b)["symbol_editor"]["pins"].clone();
    assert_eq!(three.as_array().unwrap().len(), 3);
    let third = three
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["label"] == "3")
        .unwrap()
        .clone();
    let mut c = ctx(&b);
    c["symbol_selection"] = json!({"kind":"pin","id":third["id"]});
    call(
        &mut b,
        json!({"type":"action","context":c,"action":"symbol.pin.remove"}),
    )
    .unwrap();
    assert_eq!(snap(&b)["symbol_editor"]["pins"], two);
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["symbol_editor"]["pins"], three);
    let before = snap(&b);
    edit(&mut b,json!({"kind":"properties","name":"Unfinished","label":"1","pin":third["id"],"position":["0","15000"],"path":null,"points":null})).unwrap();
    assert!(action(&mut b, "symbol.save").is_err());
    action(&mut b, "document.undo").unwrap();
    assert_eq!(
        snap(&b)["symbol_editor"]["pins"],
        before["symbol_editor"]["pins"]
    );
    edit(&mut b,json!({"kind":"properties","name":"Three-pin block","label":"SIG","pin":third["id"],"position":["10000","20000"],"path":null,"points":null})).unwrap();
    action(&mut b, "symbol.save").unwrap();
    let body = snap(&b)["symbol_editor"].clone();
    let source = body["published"].clone();
    action(&mut b, "symbol.close").unwrap();
    let pins = body["pins"].as_array().unwrap();
    let number = |p: &Value| match p["label"].as_str().unwrap() {
        "1" => "11",
        "2" => "22",
        _ => "PE",
    };
    let mapping = pins
        .iter()
        .map(|p| json!({"pin":p["id"],"number":number(p),"terminal":null}))
        .collect::<Vec<_>>();
    let c = ctx(&b);
    call(&mut b,json!({"type":"place_symbol","context":c,"symbol":source,"mapping":mapping,"device":null,"designation":"-VARIABLE","position":["20000","20000"]})).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("variable.json");
    b.save_as(&file).unwrap();
    let stored = ecad_adapters::decode_project(&std::fs::read_to_string(&file).unwrap()).unwrap();
    let device = stored
        .devices()
        .find(|d| d.designation() == "-VARIABLE")
        .unwrap();
    assert_eq!(device.terminals().count(), 3);
    let existing = device.id().to_string();
    let targets = device
        .terminals()
        .map(|t| (t.number().to_owned(), t.id().to_string()))
        .collect::<std::collections::BTreeMap<_, _>>();
    // Explicitly exchange pin 1 and SIG, keeping complete real-device ownership.
    let swapped=pins.iter().map(|p|json!({"pin":p["id"],"number":null,"terminal":targets[if p["label"]=="1"{"PE"}else if p["label"]=="SIG"{"11"}else{"22"}]})).collect::<Vec<_>>();
    let before = snap(&b);
    let c = ctx(&b);
    call(&mut b,json!({"type":"place_symbol","context":c,"symbol":source,"mapping":swapped,"device":existing,"designation":"ignored","position":["80000","20000"]})).unwrap();
    let placed = snap(&b);
    assert_eq!(
        placed["objects"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["target"]["kind"] == "device")
            .count(),
        before["objects"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["target"]["kind"] == "device")
            .count()
    );
    assert!(
        placed["scene"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["shape"] == "anchor"
                && r["points"] == json!([[75.0, 25.0]])
                && r["label"] == "PE")
    );
    let mut duplicate = swapped.clone();
    duplicate[0]["terminal"] = duplicate[1]["terminal"].clone();
    let c = ctx(&b);
    assert!(call(&mut b,json!({"type":"place_symbol","context":c,"symbol":source,"mapping":duplicate,"device":existing,"designation":"ignored","position":["0","0"]})).is_err());
    assert_eq!(snap(&b)["revision"], placed["revision"]);
    let c = ctx(&b);
    assert!(call(&mut b,json!({"type":"place_symbol","context":c,"symbol":source,"mapping":[],"device":null,"designation":"-INVALID","position":["0","0"]})).is_err());
    let foreign = stored
        .devices()
        .find(|d| d.id() != device.id())
        .unwrap()
        .terminals()
        .next()
        .unwrap()
        .id()
        .to_string();
    let mut wrong_owner = swapped.clone();
    wrong_owner[0]["terminal"] = json!(foreign);
    let c = ctx(&b);
    assert!(call(&mut b,json!({"type":"place_symbol","context":c,"symbol":source,"mapping":wrong_owner,"device":existing,"designation":"ignored","position":["0","0"]})).is_err());
    let mut wrong_pin = swapped.clone();
    wrong_pin[0]["pin"] = json!("00000000000000000000000000000999");
    let c = ctx(&b);
    assert!(call(&mut b,json!({"type":"place_symbol","context":c,"symbol":source,"mapping":wrong_pin,"device":existing,"designation":"ignored","position":["0","0"]})).is_err());
    let mut duplicate_number = mapping.clone();
    duplicate_number[0]["number"] = duplicate_number[1]["number"].clone();
    let c = ctx(&b);
    assert!(call(&mut b,json!({"type":"place_symbol","context":c,"symbol":source,"mapping":duplicate_number,"device":null,"designation":"-DUPLICATE","position":["0","0"]})).is_err());
    assert_eq!(snap(&b)["revision"], placed["revision"]);
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
    action(&mut b, "document.redo").unwrap();
    assert_eq!(snap(&b)["scene"], placed["scene"]);
    action(&mut b, "document.save").unwrap();
    let loaded = DesktopBridge::from_path(&file).unwrap();
    assert_eq!(snap(&loaded)["scene"], placed["scene"]);
}
