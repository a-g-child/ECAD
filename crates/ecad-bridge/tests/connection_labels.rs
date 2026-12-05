//! Captured authoring, geometry-only import review, live projection and exact lifecycle guards.
use ecad_adapters::*;
use ecad_app::ProjectStore;
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};
#[path = "../../ecad-adapters/tests/support/connection_label_fixture.rs"]
mod fixture;
fn snapshot(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn context(b: &DesktopBridge) -> Value {
    json!({"revision":snapshot(b)["revision"],"selection":[],"view":format!("{:032x}",1),"sheet":format!("{:032x}",1),"focus":"workspace"})
}
fn call(b: &mut DesktopBridge, v: Value) -> Result<Value, ecad_bridge::BridgeError> {
    b.handle(serde_json::from_value::<Request>(v).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(b: &mut DesktopBridge, id: &str) -> Value {
    let mut c = context(b);
    if matches!(id, "drawing.sheet.copy" | "drawing.sheet.paste") {
        c["focus"] = json!("tree");
    }
    let i = snapshot(b)["next_input"].clone();
    call(
        b,
        json!({"type":"action","action":id,"context":c,"input":i}),
    )
    .unwrap()
}
fn setup() -> (tempfile::TempDir, DesktopBridge) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("labels.json");
    JsonFile::new(&path).save(&fixture::fixture()).unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    b.open(&path).unwrap();
    (dir, b)
}
fn begin(b: &mut DesktopBridge) -> Value {
    action(b, "project.connection_labels.edit")["connection_labels"].clone()
}
fn preview(
    b: &mut DesktopBridge,
    r: &Value,
    edit: Value,
) -> Result<Value, ecad_bridge::BridgeError> {
    call(b,json!({"type":"connection_labels","request":{"operation":"preview","review":r["review"],"edit":edit}})).map(|v|v["connection_labels"].clone())
}
fn finish(
    b: &mut DesktopBridge,
    op: &str,
    key: &str,
    value: Value,
) -> Result<Value, ecad_bridge::BridgeError> {
    let mut r = json!({"operation":op,"input":snapshot(b)["next_input"]});
    r[key] = value;
    call(b, json!({"type":"connection_labels","request":r}))
}
#[test]
fn live_scene_retains_all_contacts_all_ends_and_source_physical_values_without_drawing_counting() {
    let (_dir, mut b) = setup();
    let initial = snapshot(&b);
    let mut selected = context(&b);
    selected["selection"] = json!([{"kind":"terminal","id":fixture::terminal(20).to_string()}]);
    let begin_input = snapshot(&b)["next_input"].clone();
    let captured=call(&mut b,json!({"type":"action","action":"project.connection_labels.edit","context":selected,"input":begin_input})).unwrap()["connection_labels"].clone();
    assert_eq!(captured["selected_device"], format!("{:032x}", 2));
    finish(&mut b, "cancel", "review", captured["review"].clone()).unwrap();
    let scene = &initial["connection_labels"][0];
    assert_eq!(scene["contacts"].as_array().unwrap().len(), 7);
    assert_eq!(
        scene["contacts"][0]["connections"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        scene["contacts"][1]["connections"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert!(
        scene["contacts"][6]["connections"][0]
            .as_str()
            .unwrap()
            .contains("Unconnected")
    );
    let mut c = context(&b);
    c["selection"] = json!([{"kind":"conductor","id":format!("{:032x}",1)}]);
    call(
        &mut b,
        json!({"type":"edit","context":c,"property":"wire_number","value":"LIVE-42"}),
    )
    .unwrap();
    assert!(
        snapshot(&b)["connection_labels"][0]["contacts"][0]["connections"][0]
            .as_str()
            .unwrap()
            .contains("LIVE-42")
    );
    let r = begin(&mut b);
    let mut l = r["labels"][0].clone();
    l["id"] = r["new_label"].clone();
    l["mapping"][6][1] = Value::Null;
    let p = preview(&mut b, &r, json!({"kind":"label","label":l})).unwrap();
    assert!(
        p["candidate"][1]["contacts"][6]["terminal"]
            .as_str()
            .unwrap()
            .contains("Unmapped")
    );
    finish(&mut b, "commit", "token", p["token"].clone()).unwrap();
    assert_eq!(
        snapshot(&b)["connection_labels"].as_array().unwrap().len(),
        2
    );
    assert_eq!(
        snapshot(&b)["objects"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|o| o["target"]["kind"] == "conductor")
            .count(),
        3
    );
    action(&mut b, "document.undo");
    assert_eq!(
        snapshot(&b)["connection_labels"].as_array().unwrap().len(),
        1
    );
}
#[test]
fn exact_editor_strings_orientation_and_style_survive_commit_undo_redo_and_reopen() {
    let (dir, mut b) = setup();
    action(&mut b, "document.save");
    let original = JsonFile::new(dir.path().join("labels.json"))
        .load()
        .unwrap();
    let r = begin(&mut b);
    assert!(b.is_dirty());
    let key = b.revision_key();
    let mut label = r["labels"][0].clone();
    let mappings = label["mapping"].clone();
    label["origin"] = json!(["9007199254740993", "-9007199254740993"]);
    label["face"] = json!("opposite");
    label["quarter_turns"] = json!("1");
    label["text_appearance"]["height"] = json!("2500");
    let p = preview(&mut b, &r, json!({"kind":"label","label":label})).unwrap();
    assert_ne!(key, b.revision_key());
    assert!(b.save_as(&dir.path().join("other.json")).is_err());
    finish(&mut b, "commit", "token", p["token"].clone()).unwrap();
    action(&mut b, "document.save");
    let saved = JsonFile::new(dir.path().join("labels.json"))
        .load()
        .unwrap();
    let l = saved.connection_labels().next().unwrap();
    assert_eq!(l.origin.x, 9_007_199_254_740_993);
    assert_eq!(l.quarter_turns, 1);
    assert_eq!(
        l.mapping,
        original.connection_labels().next().unwrap().mapping
    );
    let row = begin(&mut b);
    assert_eq!(row["labels"][0]["mapping"], mappings);
    assert_eq!(row["labels"][0]["origin"][0], "9007199254740993");
    finish(&mut b, "cancel", "review", row["review"].clone()).unwrap();
    action(&mut b, "document.undo");
    action(&mut b, "document.save");
    assert_eq!(
        JsonFile::new(dir.path().join("labels.json"))
            .load()
            .unwrap(),
        original
    );
    action(&mut b, "document.redo");
    action(&mut b, "document.save");
    assert_eq!(
        JsonFile::new(dir.path().join("labels.json"))
            .load()
            .unwrap(),
        saved
    );
}
#[test]
fn matching_invalid_previews_revoke_tokens_foreign_reviews_do_not_and_reload_retains_draft() {
    let (_dir, mut b) = setup();
    let initial = snapshot(&b);
    let row = begin(&mut b);
    let valid = preview(
        &mut b,
        &row,
        json!({"kind":"device","designation":"-J7","contacts":"7"}),
    )
    .unwrap();
    let mut foreign = row.clone();
    foreign["review"] = json!("foreign");
    assert!(preview(&mut b, &foreign, json!({"kind":"remove","id":"bad"})).is_err());
    let recovered = serde_json::to_value(b.snapshot()).unwrap()["connection_labels"].clone();
    assert_eq!(recovered["draft"]["contacts"], "7");
    assert_eq!(recovered["token"], valid["token"]);
    assert!(
        preview(
            &mut b,
            &row,
            json!({"kind":"device","designation":"-J7","contacts":"0"})
        )
        .is_err()
    );
    assert!(finish(&mut b, "commit", "token", valid["token"].clone()).is_err());
    assert_eq!(snapshot(&b)["revision"], initial["revision"]);
    let ctx = context(&b);
    assert!(
        call(
            &mut b,
            json!({"type":"edit","context":ctx,"property":"device_designation","value":"bad"})
        )
        .is_err()
    );
    let p = preview(
        &mut b,
        &row,
        json!({"kind":"device","designation":"-J7","contacts":"7"}),
    )
    .unwrap();
    let input = snapshot(&b)["next_input"].clone();
    finish(&mut b, "commit", "token", p["token"].clone()).unwrap();
    assert!(call(&mut b,json!({"type":"connection_labels","request":{"operation":"commit","token":p["token"],"input":input}})).is_err());
    assert_eq!(
        snapshot(&b)["objects"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|o| o["parent"]["id"] == row["new_device"])
            .count(),
        7
    );
}
#[test]
fn immutable_local_copy_and_legacy_import_keep_assignments_unapplied_and_reject_wrong_reference() {
    let (_dir, mut b) = setup();
    let row = begin(&mut b);
    let mut profile = row["profiles"][0].clone();
    assert!(preview(&mut b, &row, json!({"kind":"profile","profile":profile})).is_err());
    profile["key"] = row["new_profile"].clone();
    profile["name"] = json!("Custom seven");
    profile["contacts"][0]["position"] = json!(["-12345", "1000"]);
    let p = preview(&mut b, &row, json!({"kind":"profile","profile":profile})).unwrap();
    finish(&mut b, "commit", "token", p["token"].clone()).unwrap();
    let row = begin(&mut b);
    assert_eq!(row["profiles"].as_array().unwrap().len(), 2);
    assert_ne!(row["labels"][0]["profile"], row["new_profile"]);
    let source=json!({"document_version":1,"name":"Legacy","source":"Schematic test","view":"front","gender":"male","next_id":2,"next_contact":2,"items":[{"id":1,"kind":"pin","x":0.0,"y":0.0,"angle":0.0,"number":"1","radius":10.0,"label":"DO NOT WIRE","color":"#123456"}],"label_options":{"pin_table":true}}).to_string();
    let before = snapshot(&b)["connection_labels"].clone();
    let p = preview(
        &mut b,
        &row,
        json!({"kind":"import","text":source,"micrometres_per_unit":"100"}),
    )
    .unwrap();
    assert_eq!(p["unapplied"][0][1], "DO NOT WIRE");
    assert_eq!(p["presentation"]["pin_table"], true);
    assert!(p["candidate_profile"]["opposite"].is_null());
    assert!(!p["diagnostics"].as_array().unwrap().is_empty());
    finish(&mut b, "commit", "token", p["token"].clone()).unwrap();
    assert_eq!(snapshot(&b)["connection_labels"], before);
}
#[test]
fn human_references_follow_actual_scopes_and_disambiguate_equal_names_by_identity() {
    use ecad_domain::*;
    let mut p = fixture::fixture();
    for (n, name) in [(1, "Panel A"), (2, "Panel B")] {
        let scope = SubsystemId::new(n).unwrap();
        p.insert_subsystem(Subsystem::new(scope, name, None).unwrap())
            .unwrap();
        let device = DeviceId::new(n + 10).unwrap();
        let terminal = TerminalId::new(n + 100).unwrap();
        p.insert_device(
            Device::new(device, "-J1", [Terminal::new(terminal, "1").unwrap()])
                .unwrap()
                .in_subsystem(scope),
        )
        .unwrap();
        let mut l = fixture::label();
        l.id = ConnectionLabelId::new(n + 10).unwrap();
        l.device = device;
        for t in l.mapping.values_mut() {
            *t = None;
        }
        l.mapping.insert(fixture::contact(1), Some(terminal));
        p.upsert_connection_label(l).unwrap();
    }
    p.insert_device(Device::new(DeviceId::new(20).unwrap(), "-X1", []).unwrap())
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("qualified.json");
    JsonFile::new(&path).save(&p).unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    b.open(&path).unwrap();
    let rows = snapshot(&b)["connection_labels"].clone();
    for (n, name) in [(11, "Panel A/-J1:1"), (12, "Panel B/-J1:1")] {
        let row = rows
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["device"] == DeviceId::new(n).unwrap().to_string())
            .unwrap();
        assert_eq!(row["contacts"][0]["terminal"], name);
    }
    assert!(
        rows[0]["contacts"][0]["terminal"]
            .as_str()
            .unwrap()
            .contains(&DeviceId::new(1).unwrap().to_string())
    );
}

#[test]
fn sheet_copy_retains_sheet_owned_connection_labels_and_undo_restores_source() {
    let (_dir, mut b) = setup();
    let before = snapshot(&b);
    for action in ["drawing.sheet.copy", "drawing.sheet.paste"] {
        let mut canvas = context(&b);
        canvas["focus"] = json!("canvas");
        let input = snapshot(&b)["next_input"].clone();
        assert!(
            call(
                &mut b,
                json!({"type":"action", "action":action, "context":canvas, "input":input})
            )
            .is_err()
        );
    }
    let capture = action(&mut b, "drawing.sheet.copy");
    assert_eq!(capture["snapshot"]["revision"], before["revision"]);
    let reply = action(&mut b, "drawing.sheet.paste");
    let copied = reply["snapshot"]["connection_labels"]
        .as_array()
        .unwrap()
        .iter()
        .find(|label| label["sheet"] == reply["activate_sheet"])
        .unwrap();
    let original = &before["connection_labels"][0];
    assert_ne!(copied["id"], original["id"]);
    assert_eq!(copied["contacts"], original["contacts"]);
    action(&mut b, "document.undo");
    assert_eq!(
        snapshot(&b)["connection_labels"],
        before["connection_labels"]
    );
    action(&mut b, "document.redo");
    assert_eq!(
        snapshot(&b)["connection_labels"],
        reply["snapshot"]["connection_labels"]
    );
}
