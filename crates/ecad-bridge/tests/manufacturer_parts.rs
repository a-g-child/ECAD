//! Captured desktop manufacturer reviews retain raw drafts and commit only explicit valid maps.
use ecad_adapters::*;
use ecad_app::ProjectStore;
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};
#[allow(dead_code)]
#[path = "../../ecad-adapters/tests/support/manufacturer_part_fixture.rs"]
mod fixture;
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn call(b: &mut DesktopBridge, v: Value) -> Result<Value, ecad_bridge::BridgeError> {
    b.handle(serde_json::from_value::<Request>(v).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(b: &mut DesktopBridge, id: &str) -> Result<Value, ecad_bridge::BridgeError> {
    let s = snap(b);
    call(
        b,
        json!({"type":"action","action":id,"context":{"revision":s["revision"],"selection":[],"view":null,"sheet":null,"focus":"workspace"},"input":s["next_input"]}),
    )
}
fn setup() -> (tempfile::TempDir, DesktopBridge) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("p.json");
    JsonFile::new(&path).save(&fixture::project()).unwrap();
    let b = DesktopBridge::from_path(&path).unwrap();
    (dir, b)
}
fn begin(b: &mut DesktopBridge) -> Value {
    action(b, "project.manufacturer_parts.edit").unwrap()["manufacturer_parts"].clone()
}
fn edit(row: &Value) -> Value {
    let interface = json!({"family":"Fictional test family","keying":"A","gender":"socket"});
    let contacts = row["new_contacts"].as_array().unwrap();
    let terminals = &row["devices"][0]["terminals"];
    json!({"device":row["devices"][0]["id"],"source":{"key":row["new_part"],"manufacturer":"Fictional maker","order_code":"TEST-ONLY","description":"Fixture only","source":"Local fictional declarations","kind":"connector","interface":interface,"terminals":(0..3).map(|i|json!({"id":contacts[i],"designation":format!("P{}",i+1),"roles":["signal"],"max_voltage_mv":u64::MAX.to_string(),"max_current_ma":"1000"})).collect::<Vec<_>>()},"state":{"requirements":{"kind":"connector","interface":interface,"terminals":(0..2).map(|i|json!({"terminal":terminals[i][0],"role":"signal","voltage_mv":"24000","current_ma":"1000"})).collect::<Vec<_>>()},"assignment":{"part":row["new_part"],"terminals":[[contacts[0],terminals[1][0]],[contacts[1],terminals[0][0]],[contacts[2],null]],"allow_unverified":false}}})
}
fn preview(b: &mut DesktopBridge, r: &Value, e: Value) -> Value {
    call(b,json!({"type":"manufacturer_parts","request":{"operation":"preview","review":r["review"],"edit":e}})).unwrap()["manufacturer_parts"].clone()
}
fn commit(b: &mut DesktopBridge, r: &Value) -> Result<Value, ecad_bridge::BridgeError> {
    let input = snap(b)["next_input"].clone();
    call(
        b,
        json!({"type":"manufacturer_parts","request":{"operation":"commit","token":r["token"],"input":input}}),
    )
}
fn cancel(b: &mut DesktopBridge, r: &Value) -> Value {
    let input = snap(b)["next_input"].clone();
    call(b,json!({"type":"manufacturer_parts","request":{"operation":"cancel","review":r["review"],"input":input}})).unwrap()
}
#[test]
fn explicit_map_commit_undo_redo_save_and_reopen_preserve_actual_equipment() {
    let (dir, mut b) = setup();
    let baseline = JsonFile::new(dir.path().join("p.json"))
        .with_saved_templates()
        .load()
        .unwrap();
    let before = snap(&b);
    let r = begin(&mut b);
    assert!(b.is_dirty());
    let revision = b.revision_key();
    let proposed = edit(&r);
    let p = preview(&mut b, &r, proposed.clone());
    assert!(p["token"].is_string());
    assert_eq!(p["findings"], json!([]));
    assert_eq!(snap(&b)["revision"], before["revision"]);
    assert_ne!(b.revision_key(), revision);
    commit(&mut b, &p).unwrap();
    action(&mut b, "document.save").unwrap();
    let file = dir.path().join("p.json");
    let selected = decode_project(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(selected.devices().count(), 2);
    assert_eq!(
        selected.device(fixture::device()),
        fixture::project().device(fixture::device())
    );
    let selected_state = selected.device_part_state(fixture::device()).unwrap();
    assert_eq!(
        selected_state
            .assignment
            .as_ref()
            .unwrap()
            .terminals
            .values()
            .filter(|t| t.is_none())
            .count(),
        1
    );
    action(&mut b, "document.undo").unwrap();
    action(&mut b, "document.save").unwrap();
    assert_eq!(
        decode_project(&std::fs::read_to_string(&file).unwrap()).unwrap(),
        baseline
    );
    action(&mut b, "document.redo").unwrap();
    action(&mut b, "document.save").unwrap();
    assert_eq!(
        decode_project(&std::fs::read_to_string(&file).unwrap()).unwrap(),
        selected
    );
    let mut reopened = DesktopBridge::from_path(&file).unwrap();
    let saved = begin(&mut reopened);
    assert_eq!(saved["parts"].as_array().unwrap().len(), 1);
    assert_eq!(saved["devices"][0]["status"], "Checked declarations");
    cancel(&mut reopened, &saved);
}
#[test]
fn unknowns_and_hard_mismatches_remain_visible_and_old_tokens_never_commit() {
    let (_dir, mut b) = setup();
    let r = begin(&mut b);
    let good = preview(&mut b, &r, edit(&r));
    let mut e = edit(&r);
    e["state"]["requirements"]["terminals"][0]["current_ma"] = json!("1001");
    e["state"]["assignment"]["allow_unverified"] = json!(true);
    let bad = preview(&mut b, &r, e);
    assert!(bad["token"].is_null());
    assert!(
        bad["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["code"] == "CurrentExceeded" && f["incompatible"] == true)
    );
    assert!(commit(&mut b, &good).is_err());
    let mut e = edit(&r);
    e["state"]["requirements"]["terminals"] = json!([]);
    let unknown = preview(&mut b, &r, e.clone());
    assert!(unknown["token"].is_null());
    assert_eq!(unknown["findings"].as_array().unwrap().len(), 6);
    e["state"]["assignment"]["allow_unverified"] = json!(true);
    let accepted = preview(&mut b, &r, e);
    assert!(accepted["token"].is_string());
    assert_eq!(accepted["findings"].as_array().unwrap().len(), 6);
    commit(&mut b, &accepted).unwrap();
    let next = begin(&mut b);
    assert_eq!(next["devices"][0]["status"], "Unverified");
    cancel(&mut b, &next);
}
#[test]
fn unfinished_drafts_survive_snapshot_invalidate_proposals_and_guard_lifecycle() {
    let (dir, mut b) = setup();
    let original = snap(&b);
    let r = begin(&mut b);
    let accepted = preview(&mut b, &r, edit(&r));
    let mut unfinished = edit(&r);
    unfinished["source"]["manufacturer"] = json!("");
    unfinished["state"]["requirements"]["terminals"][0]["voltage_mv"] =
        json!("unfinished exact input");
    call(&mut b,json!({"type":"manufacturer_parts","request":{"operation":"draft","review":r["review"],"edit":unfinished}})).unwrap();
    let recovered = serde_json::to_value(b.snapshot()).unwrap()["manufacturer_parts"].clone();
    assert_eq!(recovered["draft"], unfinished);
    assert!(recovered["token"].is_null());
    assert!(commit(&mut b, &accepted).is_err());
    for name in [
        "document.undo",
        "document.save",
        "project.connection_labels.edit",
        "project.manufacturer_parts.edit",
    ] {
        assert!(action(&mut b, name).is_err());
    }
    assert!(b.save_as(&dir.path().join("other.json")).is_err());
    assert!(b.open(&dir.path().join("p.json")).is_err());
    assert_eq!(snap(&b)["revision"], original["revision"]);
    cancel(&mut b, &r);
    assert!(!b.is_dirty());
    assert_eq!(snap(&b)["revision"], original["revision"]);
    let newer = begin(&mut b);
    let stale_input = snap(&b)["next_input"].clone();
    cancel(&mut b, &newer);
    assert!(call(&mut b,json!({"type":"manufacturer_parts","request":{"operation":"cancel","review":newer["review"],"input":stale_input}})).is_err());
}
#[test]
fn malformed_maps_unknown_payloads_foreign_ids_and_replaced_reviews_cannot_edit() {
    let (_dir, mut b) = setup();
    let r = begin(&mut b);
    let revision = snap(&b)["revision"].clone();
    for n in 0..6 {
        let mut e = edit(&r);
        match n {
            0 => {
                e["state"]["assignment"]["terminals"][0][1] =
                    e["state"]["assignment"]["terminals"][1][1].clone()
            }
            1 => {
                e["state"]["assignment"]["terminals"]
                    .as_array_mut()
                    .unwrap()
                    .pop();
            }
            2 => {
                e["state"]["assignment"]["terminals"][0][1] =
                    json!("00000000000000000000000000009999")
            }
            3 => e["source"]["terminals"][0]["max_current_ma"] = json!(1000),
            4 => e["extra"] = json!(true),
            _ => {
                e["source"]["key"] =
                    json!("00000000000000000000000000000001:00000000000000000000000000000001")
            }
        }
        let bad = preview(&mut b, &r, e);
        assert!(bad["token"].is_null());
        assert!(bad["error"].is_string());
        assert_eq!(snap(&b)["revision"], revision);
    }
    assert!(serde_json::from_value::<Request>(json!({"type":"manufacturer_parts","request":{"operation":"cancel","review":"r","input":"1","extra":true}})).is_err());
    cancel(&mut b, &r);
    let next = begin(&mut b);
    assert!(call(&mut b,json!({"type":"manufacturer_parts","request":{"operation":"preview","review":r["review"],"edit":edit(&r)}})).is_err());
    cancel(&mut b, &next);
}
#[test]
fn pinned_devices_are_visible_but_selection_requires_make_local() {
    use ecad_app::{Session, instance_commands};
    use ecad_domain::*;
    use std::sync::Arc;
    let root = SubsystemId::new(1).unwrap();
    let reference = DefinitionRef::new(
        DefinitionId::new(1).unwrap(),
        DefinitionRevisionId::new(1).unwrap(),
    );
    let mut source = Project::new(ProjectId::new(9).unwrap());
    source
        .insert_subsystem(Subsystem::new(root, "Module", None).unwrap())
        .unwrap();
    source
        .insert_device(
            fixture::project()
                .device(fixture::device())
                .unwrap()
                .clone()
                .in_subsystem(root),
        )
        .unwrap();
    let body = Arc::new(SubsystemRevision::new(reference, root, source).unwrap());
    let mut p = Project::new(ProjectId::new(1).unwrap());
    p.insert_definition(body.clone()).unwrap();
    let ids = RandomIds::instance_ids(&body, InstanceLimits::default()).unwrap();
    let mut session = Session::new(p);
    session
        .execute_batch(
            session.revision(),
            instance_commands(
                session.project(),
                reference,
                ids,
                None,
                "Placed",
                InstanceLimits::default(),
            )
            .unwrap(),
        )
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("p.json");
    JsonFile::new(&path).save(session.project()).unwrap();
    let mut b = DesktopBridge::from_path(&path).unwrap();
    let revision = snap(&b)["revision"].clone();
    let r = begin(&mut b);
    assert_eq!(r["devices"][0]["editable"], false);
    let result = preview(&mut b, &r, edit(&r));
    assert!(result["token"].is_null());
    assert!(result["error"].as_str().unwrap().contains("Make local"));
    assert_eq!(snap(&b)["revision"], revision);
    cancel(&mut b, &r);
}
