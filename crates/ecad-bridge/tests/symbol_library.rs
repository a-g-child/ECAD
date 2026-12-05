//! External symbol revision trees and project/editor handoffs keep their histories independent.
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
        json!({"revision":s["revision"],"editor":s["symbol_editor"]["revision"],"selection":[],"focus":"canvas"})
    } else {
        json!({"revision":s["revision"],"selection":[],"view":s["views"][0]["id"],"sheet":s["sheets"][0]["id"],"focus":"canvas"})
    }
}
fn call(b: &mut DesktopBridge, mut r: Value) -> Result<Value, ecad_bridge::BridgeError> {
    if r["type"] == "symbol_library"
        && matches!(
            r["request"]["operation"].as_str(),
            Some("mutate" | "pending")
        )
    {
        r["request"]["input"] = snap(b)["next_input"].clone();
    } else if r["type"] != "symbol_library" {
        r["input"] = snap(b)["next_input"].clone();
    }
    b.handle(serde_json::from_value::<Request>(r).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn mutate(
    b: &mut DesktopBridge,
    action: &str,
    values: Value,
) -> Result<Value, ecad_bridge::BridgeError> {
    let c = ctx(b);
    let response = call(
        b,
        json!({"type":"symbol_library","request":{"operation":"mutate","context":c,"action":action,"values":values}}),
    );
    if response.is_ok() && action == "library.symbols.new" {
        fixture::seed(b);
    }
    response
}
fn query(b: &mut DesktopBridge) -> Value {
    call(
        b,
        json!({"type":"symbol_library","request":{"operation":"query"}}),
    )
    .unwrap()["symbol_library"]
        .clone()
}
fn action(b: &mut DesktopBridge, id: &str) {
    let c = ctx(b);
    call(b, json!({"type":"action","context":c,"action":id})).unwrap();
}
fn rename(b: &mut DesktopBridge, name: &str) {
    let c = ctx(b);
    call(
        b,
        json!({"type":"symbol_edit","context":c,"edit":{"kind":"properties","name":name}}),
    )
    .unwrap();
}
fn library_rows(v: &Value) -> Vec<Value> {
    v["revisions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["source"] == "library")
        .cloned()
        .collect()
}
#[test]
fn published_revisions_can_be_placed_then_permanently_deleted_without_changing_project() {
    let dir = tempfile::tempdir().unwrap();
    let library = dir.path().join("symbols.json");
    let project = dir.path().join("project.json");
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_symbol_store(&library).unwrap();
    let initial = snap(&b);
    assert_eq!(query(&mut b)["categories"], json!([]));
    assert!(!library.exists());
    let q = mutate(
        &mut b,
        "library.symbols.category",
        json!({"name":"Connectors"}),
    )
    .unwrap()["symbol_library"]
        .clone();
    let category = q["categories"][0]["id"].clone();
    mutate(&mut b, "library.symbols.new", json!({})).unwrap();
    rename(&mut b, "Relay");
    mutate(
        &mut b,
        "symbol.library.publish",
        json!({"category":category,"description":"Control coil","tags":["relay"]}),
    )
    .unwrap();
    let first = library_rows(&query(&mut b))[0].clone();
    assert_eq!(first["number"], "1");
    assert_eq!(snap(&b)["symbol_editor"]["dirty"], false);
    rename(&mut b, "Relay revised");
    mutate(&mut b, "symbol.library.publish", json!({})).unwrap();
    let rows = library_rows(&query(&mut b));
    assert_eq!(rows.len(), 2);
    let second = rows.iter().find(|r| r["number"] == "2").unwrap().clone();
    assert_eq!(second["recommended"], true);
    assert_eq!(second["category"], category);
    assert_eq!(second["description"], "Control coil");
    assert_eq!(second["tags"], json!(["relay"]));
    assert_eq!(
        rows.iter().find(|r| r["number"] == "1").unwrap()["body"],
        first["body"]
    );
    mutate(
        &mut b,
        "library.symbols.recommend",
        json!({"key":first["body"]["key"],"source":"library"}),
    )
    .unwrap();
    assert!(
        mutate(
            &mut b,
            "library.symbols.remove",
            json!({"key":first["body"]["key"],"source":"library"})
        )
        .is_err()
    );
    assert!(mutate(&mut b, "library.symbols.remove", json!({"key":first["body"]["key"], "source":"library", "confirmed_revisions":[first["body"]["key"]]})).is_err());
    assert_eq!(library_rows(&query(&mut b)).len(), 2);
    action(&mut b, "symbol.close");
    let reply = mutate(
        &mut b,
        "library.symbols.place",
        json!({"key":first["body"]["key"],"source":"library"}),
    )
    .unwrap();
    assert_eq!(reply["request"], "place_device");
    assert_eq!(reply["library_selection"], first["body"]["key"]);
    assert_eq!(snap(&b)["revision"], initial["revision"]);
    let c = ctx(&b);
    call(&mut b,json!({"type":"place_symbol","context":c,"device":null,"designation":"-LIB","position":["20000","20000"],"symbol":first["body"]["key"]})).unwrap();
    let placed = snap(&b);
    let symbol = placed["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["target"]["kind"] == "symbol")
        .unwrap();
    let link = placed["object_links"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["drawing"] == symbol["target"])
        .unwrap();
    assert_eq!(link["view"], symbol["view"]);
    let mut source_context = ctx(&b);
    source_context["selection"] = json!([link["sources"][0]]);
    let choice = call(&mut b, json!({"type":"action","action":"selection.locate_on_drawing","context":source_context,"input":placed["next_input"]})).unwrap();
    assert!(
        choice["object_locations"]["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["target"] == symbol["target"])
    );
    assert_eq!(
        link["sources"],
        json!([{"kind":"device","id":symbol["symbol"]["device"]}])
    );
    assert!(
        placed["scene"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["shape"] == "symbol" && r["label"] == "-LIB")
    );
    b.save_as(&project).unwrap();
    mutate(
        &mut b,
        "library.symbols.remove",
        json!({"key":first["body"]["key"],"source":"library", "confirmed_revisions":[first["body"]["key"],second["body"]["key"]]}),
    )
    .unwrap();
    mutate(&mut b, "library.symbols.reload", json!({})).unwrap();
    assert!(library_rows(&query(&mut b)).is_empty());
    assert_eq!(snap(&b)["scene"], placed["scene"]);
    std::fs::remove_file(&library).unwrap();
    let reopened = DesktopBridge::from_path(&project).unwrap();
    assert_eq!(snap(&reopened)["scene"], placed["scene"]);
    action(&mut b, "document.undo");
    assert_eq!(snap(&b)["scene"], initial["scene"]);
    action(&mut b, "document.redo");
    assert_eq!(snap(&b)["scene"], placed["scene"]);
}
#[test]
fn failed_and_stale_publications_preserve_drafts_and_observed_catalogue() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("symbols.json");
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_symbol_store(&path).unwrap();
    mutate(&mut b, "library.symbols.new", json!({})).unwrap();
    rename(&mut b, "First");
    mutate(&mut b, "symbol.library.publish", json!({})).unwrap();
    let before = query(&mut b);
    let lock = ecad_adapters::SymbolLibraryFile::new(&path)
        .lock_path()
        .unwrap();
    std::fs::write(&lock, "held").unwrap();
    rename(&mut b, "Unsaved change");
    assert!(mutate(&mut b, "symbol.library.publish", json!({})).is_err());
    assert_eq!(snap(&b)["symbol_editor"]["dirty"], true);
    assert_eq!(query(&mut b), before);
    assert!(lock.exists());
    std::fs::remove_file(lock).unwrap();
    let mut other = DesktopBridge::demo().unwrap();
    other.configure_symbol_store(&path).unwrap();
    query(&mut other);
    mutate(&mut b, "symbol.library.publish", json!({})).unwrap();
    assert!(
        mutate(
            &mut other,
            "library.symbols.category",
            json!({"name":"Stale"})
        )
        .is_err()
    );
    assert_eq!(query(&mut other), before);
    let c = ctx(&b);
    rename(&mut b, "Newer");
    let input = snap(&b)["next_input"].clone();
    assert!(call(&mut b,json!({"type":"symbol_library","request":{"operation":"mutate","context":c,"action":"symbol.library.publish","values":{},"input":input}})).is_err());
    assert_eq!(library_rows(&query(&mut b)).len(), 2);
}

#[test]
fn builtin_edits_keep_identity_and_confirmed_deletion_survives_reload() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_symbol_store(dir.path().join("symbols.json"))
        .unwrap();
    let before = query(&mut b);
    let built = before["revisions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["source"] == "builtin")
        .unwrap();
    mutate(
        &mut b,
        "library.symbols.edit",
        json!({"key":built["body"]["key"],"source":"builtin"}),
    )
    .unwrap();
    rename(&mut b, "My connector");
    mutate(&mut b, "symbol.library.publish", json!({})).unwrap();
    let after = query(&mut b);
    let rows = after["revisions"].as_array().unwrap();
    assert!(!rows.contains(built));
    let edited = rows
        .iter()
        .find(|r| r["body"]["name"] == "My connector")
        .unwrap();
    assert_eq!(edited["definition"], built["definition"]);
    assert_eq!(edited["number"], "2");
    assert!(
        rows.iter()
            .any(|r| r["source"] == "library" && r["body"] == built["body"])
    );
    mutate(
        &mut b,
        "library.symbols.remove",
        json!({"key":edited["body"]["key"],"source":"library","confirmed_revisions":[edited["body"]["key"],built["body"]["key"]]}),
    )
    .unwrap();
    mutate(&mut b, "library.symbols.reload", json!({})).unwrap();
    assert!(
        !query(&mut b)["revisions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["definition"] == built["definition"])
    );
    assert!(mutate(&mut b, "symbol.library.publish", json!({})).is_err());
    let untouched = rows.iter().find(|r| r["source"] == "builtin").unwrap();
    mutate(
        &mut b,
        "library.symbols.remove",
        json!({"key":untouched["body"]["key"],"source":"builtin","confirmed_revisions":[untouched["body"]["key"]]}),
    )
    .unwrap();
    mutate(&mut b, "library.symbols.reload", json!({})).unwrap();
    assert!(
        !query(&mut b)["revisions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["definition"] == untouched["definition"])
    );
}

#[test]
fn duplication_starts_a_fresh_unsaved_definition_without_publishing_or_losing_dirty_work() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_symbol_store(dir.path().join("symbols.json"))
        .unwrap();
    let built = query(&mut b)["revisions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["source"] == "builtin")
        .unwrap()
        .clone();
    mutate(
        &mut b,
        "library.symbols.duplicate",
        json!({"key":built["body"]["key"],"source":"builtin"}),
    )
    .unwrap();
    let draft = snap(&b)["symbol_editor"].clone();
    assert_eq!(draft["dirty"], true);
    assert_ne!(draft["name"], built["body"]["name"]);
    assert!(draft["pins"].as_array().unwrap().iter().all(|p| {
        built["body"]["pins"]
            .as_array()
            .unwrap()
            .iter()
            .all(|old| old["id"] != p["id"])
    }));
    let session = snap(&b)["symbol_tab"]["session"].clone();
    mutate(&mut b, "library.symbols.new", json!({})).unwrap();
    assert_eq!(snap(&b)["symbol_tabs"].as_array().unwrap().len(), 2);
    action(&mut b, "symbol.discard");
    let c = ctx(&b);
    call(
        &mut b,
        json!({"type":"activate_editor","context":c,"target":{"kind":"symbol","session":session}}),
    )
    .unwrap();
    assert_eq!(snap(&b)["symbol_editor"], draft);
    assert!(library_rows(&query(&mut b)).is_empty());
    action(&mut b, "symbol.discard");
    assert!(snap(&b)["symbol_editor"].is_null());
    assert!(library_rows(&query(&mut b)).is_empty());
}

#[test]
fn pending_library_fields_protect_lifecycle_and_recover_without_project_history_changes() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_symbol_store(dir.path().join("symbols.json"))
        .unwrap();
    query(&mut b);
    let before = snap(&b);
    let key = b.revision_key();
    call(
        &mut b,
        json!({"type":"symbol_library","request":{"operation":"pending","pending":true}}),
    )
    .unwrap();
    assert!(b.is_dirty());
    assert_ne!(b.revision_key(), key);
    assert_eq!(snap(&b)["revision"], before["revision"]);
    assert_eq!(query(&mut b)["pending"], true);
    assert!(b.save_as(&dir.path().join("blocked.json")).is_err());
    assert!(mutate(&mut b, "library.symbols.new", json!({})).is_err());
    call(
        &mut b,
        json!({"type":"symbol_library","request":{"operation":"pending","pending":false}}),
    )
    .unwrap();
    assert!(!b.is_dirty());
    call(
        &mut b,
        json!({"type":"symbol_library","request":{"operation":"pending","pending":true}}),
    )
    .unwrap();
    mutate(
        &mut b,
        "library.symbols.category",
        json!({"name":"Recovered"}),
    )
    .unwrap();
    assert_eq!(query(&mut b)["pending"], false);
    assert!(!b.is_dirty());
    assert_eq!(snap(&b)["scene"], before["scene"]);
}
