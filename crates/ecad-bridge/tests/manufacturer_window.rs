//! Authenticated modeless manufacturer catalogue shares one document and retains exact imports.
use ecad_bridge::{DesktopBridge, WindowBridge, WindowRole};
use serde_json::{Value, json};
fn snapshot(host: &WindowBridge) -> Value {
    serde_json::to_value(host.controller().snapshot()).unwrap()["snapshot"].clone()
}
fn context(host: &WindowBridge) -> Value {
    let s = snapshot(host);
    json!({"revision":s["revision"],"selection":[],"view":s["views"][0]["id"],"sheet":s["sheets"][0]["id"],"focus":"workspace"})
}
fn query() -> Value {
    json!({"type":"manufacturer_library","request":{"operation":"query"}})
}
fn host(dir: &tempfile::TempDir) -> WindowBridge {
    let mut bridge = DesktopBridge::demo().unwrap();
    bridge
        .configure_manufacturer_store(dir.path().join("manufacturers.json"))
        .unwrap();
    bridge
        .configure_symbol_store(dir.path().join("symbols.json"))
        .unwrap();
    WindowBridge::new(bridge)
}
#[test]
fn manufacturer_role_is_read_scoped_replay_safe_and_has_an_independent_opening() {
    let dir = tempfile::tempdir().unwrap();
    let mut host = host(&dir);
    let role = WindowRole::ManufacturerLibrary;
    let client = host.connect(role).unwrap();
    let symbol = host.connect(WindowRole::SymbolLibrary).unwrap();
    let cable = host.connect(WindowRole::CableLibrary).unwrap();
    let before = snapshot(&host);
    host.set_context(context(&host), false).unwrap();
    host.open_manufacturer_library().unwrap();
    assert_eq!(host.manufacturer_window_state().opening, "1");
    assert_eq!(host.cable_window_state().opening, "0");
    assert_eq!(host.library_state().opening, "0");
    assert!(
        !host
            .dispatch(role, &client, query())
            .unwrap()
            .changes_projection()
    );
    assert!(
        !host
            .dispatch(
                role,
                &client,
                json!({"type":"symbol_library","request":{"operation":"query"}})
            )
            .unwrap()
            .changes_projection()
    );
    for request in [
        json!({"type":"snapshot"}),
        json!({"type":"action","action":"document.undo","context":context(&host),"input":"1"}),
        json!({"type":"cable_library","request":{"operation":"query"}}),
        json!({"type":"symbol_library","request":{"operation":"mutate","context":context(&host),"action":"library.symbols.new","values":{},"input":"1"}}),
    ] {
        assert!(host.dispatch(role, &client, request).is_err());
    }
    assert!(
        host.dispatch(WindowRole::SymbolLibrary, &symbol, query())
            .is_ok()
    );
    assert!(
        host.dispatch(WindowRole::CableLibrary, &cable, query())
            .is_err()
    );
    assert_eq!(snapshot(&host)["revision"], before["revision"]);
    assert_eq!(snapshot(&host)["scene"], before["scene"]);
    let next = host.connect(role).unwrap();
    assert!(host.dispatch(role, &client, query()).is_err());
    host.dispatch(role, &next, query()).unwrap();
    host.validate_client(WindowRole::SymbolLibrary, &symbol)
        .unwrap();
}
#[test]
fn manufacturer_pending_refocus_captured_import_and_main_undo_preserve_catalogue() {
    let dir = tempfile::tempdir().unwrap();
    let mut host = host(&dir);
    let role = WindowRole::ManufacturerLibrary;
    let client = host.connect(role).unwrap();
    let main = host.connect(WindowRole::Main).unwrap();
    let c = context(&host);
    host.set_context(c.clone(), false).unwrap();
    let before = snapshot(&host);
    let read = host.dispatch(role, &client, query()).unwrap();
    let token = serde_json::to_value(read.reply).unwrap()["manufacturer_library"]["token"].clone();
    let pending = host.dispatch(role, &client, json!({"type":"manufacturer_library","request":{"operation":"pending","pending":true,"expected":token,"input":"1"}})).unwrap();
    assert!(pending.changes_projection());
    assert!(host.manufacturer_pending());
    assert!(host.controller().is_dirty());
    host.open_manufacturer_library().unwrap();
    assert!(host.manufacturer_pending());
    assert!(!host.library_pending());
    assert!(!host.cable_pending());
    let publish = json!({"type":"manufacturer_library","request":{"operation":"mutate","context":c,"action":"library.manufacturer_parts.publish","expected":token,"input":"2","values":{"kind":"publish","base":null,"part":{"key":"00000000000000000000000000000001:00000000000000000000000000000001","manufacturer":"Window maker","order_code":"MODEL-1","description":"Window fixture","source":"Manual entry","kind":"device","interface":null,"terminals":[]}}}});
    host.set_context(c.clone(), true).unwrap();
    assert!(host.manufacturer_window_state().context.is_none());
    assert!(host.dispatch(role, &client, publish.clone()).is_err());
    host.set_context(c.clone(), false).unwrap();
    let mut stale = publish.clone();
    stale["request"]["context"]["sheet"] = Value::Null;
    assert!(host.dispatch(role, &client, stale).is_err());
    let saved = host.dispatch(role, &client, publish).unwrap();
    assert!(saved.changes_projection());
    assert!(!saved.updates_workspace());
    assert!(!host.manufacturer_pending());
    let row = serde_json::to_value(saved.reply).unwrap()["manufacturer_library"].clone();
    assert_eq!(snapshot(&host)["revision"], before["revision"]);
    let imported = host.dispatch(role, &client, json!({"type":"manufacturer_library","request":{"operation":"mutate","context":c,"action":"library.manufacturer_parts.import","expected":row["token"],"input":"3","values":{"kind":"selected","key":row["parts"][0]["key"]}}})).unwrap();
    assert_eq!(
        imported.destination, None,
        "Catalogue import is not a placement request"
    );
    assert!(imported.updates_workspace());
    assert_ne!(snapshot(&host)["revision"], before["revision"]);
    assert_eq!(snapshot(&host)["scene"], before["scene"]);
    host.dispatch(
        WindowRole::Main,
        &main,
        json!({"type":"action","action":"document.undo","context":context(&host),"input":"1"}),
    )
    .unwrap();
    let read = host.dispatch(role, &client, query()).unwrap();
    let row = serde_json::to_value(read.reply).unwrap()["manufacturer_library"].clone();
    assert_eq!(row["parts"].as_array().unwrap().len(), 1);
    assert!(
        !row["project_parts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["key"] == row["parts"][0]["key"])
    );
}
