//! Captured bridge membership, exact lifecycle and separate export regression.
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
    let path = dir.path().join("input.json");
    let mut p = Project::new(ProjectId::new(1).unwrap());
    for n in 1..=3 {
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
    p.insert_conductor(Conductor::new(
        ConductorId::new(1).unwrap(),
        Some(TerminalId::new(1).unwrap()),
        None,
    ))
    .unwrap();
    JsonFile::new(&path).save(&p).unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    b.open(&path).unwrap();
    (dir, b)
}
fn begin(b: &mut DesktopBridge) -> Value {
    for id in [
        "project.terminal_bridges.edit",
        "reports.terminal_bridges.export",
    ] {
        assert_eq!(
            snap(b)["actions"]
                .as_array()
                .unwrap()
                .iter()
                .find(|a| a["id"] == id)
                .unwrap()["enabled"],
            true
        );
    }
    action(b, "project.terminal_bridges.edit").unwrap()["terminal_bridges"].clone()
}
fn edit(row: &Value, members: &[u128]) -> Value {
    json!({"kind":"upsert","id":row["new_id"],"subsystem":null,"terminals":members.iter().map(|n|format!("{n:032x}")).collect::<Vec<_>>()})
}
fn preview(
    b: &mut DesktopBridge,
    row: &Value,
    edit: Value,
) -> Result<Value, ecad_bridge::BridgeError> {
    call(b,json!({"type":"terminal_bridges","request":{"operation":"preview","review":row["review"],"edit":edit}})).map(|v|v["terminal_bridges"].clone())
}
fn finish(
    b: &mut DesktopBridge,
    operation: &str,
    field: &str,
    value: Value,
) -> Result<Value, ecad_bridge::BridgeError> {
    let input = snap(b)["next_input"].clone();
    let mut request = json!({"operation":operation,"input":input});
    request[field] = value;
    call(b, json!({"type":"terminal_bridges","request":request}))
}
#[test]
fn captured_membership_is_read_only_until_commit_and_exactly_restored_by_history() {
    let (dir, mut b) = setup();
    let initial = snap(&b);
    let key = b.revision_key();
    let row = begin(&mut b);
    assert!(b.is_dirty());
    assert_ne!(b.revision_key(), key);
    assert_eq!(snap(&b)["revision"], initial["revision"]);
    assert!(b.save_as(&dir.path().join("blocked.json")).is_err());
    assert!(action(&mut b, "document.undo").is_err());
    let proposal = preview(&mut b, &row, edit(&row, &[1, 2])).unwrap();
    assert_eq!(proposal["change"]["before"], Value::Null);
    finish(&mut b, "commit", "token", proposal["token"].clone()).unwrap();
    assert!(finish(&mut b, "commit", "token", proposal["token"].clone()).is_err());
    let path = dir.path().join("saved.json");
    b.save_as(&path).unwrap();
    let saved = JsonFile::new(&path).load().unwrap();
    assert_eq!(saved.terminal_bridges().len(), 1);
    assert_eq!(saved.conductors().len(), 1);
    assert_eq!(snap(&b)["scene"], initial["scene"]);
    action(&mut b, "document.undo").unwrap();
    action(&mut b, "document.save").unwrap();
    assert!(
        JsonFile::new(&path)
            .load()
            .unwrap()
            .terminal_bridges()
            .len()
            == 0
    );
    action(&mut b, "document.redo").unwrap();
    action(&mut b, "document.save").unwrap();
    assert_eq!(
        encode_project(&saved).unwrap(),
        encode_project(&JsonFile::new(&path).load().unwrap()).unwrap()
    );
    b.open(&path).unwrap();
    let row = begin(&mut b);
    assert_eq!(row["bridges"].as_array().unwrap().len(), 1);
    finish(&mut b, "cancel", "review", row["review"].clone()).unwrap();
}
#[test]
fn invalid_matching_preview_revokes_tokens_foreign_review_does_not_and_cancel_preserves_redo() {
    let (_, mut b) = setup();
    let initial = snap(&b);
    let row = begin(&mut b);
    let good = preview(&mut b, &row, edit(&row, &[1, 2])).unwrap();
    let mut foreign = row.clone();
    foreign["review"] = json!("foreign");
    assert!(preview(&mut b, &foreign, edit(&row, &[1, 2])).is_err());
    assert!(preview(&mut b, &row, edit(&row, &[1])).is_err());
    assert!(finish(&mut b, "commit", "token", good["token"].clone()).is_err());
    assert_eq!(snap(&b)["revision"], initial["revision"]);
    let good = preview(&mut b, &row, edit(&row, &[1, 2])).unwrap();
    finish(&mut b, "commit", "token", good["token"].clone()).unwrap();
    action(&mut b, "document.undo").unwrap();
    let row = begin(&mut b);
    finish(&mut b, "cancel", "review", row["review"].clone()).unwrap();
    action(&mut b, "document.redo").unwrap();
}
#[test]
fn bridge_export_is_explicit_and_revision_checked() {
    let (_, mut b) = setup();
    let row = begin(&mut b);
    let proposal = preview(&mut b, &row, edit(&row, &[1, 2])).unwrap();
    finish(&mut b, "commit", "token", proposal["token"].clone()).unwrap();
    let export = action(&mut b, "reports.terminal_bridges.export").unwrap();
    assert_eq!(export["wire_export"]["filename"], "terminal-bridges.csv");
    let input = snap(&b)["next_input"].clone();
    let output=call(&mut b,json!({"type":"report_export","token":export["wire_export"]["token"],"input":input,"cancel":false})).unwrap();
    let csv = output["wire_export"]["csv"].as_str().unwrap();
    assert!(csv.contains("terminal_bridge_id"));
    assert!(csv.contains(row["new_id"].as_str().unwrap()));
    assert_eq!(csv.lines().count(), 3);
    let export = action(&mut b, "reports.terminal_bridges.export").unwrap();
    action(&mut b, "document.undo").unwrap();
    let input = snap(&b)["next_input"].clone();
    assert_eq!(call(&mut b,json!({"type":"report_export","token":export["wire_export"]["token"],"input":input,"cancel":false})).unwrap_err().code,"stale");
    assert_eq!(
        action(&mut b, "reports.wires.export").unwrap()["wire_export"]["filename"],
        "wire-list.csv"
    );
}
