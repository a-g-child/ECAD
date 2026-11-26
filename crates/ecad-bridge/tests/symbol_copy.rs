//! Save-as-new keeps the source session/history and installs a copy only after successful storage.
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn context(b: &DesktopBridge) -> Value {
    let s = snap(b);
    json!({"revision":s["revision"],"editor":s["symbol_editor"]["revision"],"selection":[],"focus":"canvas"})
}
fn call(b: &mut DesktopBridge, mut r: Value) -> Result<Value, ecad_bridge::BridgeError> {
    r["input"] = snap(b)["next_input"].clone();
    b.handle(serde_json::from_value::<Request>(r).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(b: &mut DesktopBridge, id: &str) {
    let c = context(b);
    call(b, json!({"type":"action","action":id,"context":c})).unwrap();
}
fn edit(b: &mut DesktopBridge, edit: Value) -> Result<Value, ecad_bridge::BridgeError> {
    let c = context(b);
    call(b, json!({"type":"symbol_edit","context":c,"edit":edit}))
}
fn activate(b: &mut DesktopBridge, session: &Value) {
    let c = context(b);
    call(
        b,
        json!({"type":"activate_editor","context":c,"target":{"kind":"symbol","session":session}}),
    )
    .unwrap();
}
fn source(b: &mut DesktopBridge) -> Value {
    action(b, "symbol.open");
    edit(b, json!({"kind":"properties","name":"Edited source"})).unwrap();
    snap(b)
}
#[test]
fn library_copy_has_new_ids_keeps_source_history_and_project_isolation() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("symbols.json");
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_symbol_store(&file).unwrap();
    let before = source(&mut b);
    let old_session = before["symbol_tab"]["session"].clone();
    action(&mut b, "symbol.save_as_new");
    edit(
        &mut b,
        json!({"kind":"save_as_new","name":"Independent library symbol","destination":"library"}),
    )
    .unwrap();
    let copied = snap(&b);
    assert_eq!(copied["symbol_tabs"].as_array().unwrap().len(), 2);
    assert_ne!(copied["symbol_tab"]["session"], old_session);
    assert_eq!(copied["symbol_editor"]["dirty"], false);
    assert_eq!(copied["symbol_tab"]["save_to"], "library");
    assert_eq!(copied["revision"], before["revision"]);
    for field in ["pins", "artwork"] {
        for item in copied["symbol_editor"][field].as_array().unwrap() {
            assert!(
                !before["symbol_editor"][field]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|old| old["id"] == item["id"])
            );
        }
    }
    let library =
        ecad_adapters::decode_symbol_library(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(library.definitions().count(), 1);
    activate(&mut b, &old_session);
    assert_eq!(snap(&b)["symbol_editor"], before["symbol_editor"]);
    action(&mut b, "document.undo");
    assert_eq!(snap(&b)["symbol_editor"]["name"], "Generic two-pin device");
    action(&mut b, "document.redo");
    assert_eq!(
        snap(&b)["symbol_editor"]["artwork"],
        before["symbol_editor"]["artwork"]
    );
    let retained = snap(&b)["symbol_editor"].clone();
    // Simulate an independent writer after this publisher observed the file.
    let mut external: Value =
        serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    external["definitions"][0]["description"] = json!("External writer");
    let bytes = serde_json::to_string_pretty(&external).unwrap();
    std::fs::write(&file, &bytes).unwrap();
    action(&mut b, "symbol.save_as_new");
    assert!(
        edit(
            &mut b,
            json!({"kind":"save_as_new","name":"Failed copy","destination":"library"})
        )
        .is_err()
    );
    assert_eq!(snap(&b)["symbol_editor"], retained);
    assert_eq!(snap(&b)["symbol_tabs"], copied["symbol_tabs"]);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), bytes);
    action(&mut b, "placement.cancel");
    let mut stale = context(&b);
    edit(&mut b, json!({"kind":"properties","name":"Later"})).unwrap();
    assert!(call(&mut b,json!({"type":"symbol_edit","context":stale.take(),"edit":{"kind":"save_as_new","name":"Wrong","destination":"project"}})).is_err());
}
#[test]
fn project_copy_is_one_project_command_with_exact_hidden_checkpoint_history() {
    let mut b = DesktopBridge::demo().unwrap();
    let before = source(&mut b);
    assert!(
        edit(
            &mut b,
            json!({"kind":"save_as_new","name":"Unreviewed","destination":"project"})
        )
        .is_err()
    );
    action(&mut b, "symbol.save_as_new");
    edit(
        &mut b,
        json!({"kind":"save_as_new","name":"Project copy","destination":"project"}),
    )
    .unwrap();
    let copied = snap(&b);
    assert_eq!(copied["symbol_editor"]["dirty"], false);
    assert_eq!(copied["symbol_choices"].as_array().unwrap().len(), 1);
    assert_eq!(copied["scene"], before["scene"]);
    let c = context(&b);
    call(&mut b,json!({"type":"activate_editor","context":c,"target":{"kind":"sheet","project":copied["project_handle"],"sheet":copied["sheets"][0]["id"]}})).unwrap();
    action(&mut b, "document.undo");
    assert_eq!(snap(&b)["symbol_choices"], json!([]));
    action(&mut b, "document.redo");
    assert_eq!(snap(&b)["symbol_choices"], copied["symbol_choices"]);
    activate(&mut b, &copied["symbol_tab"]["session"]);
    assert_eq!(snap(&b)["symbol_editor"], copied["symbol_editor"]);
    assert!(
        edit(
            &mut b,
            json!({"kind":"save_as_new","name":" ","destination":"project"})
        )
        .is_err()
    );
    assert!(
        edit(
            &mut b,
            json!({"kind":"save_as_new","name":"Invalid","destination":"somewhere"})
        )
        .is_err()
    );
    assert_eq!(snap(&b)["symbol_editor"], copied["symbol_editor"]);
}
