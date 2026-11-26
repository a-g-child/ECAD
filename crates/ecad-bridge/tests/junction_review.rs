//! Captured classified authoring protocol, stale/replay guards and explicit structure export.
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
fn begin(b: &mut DesktopBridge) -> Value {
    let snapshot = snap(b);
    for id in ["project.junctions.create", "reports.devices.export"] {
        assert_eq!(
            snapshot["actions"]
                .as_array()
                .unwrap()
                .iter()
                .find(|a| a["id"] == id)
                .unwrap()["enabled"],
            true,
            "{id} must be available on desktop action surfaces"
        );
    }
    action(b, "project.junctions.create").unwrap()["junction"].clone()
}
fn preview(
    b: &mut DesktopBridge,
    row: &Value,
    options: Value,
) -> Result<Value, ecad_bridge::BridgeError> {
    call(b,json!({"type":"junction","request":{"operation":"preview","review":row["review"],"options":options}})).map(|r|r["junction"].clone())
}
fn commit(b: &mut DesktopBridge, token: Value) -> Result<Value, ecad_bridge::BridgeError> {
    let input = snap(b)["next_input"].clone();
    call(
        b,
        json!({"type":"junction","request":{"operation":"commit","token":token,"input":input}}),
    )
}
fn cancel(b: &mut DesktopBridge, row: &Value) -> Result<Value, ecad_bridge::BridgeError> {
    let input = snap(b)["next_input"].clone();
    call(
        b,
        json!({"type":"junction","request":{"operation":"cancel","review":row["review"],"input":input}}),
    )
}
fn options() -> Value {
    json!({"kind":"junction","designation":"-J1","terminal_number":"1","subsystem":null,"ends":[],"remove_routes":[]})
}
fn setup() -> (tempfile::TempDir, DesktopBridge) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("input.json");
    let mut p = Project::new(ProjectId::new(1).unwrap());
    let wire = ConductorId::new(1).unwrap();
    p.insert_conductor(Conductor::new(wire, None, None))
        .unwrap();
    p.set_wire_number(wire, Some("W001".into())).unwrap();
    for n in 1..=2 {
        let view = ViewId::new(n).unwrap();
        p.insert_drawing_view(DrawingView {
            id: view,
            name: format!("Review view {n}"),
            overrides: Default::default(),
        })
        .unwrap();
        p.insert_drawing_route(DrawingRoute {
            id: RouteId::new(n).unwrap(),
            view,
            conductor: wire,
            anchors: [None, None],
            points: vec![DrawingPoint { x: 0, y: 0 }, DrawingPoint { x: 1000, y: 0 }],
            mode: RouteMode::Orthogonal,
            appearance: Default::default(),
        })
        .unwrap();
    }
    JsonFile::new(&path).save(&p).unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    b.open(&path).unwrap();
    (dir, b)
}
#[test]
fn read_only_capture_explicit_hidden_view_approval_one_step_history_and_offline_classification() {
    let (dir, mut b) = setup();
    let initial = snap(&b);
    let key = b.revision_key();
    let row = begin(&mut b);
    assert!(b.is_dirty());
    assert_ne!(b.revision_key(), key);
    assert_eq!(snap(&b)["revision"], initial["revision"]);
    assert_eq!(row["ends"].as_array().unwrap().len(), 2);
    assert_eq!(row["routes"].as_array().unwrap().len(), 2);
    assert!(b.save_as(&dir.path().join("blocked.json")).is_err());
    assert!(action(&mut b, "document.undo").is_err());
    assert!(action(&mut b, "project.cables.edit").is_err());
    let mut opts = options();
    opts["kind"] = json!("splice");
    opts["ends"] = json!([{"conductor":format!("{:032x}",1),"end":"a"}]);
    assert!(preview(&mut b, &row, opts.clone()).is_err());
    opts["remove_routes"] = json!([format!("{:032x}", 1)]);
    assert!(preview(&mut b, &row, opts.clone()).is_err());
    opts["remove_routes"] = json!([format!("{:032x}", 1), format!("{:032x}", 2)]);
    let proposal = preview(&mut b, &row, opts).unwrap();
    let reply = commit(&mut b, proposal["token"].clone()).unwrap();
    assert_eq!(reply["select"][0]["id"], row["device"]);
    assert!(
        snap(&b)["objects"]
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o["label"] == "Splice · -J1")
    );
    let path = dir.path().join("created.json");
    b.save_as(&path).unwrap();
    let p = JsonFile::new(&path).load().unwrap();
    assert_eq!(
        p.device(row["device"].as_str().unwrap().parse().unwrap())
            .unwrap()
            .kind(),
        DeviceKind::Splice
    );
    assert_eq!(p.conductors().len(), 1);
    assert_eq!(p.wire_number(ConductorId::new(1).unwrap()), Some("W001"));
    assert_eq!(p.drawing().routes().len(), 0);
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["scene"], initial["scene"]);
    action(&mut b, "document.redo").unwrap();
    assert_eq!(snap(&b)["dirty"], false);
    b.open(&path).unwrap();
    assert!(commit(&mut b, proposal["token"].clone()).is_err());
}
#[test]
fn invalid_options_clear_proposals_foreign_reviews_do_not_and_replays_cannot_commit() {
    let (_dir, mut b) = setup();
    let initial = snap(&b);
    let row = begin(&mut b);
    for (key, value) in [
        ("kind", json!("equipment")),
        ("designation", json!("")),
        ("terminal_number", json!("")),
        (
            "ends",
            json!([{"conductor":format!("{:032x}",99),"end":"a"}]),
        ),
        ("unknown", json!(true)),
        ("remove_routes", json!([format!("{:032x}", 1)])),
    ] {
        let good = preview(&mut b, &row, options()).unwrap();
        let mut bad = options();
        bad[key] = value;
        assert!(preview(&mut b, &row, bad).is_err());
        assert!(commit(&mut b, good["token"].clone()).is_err());
        assert_eq!(snap(&b)["revision"], initial["revision"]);
    }
    let good = preview(&mut b, &row, options()).unwrap();
    let mut foreign = row.clone();
    foreign["review"] = json!("foreign");
    assert!(preview(&mut b, &foreign, options()).is_err());
    let input = snap(&b)["next_input"].clone();
    assert!(call(&mut b,json!({"type":"junction","request":{"operation":"commit","token":"wrong","input":input}})).is_err());
    assert_eq!(call(&mut b,json!({"type":"junction","request":{"operation":"commit","token":good["token"],"input":input}})).unwrap_err().code,"replayed");
    cancel(&mut b, &row).unwrap();
    assert!(!b.is_dirty());
    assert_eq!(snap(&b)["revision"], initial["revision"]);
}
#[test]
fn matching_cancellation_and_equal_content_undo_never_rebase_captured_creation() {
    let (_dir, mut b) = setup();
    let initial = snap(&b);
    let captured = context(&b);
    let row = begin(&mut b);
    let good = preview(&mut b, &row, options()).unwrap();
    cancel(&mut b, &row).unwrap();
    let next = begin(&mut b);
    assert_ne!(row["review"], next["review"]);
    assert!(cancel(&mut b, &row).is_err());
    assert!(commit(&mut b, good["token"].clone()).is_err());
    cancel(&mut b, &next).unwrap();
    assert_eq!(snap(&b)["revision"], initial["revision"]);
    let row = begin(&mut b);
    let good = preview(&mut b, &row, options()).unwrap();
    commit(&mut b, good["token"].clone()).unwrap();
    action(&mut b, "document.undo").unwrap();
    let input = snap(&b)["next_input"].clone();
    assert_eq!(call(&mut b,json!({"type":"action","action":"project.junctions.create","input":input,"context":captured})).unwrap_err().code,"stale");
    let row = begin(&mut b);
    action(&mut b, "placement.cancel").unwrap();
    assert!(cancel(&mut b, &row).is_err());
    action(&mut b, "document.redo").unwrap();
}
#[test]
fn classified_inventory_export_uses_captured_format_and_revision_with_legacy_still_available() {
    let (_dir, mut b) = setup();
    let row = begin(&mut b);
    let good = preview(&mut b, &row, options()).unwrap();
    commit(&mut b, good["token"].clone()).unwrap();
    let export = action(&mut b, "reports.devices.export").unwrap();
    assert_eq!(export["wire_export"]["filename"], "device-inventory.csv");
    let input = snap(&b)["next_input"].clone();
    let result=call(&mut b,json!({"type":"report_export","token":export["wire_export"]["token"],"input":input,"cancel":false})).unwrap();
    assert!(
        result["wire_export"]["csv"]
            .as_str()
            .unwrap()
            .contains("\"junction\",\"-J1\"")
    );
    let export = action(&mut b, "reports.devices.export").unwrap();
    action(&mut b, "document.undo").unwrap();
    let input = snap(&b)["next_input"].clone();
    assert_eq!(call(&mut b,json!({"type":"report_export","token":export["wire_export"]["token"],"input":input,"cancel":false})).unwrap_err().code,"stale");
    let legacy = action(&mut b, "reports.wires.export").unwrap();
    assert_eq!(legacy["wire_export"]["filename"], "wire-list.csv");
}
