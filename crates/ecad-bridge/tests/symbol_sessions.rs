//! Multiple symbol drafts retain exact histories/checkpoints and never accept another session's input.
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
    if r["type"] == "symbol_library" && r["request"]["operation"] == "mutate" {
        r["request"]["input"] = snap(b)["next_input"].clone();
    } else if r["type"] != "symbol_preview" && r["type"] != "symbol_library" {
        r["input"] = snap(b)["next_input"].clone();
    }
    b.handle(serde_json::from_value::<Request>(r).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(b: &mut DesktopBridge, id: &str) {
    let c = ctx(b);
    call(b, json!({"type":"action","action":id,"context":c})).unwrap();
}
fn name(b: &mut DesktopBridge, name: &str) {
    let c = ctx(b);
    call(
        b,
        json!({"type":"symbol_edit","context":c,"edit":{"kind":"properties","name":name}}),
    )
    .unwrap();
}
fn activate(b: &mut DesktopBridge, target: Value) {
    let c = ctx(b);
    call(
        b,
        json!({"type":"activate_editor","context":c,"target":target}),
    )
    .unwrap();
}
fn symbol(session: &Value) -> Value {
    json!({"kind":"symbol","session":session})
}
fn library(
    b: &mut DesktopBridge,
    id: &str,
    values: Value,
) -> Result<Value, ecad_bridge::BridgeError> {
    let c = ctx(b);
    call(
        b,
        json!({"type":"symbol_library","request":{"operation":"mutate","action":id,"context":c,"values":values}}),
    )
}
fn sheet(b: &DesktopBridge) -> Value {
    let s = snap(b);
    json!({"kind":"sheet","project":s["project_handle"],"sheet":s["sheets"][0]["id"]})
}
#[test]
fn dirty_drafts_switch_independently_and_hidden_project_checkpoints_reconcile_on_undo() {
    let mut b = DesktopBridge::demo().unwrap();
    let before = snap(&b);
    action(&mut b, "symbol.new");
    fixture::seed(&mut b);
    let a = snap(&b)["symbol_tab"]["session"].clone();
    name(&mut b, "Alpha");
    let alpha = snap(&b)["symbol_editor"].clone();
    action(&mut b, "symbol.new");
    fixture::seed(&mut b);
    let beta = snap(&b)["symbol_tab"]["session"].clone();
    name(&mut b, "Beta");
    assert_eq!(snap(&b)["symbol_tabs"].as_array().unwrap().len(), 2);
    let old = ctx(&b);
    activate(&mut b, symbol(&a));
    assert_eq!(snap(&b)["symbol_editor"], alpha);
    assert!(
        call(
            &mut b,
            json!({"type":"symbol_edit","context":old,"edit":{"kind":"properties","name":"Wrong"}})
        )
        .is_err()
    );
    action(&mut b, "symbol.save");
    assert_eq!(snap(&b)["symbol_editor"]["dirty"], false);
    activate(&mut b, symbol(&beta));
    action(&mut b, "document.undo");
    assert_eq!(snap(&b)["symbol_editor"]["name"], "Generic two-pin device");
    action(&mut b, "document.redo");
    assert_eq!(snap(&b)["symbol_editor"]["name"], "Beta");
    let target = sheet(&b);
    activate(&mut b, target);
    assert!(b.is_dirty()); // Includes inactive Beta even when its project is otherwise clean.
    action(&mut b, "document.undo"); // Removes Alpha's project publication while both drafts are hidden.
    assert_eq!(snap(&b)["scene"], before["scene"]);
    assert!(
        snap(&b)["symbol_tabs"]
            .as_array()
            .unwrap()
            .iter()
            .all(|t| t["dirty"] == true)
    );
    activate(&mut b, symbol(&a));
    assert_eq!(snap(&b)["symbol_editor"]["name"], "Alpha");
    action(&mut b, "symbol.discard");
    assert!(snap(&b)["symbol_editor"].is_null());
    assert_eq!(snap(&b)["symbol_tabs"].as_array().unwrap().len(), 1);
    assert!(b.is_dirty());
    activate(&mut b, symbol(&beta));
    assert_eq!(snap(&b)["symbol_editor"]["name"], "Beta");
    action(&mut b, "symbol.discard");
    assert_eq!(b.is_dirty(), snap(&b)["dirty"].as_bool().unwrap());
}
#[test]
fn exact_library_bases_reactivate_dirty_sessions_and_failed_save_preserves_other_drafts() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("symbols.json");
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_symbol_store(&path).unwrap();
    library(&mut b, "library.symbols.new", json!({})).unwrap();
    fixture::seed(&mut b);
    name(&mut b, "One");
    library(
        &mut b,
        "symbol.library.publish",
        json!({"description":"Preserve"}),
    )
    .unwrap();
    let first = snap(&b)["symbol_editor"]["published"].clone();
    let a = snap(&b)["symbol_tab"]["session"].clone();
    name(&mut b, "One modified");
    library(&mut b, "library.symbols.new", json!({})).unwrap();
    fixture::seed(&mut b);
    name(&mut b, "Two");
    let two = snap(&b)["symbol_editor"].clone();
    let other = snap(&b)["symbol_tab"]["session"].clone();
    library(
        &mut b,
        "library.symbols.edit",
        json!({"source":"library","key":first}),
    )
    .unwrap();
    assert_eq!(snap(&b)["symbol_tab"]["session"], a);
    assert_eq!(snap(&b)["symbol_editor"]["name"], "One modified");
    let lock = ecad_adapters::SymbolLibraryFile::new(&path)
        .lock_path()
        .unwrap();
    std::fs::write(&lock, "held").unwrap();
    assert!(library(&mut b, "symbol.library.publish", json!({})).is_err());
    assert_eq!(snap(&b)["symbol_editor"]["dirty"], true);
    activate(&mut b, symbol(&other));
    assert_eq!(snap(&b)["symbol_editor"], two);
    activate(&mut b, symbol(&a));
    std::fs::remove_file(lock).unwrap();
    library(&mut b, "symbol.library.publish", json!({})).unwrap();
    library(
        &mut b,
        "library.symbols.edit",
        json!({"source":"library","key":first}),
    )
    .unwrap();
    assert_ne!(snap(&b)["symbol_tab"]["session"], a);
    assert_eq!(snap(&b)["symbol_editor"]["name"], "One");
    assert_eq!(snap(&b)["symbol_tabs"].as_array().unwrap().len(), 3);
    assert_eq!(snap(&b)["symbol_tab"]["save_to"], "library");
}
#[test]
fn pending_fields_and_closed_pin_proposals_cannot_cross_session_boundaries() {
    let mut b = DesktopBridge::demo().unwrap();
    action(&mut b, "symbol.new");
    fixture::seed(&mut b);
    let a = snap(&b)["symbol_tab"]["session"].clone();
    action(&mut b, "symbol.new");
    fixture::seed(&mut b);
    let other = snap(&b)["symbol_tab"]["session"].clone();
    activate(&mut b, symbol(&a));
    let c = ctx(&b);
    call(
        &mut b,
        json!({"type":"symbol_pending","context":c,"pending":true,"gesture":false}),
    )
    .unwrap();
    let c = ctx(&b);
    assert!(
        call(
            &mut b,
            json!({"type":"activate_editor","context":c,"target":symbol(&other)})
        )
        .is_err()
    );
    call(
        &mut b,
        json!({"type":"symbol_pending","context":c,"pending":false,"gesture":true}),
    )
    .unwrap();
    let proposal = call(&mut b, json!({"type":"symbol_preview","context":c,"edit":{"kind":"add_pin","label":"3","position":["1550","2400"],"pointer_grid":[{"field":"position","capture":{"grid":{"spacing":"1000","enabled":true},"tolerance_um":1000,"suppressed":false}}]}})).unwrap();
    assert!(
        proposal["symbol_primitive"]["pins"]
            .as_object()
            .unwrap()
            .values()
            .any(|p| *p == json!(["2000", "2000"]))
    );
    let token = proposal["symbol_primitive"]["token"].clone();
    action(&mut b, "placement.cancel");
    activate(&mut b, symbol(&other));
    assert!(
        call(
            &mut b,
            json!({"type":"commit_symbol_primitive","token":token})
        )
        .is_err()
    );
    activate(&mut b, symbol(&a));
    assert_eq!(
        snap(&b)["symbol_editor"]["pins"].as_array().unwrap().len(),
        2
    );
}

#[test]
fn restoring_a_hidden_publication_restores_its_checkpoint_without_erasing_local_history() {
    let mut b = DesktopBridge::demo().unwrap();
    action(&mut b, "symbol.new");
    fixture::seed(&mut b);
    name(&mut b, "Saved Alpha");
    action(&mut b, "symbol.save");
    let a = snap(&b)["symbol_tab"]["session"].clone();
    name(&mut b, "Edited Alpha");
    action(&mut b, "symbol.new");
    fixture::seed(&mut b);
    let target = sheet(&b);
    activate(&mut b, target);
    action(&mut b, "document.undo");
    action(&mut b, "document.redo");
    activate(&mut b, symbol(&a));
    assert_eq!(snap(&b)["symbol_editor"]["dirty"], true);
    action(&mut b, "document.undo");
    assert_eq!(snap(&b)["symbol_editor"]["name"], "Saved Alpha");
    assert_eq!(snap(&b)["symbol_editor"]["dirty"], false);
    action(&mut b, "document.redo");
    assert_eq!(snap(&b)["symbol_editor"]["name"], "Edited Alpha");
    assert_eq!(snap(&b)["symbol_editor"]["dirty"], true);
}
