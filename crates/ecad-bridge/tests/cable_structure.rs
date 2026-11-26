//! Captured construction review, proposal invalidation and explicit current-value CSV.
use ecad_adapters::*;
use ecad_app::ProjectStore;
use ecad_bridge::{DesktopBridge, Request};
use ecad_domain::*;
use serde_json::{Value, json};
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn context(b: &DesktopBridge) -> Value {
    json!({"revision":snap(b)["revision"],"selection":[],"view":null,"sheet":null,"focus":"workspace"})
}
fn call(b: &mut DesktopBridge, v: Value) -> Result<Value, ecad_bridge::BridgeError> {
    b.handle(serde_json::from_value::<Request>(v).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(b: &mut DesktopBridge, name: &str) -> Result<Value, ecad_bridge::BridgeError> {
    let ctx = context(b);
    let input = snap(b)["next_input"].clone();
    call(
        b,
        json!({"type":"action","action":name,"context":ctx,"input":input}),
    )
}
fn setup() -> (tempfile::TempDir, DesktopBridge) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cables.json");
    let mut p = Project::new(ProjectId::new(1).unwrap());
    for n in 1..=2 {
        p.insert_device(
            Device::new(
                DeviceId::new(n).unwrap(),
                format!("D{n}"),
                [Terminal::new(TerminalId::new(n).unwrap(), "1").unwrap()],
            )
            .unwrap(),
        )
        .unwrap();
    }
    for n in 1..=3 {
        p.insert_conductor(Conductor::new(ConductorId::new(n).unwrap(), None, None))
            .unwrap();
    }
    p.insert_cable(
        Cable::new(
            CableId::new(1).unwrap(),
            "C1",
            CableEndpoint::Device(DeviceId::new(1).unwrap()),
            CableEndpoint::Device(DeviceId::new(2).unwrap()),
            (1..=3).map(|n| ConductorId::new(n).unwrap()),
        )
        .unwrap(),
    )
    .unwrap();
    JsonFile::new(&path).save(&p).unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    b.open(&path).unwrap();
    (dir, b)
}
fn id(n: u128) -> String {
    format!("{n:032x}")
}
fn begin(b: &mut DesktopBridge) -> Value {
    action(b, "project.cables.edit").unwrap()["cables"].clone()
}
fn structure(row: &Value) -> Value {
    json!({"pairs":[{"id":row["structure_ids"]["pairs"][0],"cores":[id(1),id(2)]}],"shields":[{"id":row["structure_ids"]["shields"][0],"cores":[id(1),id(2)]}],"bonds":[{"id":row["structure_ids"]["bonds"][0],"shield":row["structure_ids"]["shields"][0],"end":"a","terminal":id(1)}]})
}
fn preview(
    b: &mut DesktopBridge,
    row: &Value,
    structure: Value,
) -> Result<Value, ecad_bridge::BridgeError> {
    call(b,json!({"type":"cables","request":{"operation":"preview","review":row["review"],"edit":{"kind":"structure","id":id(1),"structure":structure}}})).map(|r|r["cables"].clone())
}
fn finish(
    b: &mut DesktopBridge,
    op: &str,
    field: &str,
    value: Value,
) -> Result<Value, ecad_bridge::BridgeError> {
    let mut request = json!({"operation":op,"input":snap(b)["next_input"]});
    request[field] = value;
    call(b, json!({"type":"cables","request":request}))
}
#[test]
fn captured_structure_reviews_are_exact_one_step_edits_and_survive_offline_reopening() {
    let (dir, mut b) = setup();
    let initial = snap(&b);
    let key = b.revision_key();
    let row = begin(&mut b);
    assert!(b.is_dirty());
    assert_ne!(b.revision_key(), key);
    assert_eq!(snap(&b)["revision"], initial["revision"]);
    assert!(b.save_as(&dir.path().join("blocked.json")).is_err());
    let proposed = preview(&mut b, &row, structure(&row)).unwrap();
    assert_eq!(
        proposed["changes"][0]["before"]["structure"]["pairs"],
        json!([])
    );
    assert_eq!(
        proposed["changes"][0]["after"]["structure"]["bonds"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    finish(&mut b, "commit", "token", proposed["token"].clone()).unwrap();
    assert_eq!(snap(&b)["scene"], initial["scene"]);
    let path = dir.path().join("saved.json");
    b.save_as(&path).unwrap();
    let saved = JsonFile::new(&path).load().unwrap();
    assert_eq!(saved.cables().next().unwrap().structure().pairs().len(), 1);
    assert_eq!(saved.conductors().len(), 3);
    action(&mut b, "document.undo").unwrap();
    action(&mut b, "document.save").unwrap();
    assert!(
        JsonFile::new(&path)
            .load()
            .unwrap()
            .cables()
            .next()
            .unwrap()
            .structure()
            .is_empty()
    );
    action(&mut b, "document.redo").unwrap();
    action(&mut b, "document.save").unwrap();
    assert_eq!(JsonFile::new(&path).load().unwrap(), saved);
    b.open(&path).unwrap();
    let row = begin(&mut b);
    assert_eq!(
        row["cables"][0]["structure"]["bonds"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    finish(&mut b, "cancel", "review", row["review"].clone()).unwrap();
}
#[test]
fn invalid_matching_structure_preview_revokes_tokens_and_foreign_reviews_do_not() {
    let (_, mut b) = setup();
    let row = begin(&mut b);
    let good = preview(&mut b, &row, structure(&row)).unwrap();
    let mut foreign = row.clone();
    foreign["review"] = json!("foreign");
    assert!(preview(&mut b, &foreign, structure(&row)).is_err());
    finish(&mut b, "commit", "token", good["token"].clone()).unwrap();
    action(&mut b, "document.undo").unwrap();
    let row = begin(&mut b);
    for field in [
        "foreign_identity",
        "missing_screen",
        "duplicate_core",
        "unknown_field",
    ] {
        let good = preview(&mut b, &row, structure(&row)).unwrap();
        let mut bad = structure(&row);
        match field {
            "foreign_identity" => bad["pairs"][0]["id"] = json!(id(999)),
            "missing_screen" => bad["shields"] = json!([]),
            "duplicate_core" => bad["pairs"][0]["cores"] = json!([id(1), id(1)]),
            _ => bad["unknown"] = json!(true),
        }
        assert!(preview(&mut b, &row, bad).is_err());
        assert!(finish(&mut b, "commit", "token", good["token"].clone()).is_err());
    }
    finish(&mut b, "cancel", "review", row["review"].clone()).unwrap();
    action(&mut b, "document.redo").unwrap();
}
#[test]
fn explicit_structure_csv_uses_registered_action_and_captured_report_freshness() {
    let (_, mut b) = setup();
    assert_eq!(
        snap(&b)["actions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["id"] == "reports.cable_structure.export")
            .unwrap()["enabled"],
        true
    );
    let row = begin(&mut b);
    let good = preview(&mut b, &row, structure(&row)).unwrap();
    finish(&mut b, "commit", "token", good["token"].clone()).unwrap();
    let export = action(&mut b, "reports.cable_structure.export").unwrap();
    assert_eq!(export["wire_export"]["filename"], "cable-structure.csv");
    let input = snap(&b)["next_input"].clone();
    let output=call(&mut b,json!({"type":"report_export","token":export["wire_export"]["token"],"input":input,"cancel":false})).unwrap();
    let csv = output["wire_export"]["csv"].as_str().unwrap();
    assert!(csv.contains("screen_port"));
    assert!(csv.contains("screen_bond"));
    assert!(csv.contains("pair_member"));
    let export = action(&mut b, "reports.cable_structure.export").unwrap();
    action(&mut b, "document.undo").unwrap();
    let input = snap(&b)["next_input"].clone();
    assert_eq!(call(&mut b,json!({"type":"report_export","token":export["wire_export"]["token"],"input":input,"cancel":false})).unwrap_err().code,"stale");
}
