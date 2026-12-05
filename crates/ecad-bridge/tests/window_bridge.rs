//! Two authenticated window roles share one controller, replay stream and exact handoffs.
use ecad_bridge::{DesktopBridge, WindowBridge, WindowRole};
use serde_json::{Value, json};
fn snapshot(h: &WindowBridge) -> Value {
    serde_json::to_value(h.controller().snapshot()).unwrap()["snapshot"].clone()
}
fn context(h: &WindowBridge) -> Value {
    let s = snapshot(h);
    if !s["symbol_editor"].is_null() {
        json!({"revision":s["revision"],"editor":s["symbol_editor"]["revision"],"selection":[],"view":null,"sheet":null,"focus":"workspace"})
    } else {
        json!({"revision":s["revision"],"selection":[],"view":s["views"][0]["id"],"sheet":s["sheets"][0]["id"],"focus":"workspace"})
    }
}
fn mutation(context: &Value, input: &str, action: &str, values: Value) -> Value {
    json!({"type":"symbol_library","request":{"operation":"mutate","context":context,"input":input,"action":action,"values":values}})
}
#[test]
fn windows_allocate_global_inputs_reject_replays_and_never_change_editor_on_query() {
    let dir = tempfile::tempdir().unwrap();
    let mut bridge = DesktopBridge::demo().unwrap();
    bridge
        .configure_symbol_store(dir.path().join("symbols.json"))
        .unwrap();
    let mut h = WindowBridge::new(bridge);
    h.connect(WindowRole::Main).unwrap();
    h.connect(WindowRole::SymbolLibrary).unwrap();
    let c = context(&h);
    h.set_context(c.clone(), false).unwrap();
    let before = snapshot(&h);
    let read = h
        .dispatch(
            WindowRole::SymbolLibrary,
            "1",
            json!({"type":"symbol_library","request":{"operation":"query"}}),
        )
        .unwrap();
    assert!(
        !read.changes_projection(),
        "Queries must not broadcast themselves into a refresh loop"
    );
    assert_eq!(snapshot(&h)["scene"], before["scene"]);
    assert_eq!(snapshot(&h)["symbol_editor"], Value::Null);
    let q = mutation(&c, "1", "library.symbols.category", json!({"name":"First"}));
    h.dispatch(WindowRole::Main, "1", q.clone()).unwrap();
    // Identical local input IDs from different windows are distinct host inputs.
    h.dispatch(
        WindowRole::SymbolLibrary,
        "1",
        mutation(
            &c,
            "1",
            "library.symbols.category",
            json!({"name":"Second"}),
        ),
    )
    .unwrap();
    assert_eq!(snapshot(&h)["next_input"], "3");
    assert!(h.dispatch(WindowRole::Main, "1", q).is_err());
    assert!(
        h.dispatch(
            WindowRole::SymbolLibrary,
            "1",
            json!({"type":"action","context":c,"action":"document.undo","input":"2"})
        )
        .is_err()
    );
    assert!(
        h.dispatch(WindowRole::SymbolLibrary, "1", json!({"type":"snapshot"}))
            .is_err()
    );
    assert_eq!(snapshot(&h)["scene"], before["scene"]);
    assert_eq!(snapshot(&h)["revision"], before["revision"]);
}
#[test]
fn captured_destinations_busy_main_and_pending_fields_are_guarded_independently() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_symbol_store(dir.path().join("symbols.json"))
        .unwrap();
    let mut h = WindowBridge::new(b);
    h.connect(WindowRole::Main).unwrap();
    h.connect(WindowRole::SymbolLibrary).unwrap();
    let c = context(&h);
    h.set_context(c.clone(), true).unwrap();
    assert!(h.library_state().context.is_none());
    let create = mutation(&c, "1", "library.symbols.new", json!({}));
    assert!(
        h.dispatch(WindowRole::SymbolLibrary, "1", create.clone())
            .is_err()
    );
    h.set_context(c.clone(), false).unwrap();
    // A different sheet capture cannot retarget an earlier accepted intent.
    let mut wrong = c.clone();
    wrong["sheet"] = Value::Null;
    assert!(
        h.dispatch(
            WindowRole::SymbolLibrary,
            "1",
            mutation(&wrong, "1", "library.symbols.new", json!({}))
        )
        .is_err()
    );
    let query = h
        .dispatch(
            WindowRole::SymbolLibrary,
            "1",
            json!({"type":"symbol_library","request":{"operation":"query"}}),
        )
        .unwrap();
    let q = serde_json::to_value(query.reply).unwrap();
    let key = &q["symbol_library"]["revisions"][0]["body"]["key"];
    let reply = h
        .dispatch(
            WindowRole::SymbolLibrary,
            "1",
            mutation(
                &c,
                "1",
                "library.symbols.place",
                json!({"key":key,"source":"builtin"}),
            ),
        )
        .unwrap();
    assert_eq!(reply.destination, Some(c.clone()));
    assert!(reply.updates_workspace());
    assert_eq!(snapshot(&h)["symbol_editor"], Value::Null);
    h.dispatch(WindowRole::SymbolLibrary, "1",json!({"type":"symbol_library","request":{"operation":"pending","pending":true,"input":"2"}})).unwrap();
    assert!(h.library_pending());
    assert!(h.controller().is_dirty());
    assert!(h.open_library(true, false).is_err());
    h.open_library(false, false).unwrap(); // Refocus never discards pending fields.
    h.dispatch(WindowRole::SymbolLibrary, "1",json!({"type":"symbol_library","request":{"operation":"pending","pending":false,"input":"3"}})).unwrap();
    assert!(!h.library_pending());
    h.dispatch(
        WindowRole::SymbolLibrary,
        "1",
        mutation(&c, "4", "library.symbols.new", json!({})),
    )
    .unwrap();
    assert!(h.controller().is_dirty());
    assert!(!h.library_pending());
    assert!(h.library_state().context.is_none()); // Main must reconcile the newly active editor first.
    let editor = context(&h);
    h.set_context(editor, false).unwrap();
    assert!(h.library_state().context.is_some());
    assert!(
        h.dispatch(
            WindowRole::SymbolLibrary,
            "1",
            mutation(&c, "5", "library.symbols.new", json!({}))
        )
        .is_err()
    );
}

#[test]
fn reconnecting_a_page_accepts_new_local_inputs_and_rejects_delayed_old_page_delivery() {
    let mut h = WindowBridge::new(DesktopBridge::demo().unwrap());
    let old = h.connect(WindowRole::Main).unwrap();
    h.dispatch(WindowRole::Main, &old, json!({"type":"snapshot"}))
        .unwrap();
    let new = h.connect(WindowRole::Main).unwrap();
    assert_ne!(old, new);
    assert!(
        h.dispatch(WindowRole::Main, &old, json!({"type":"snapshot"}))
            .is_err()
    );
    h.dispatch(WindowRole::Main, &new, json!({"type":"snapshot"}))
        .unwrap();
    assert!(h.library_state().context.is_none());
}

#[test]
fn cable_window_has_its_own_capture_inputs_and_pending_guard() {
    let dir = tempfile::tempdir().unwrap();
    let mut bridge = DesktopBridge::demo().unwrap();
    bridge
        .configure_cable_store(dir.path().join("cables.json"))
        .unwrap();
    let mut host = WindowBridge::new(bridge);
    let cable = WindowRole::CableLibrary;
    let client = host.connect(cable).unwrap();
    let captured = context(&host);
    host.set_context(captured.clone(), false).unwrap();
    host.open_cable_library(true).unwrap();
    assert!(host.cable_window_state().new_cable);
    assert_eq!(host.library_state().opening, "0");
    let query = json!({"type":"cable_library","request":{"operation":"query"}});
    let read = host.dispatch(cable, &client, query).unwrap();
    assert!(!read.changes_projection());
    let data = serde_json::to_value(read.reply).unwrap();
    let token = &data["cable_library"]["token"];
    assert!(
        host.dispatch(cable, &client, json!({"type":"snapshot"}))
            .is_err()
    );
    host.dispatch(cable,&client,json!({"type":"cable_library","request":{"operation":"pending","expected":token,"input":"1","pending":true}})).unwrap();
    assert!(host.cable_pending());
    assert!(!host.library_pending());
    assert!(host.open_cable_library(true).is_err());
    host.set_context(captured.clone(), true).unwrap();
    assert!(host.dispatch(cable,&client,json!({"type":"cable_library","request":{"operation":"mutate","context":captured,"expected":token,"action":"library.cables.category","input":"2","values":{"kind":"category","name":"Bad","id":null,"parent":null}}})).is_err());
    host.dispatch(cable,&client,json!({"type":"cable_library","request":{"operation":"pending","expected":token,"input":"2","pending":false}})).unwrap();
    assert!(!host.cable_pending());
}

#[test]
fn template_window_creates_drafts_only_in_the_captured_ready_editor() {
    let dir = tempfile::tempdir().unwrap();
    let mut bridge = DesktopBridge::demo().unwrap();
    bridge
        .configure_template_store(dir.path().join("templates.json"))
        .unwrap();
    let mut host = WindowBridge::new(bridge);
    let main = host.connect(WindowRole::Main).unwrap();
    let library = host.connect(WindowRole::TemplateLibrary).unwrap();
    let project = context(&host);
    host.dispatch(
        WindowRole::Main,
        &main,
        json!({"type":"action","context":project,"action":"library.templates","input":"1"}),
    )
    .unwrap();
    let snapshot_before = snapshot(&host);
    let captured = json!({"revision":snapshot_before["revision"], "editor":snapshot_before["template_editor"]["revision"], "view":null, "sheet":null, "selection":[], "focus":"workspace"});
    let request = |action| json!({"type":"template_operation","action":action,"context":captured,"source":null,"values":null,"input":"1"});
    host.set_context(captured.clone(), true).unwrap();
    assert!(
        host.dispatch(
            WindowRole::TemplateLibrary,
            &library,
            request("template.new")
        )
        .is_err()
    );
    host.set_context(captured.clone(), false).unwrap();
    assert!(
        host.dispatch(
            WindowRole::TemplateLibrary,
            &library,
            request("document.save")
        )
        .is_err()
    );
    assert!(
        host.dispatch(
            WindowRole::TemplateLibrary,
            &library,
            request("template.new")
        )
        .unwrap()
        .updates_workspace()
    );
    let after = snapshot(&host);
    assert_eq!(after["template_editor"]["dirty"], true);
    assert_ne!(
        after["template_editor"]["definition"],
        snapshot_before["template_editor"]["definition"]
    );
    assert_eq!(after["revision"], snapshot_before["revision"]);
}
