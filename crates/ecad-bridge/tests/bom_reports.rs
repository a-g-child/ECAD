//! Actual-occurrence BOM projections and shared current-value native/browser exports.
use ecad_adapters::*;
use ecad_app::*;
use ecad_bridge::{DesktopBridge, Request, WindowBridge, WindowRole};
use ecad_domain::*;
use serde_json::{Value, json};
#[allow(dead_code)]
#[path = "../../ecad-adapters/tests/support/reusable_part_fixture.rs"]
mod fixture;
fn snapshot(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn call(b: &mut DesktopBridge, r: Value) -> Result<Value, ecad_bridge::BridgeError> {
    b.handle(serde_json::from_value::<Request>(r).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn context(b: &DesktopBridge) -> Value {
    json!({"revision":snapshot(b)["revision"],"view":null,"sheet":null,"selection":[],"focus":"workspace"})
}
fn action(b: &mut DesktopBridge, id: &str) -> Value {
    call(
        b,
        json!({"type":"action","action":id,"context":context(b),"input":snapshot(b)["next_input"]}),
    )
    .unwrap()
}
fn finish(
    b: &mut DesktopBridge,
    token: &Value,
    cancel: bool,
) -> Result<Value, ecad_bridge::BridgeError> {
    call(
        b,
        json!({"type":"report_export","token":token,"cancel":cancel,"input":snapshot(b)["next_input"]}),
    )
}
fn setup() -> (tempfile::TempDir, DesktopBridge, Session) {
    let (s, _, _) = fixture::setup();
    let mut p = s.project().clone();
    let id = DeviceId::new(999999).unwrap();
    p.insert_device(Device::new(id, "GENERIC & <literal>", []).unwrap())
        .unwrap();
    p.insert_cable(
        Cable::new(
            CableId::new(999999).unwrap(),
            "EMPTY",
            CableEndpoint::Device(id),
            CableEndpoint::Device(id),
            [],
        )
        .unwrap(),
    )
    .unwrap();
    let s = Session::new(p);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("project.json");
    JsonFile::new(&path).save(s.project()).unwrap();
    let b = DesktopBridge::from_path(&path).unwrap();
    (dir, b, s)
}
fn unchanged(b: &DesktopBridge, before: &Value) {
    let after = snapshot(b);
    for key in ["revision", "dirty", "path", "scene", "objects"] {
        assert_eq!(before[key], after[key], "{key}");
    }
}
#[test]
fn bom_counts_actual_occurrences_and_exact_revisions_retaining_generic_empty_and_spare_content() {
    let (_dir, mut b, s) = setup();
    let before = snapshot(&b);
    let devices = action(&mut b, "reports.bom.devices")["bom"].clone();
    assert_eq!(
        devices["rows"].as_array().unwrap().len(),
        s.project().devices().count()
    );
    assert!(
        devices["rows"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["designation"] == "GENERIC & <literal>" && r["status"] == "Unassigned")
    );
    assert!(
        devices["rows"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|r| r["details"].as_array().unwrap())
            .any(|d| d.as_str().unwrap().contains("Spare contact"))
    );
    let count: usize = devices["quantities"]
        .as_array()
        .unwrap()
        .iter()
        .map(|q| q["count"].as_str().unwrap().parse::<usize>().unwrap())
        .sum();
    assert_eq!(
        count,
        DeviceBomReport::from_session(&s)
            .unwrap()
            .quantities()
            .values()
            .sum::<usize>()
    );
    let cables = action(&mut b, "reports.bom.cables")["bom"].clone();
    assert_eq!(
        cables["rows"].as_array().unwrap().len(),
        s.project().cables().count()
    );
    assert!(
        cables["rows"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["designation"] == "EMPTY" && r["scope"] == "0 real core(s)")
    );
    assert!(
        cables["rows"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|r| r["details"].as_array().unwrap())
            .any(|d| d.as_str().unwrap().contains("Free end"))
    );
    unchanged(&b, &before);
}
#[test]
fn all_bom_csv_formats_match_the_headless_encoders_and_remain_one_shot() {
    let (dir, mut b, s) = setup();
    let before = snapshot(&b);
    let bytes = std::fs::read(dir.path().join("project.json")).unwrap();
    for (id, name, expected) in [
        (
            "reports.bom.export_devices",
            "device-bom.csv",
            encode_device_bom_csv(&DeviceBomReport::from_session(&s).unwrap()),
        ),
        (
            "reports.bom.export_cables",
            "cable-bom.csv",
            encode_cable_bom_csv(&CableBomReport::from_session(&s).unwrap()),
        ),
        (
            "reports.bom.export_cores",
            "cable-core-mapping.csv",
            encode_cable_part_cores_csv(&CableBomReport::from_session(&s).unwrap()),
        ),
    ] {
        let export = action(&mut b, id)["wire_export"].clone();
        assert_eq!(export["filename"], name);
        assert!(export["csv"].is_null());
        let result = finish(&mut b, &export["token"], false).unwrap();
        assert_eq!(result["wire_export"]["csv"], expected);
        assert!(finish(&mut b, &export["token"], false).is_err());
    }
    unchanged(&b, &before);
    assert_eq!(
        std::fs::read(dir.path().join("project.json")).unwrap(),
        bytes
    );
}
#[test]
fn exports_reject_stale_reopened_superseded_pending_and_cancelled_observations() {
    let (dir, mut b, _) = setup();
    let old = action(&mut b, "reports.bom.export_devices")["wire_export"]["token"].clone();
    let next = action(&mut b, "reports.bom.export_cables")["wire_export"]["token"].clone();
    assert!(finish(&mut b, &old, false).is_err());
    finish(&mut b, &next, true).unwrap();
    assert!(finish(&mut b, &next, false).is_err());
    let token = action(&mut b, "reports.bom.export_devices")["wire_export"]["token"].clone();
    let mut pending = context(&b);
    pending["selection"] = json!([{"kind":"device","id":format!("{:032x}",999999)}]);
    let request = json!({"type":"inspector_pending","context":pending,"pending":true,"input":snapshot(&b)["next_input"]});
    call(&mut b, request).unwrap();
    assert!(finish(&mut b, &token, false).is_err());
    let request = json!({"type":"inspector_pending","context":pending,"pending":false,"input":snapshot(&b)["next_input"]});
    call(&mut b, request).unwrap();
    let request = json!({"type":"update_metadata","context":context(&b),"values":{"project.title":"Changed"},"input":snapshot(&b)["next_input"]});
    call(&mut b, request).unwrap();
    let before = snapshot(&b);
    assert!(finish(&mut b, &token, false).is_err());
    action(&mut b, "document.undo");
    assert!(finish(&mut b, &token, false).is_err());
    let token = action(&mut b, "reports.bom.export_cores")["wire_export"]["token"].clone();
    b.open(&dir.path().join("project.json")).unwrap();
    assert!(finish(&mut b, &token, false).is_err());
    assert_ne!(snapshot(&b)["revision"], before["revision"]);
}
#[test]
fn native_bom_export_reuses_client_destination_and_freshness_guards() {
    let (dir, mut b, _) = setup();
    let original = std::fs::read(dir.path().join("project.json")).unwrap();
    let token = action(&mut b, "reports.bom.export_cables")["wire_export"]["token"]
        .as_str()
        .unwrap()
        .to_owned();
    let mut host = WindowBridge::new(b);
    let client = host.connect(WindowRole::Main).unwrap();
    assert_eq!(
        host.wire_list_export_filename(&client, &token).unwrap(),
        "cable-bom.csv"
    );
    assert!(
        host.complete_wire_list_export(&client, &token, Some(&dir.path().join("project.json")))
            .is_err()
    );
    let output = dir.path().join("cable-bom.csv");
    host.complete_wire_list_export(&client, &token, Some(&output))
        .unwrap();
    assert!(
        std::fs::read_to_string(output)
            .unwrap()
            .contains("cable_id")
    );
    assert_eq!(
        std::fs::read(dir.path().join("project.json")).unwrap(),
        original
    );
}
