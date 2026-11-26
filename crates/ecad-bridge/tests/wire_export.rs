//! Captured report export freshness, native output and failure/lifecycle isolation.
use ecad_bridge::{DesktopBridge, Request, WindowBridge, WindowRole};
use serde_json::{Value, json};
use std::fs;
fn snapshot(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn request(b: &mut DesktopBridge, v: Value) -> Result<Value, ecad_bridge::BridgeError> {
    b.handle(serde_json::from_value::<Request>(v).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(b: &mut DesktopBridge, id: &str, input: u64) -> Value {
    let context = json!({"revision":snapshot(b)["revision"],"view":format!("{:032x}",1),"selection":[],"focus":"workspace"});
    request(
        b,
        json!({"type":"action","action":id,"context":context,"input":input.to_string()}),
    )
    .unwrap()
}
fn prepare(b: &mut DesktopBridge, input: u64) -> String {
    assert_eq!(
        snapshot(b)["actions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["id"] == "reports.wires.export")
            .unwrap()["enabled"],
        true
    );
    let row = action(b, "reports.wires.export", input);
    assert_eq!(row["request"], "export_wire_list");
    assert!(row["wire_export"]["csv"].is_null());
    row["wire_export"]["token"].as_str().unwrap().into()
}
fn finish(
    b: &mut DesktopBridge,
    token: &str,
    cancel: bool,
    input: u64,
) -> Result<Value, ecad_bridge::BridgeError> {
    request(
        b,
        json!({"type":"report_export","token":token,"cancel":cancel,"input":input.to_string()}),
    )
}
fn unchanged(b: &DesktopBridge, before: &Value) {
    let after = snapshot(b);
    for field in ["revision", "dirty", "path", "scene", "objects"] {
        assert_eq!(after[field], before[field], "{field}");
    }
}
#[test]
fn csv_is_one_shot_derived_output_with_no_document_or_checkpoint_edits() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("project.json");
    let mut b = DesktopBridge::demo().unwrap();
    b.save_as(&path).unwrap();
    let bytes = fs::read(&path).unwrap();
    let before = snapshot(&b);
    let token = prepare(&mut b, 1);
    let exported = finish(&mut b, &token, false, 2).unwrap();
    let csv = exported["wire_export"]["csv"].as_str().unwrap();
    let project = ecad_adapters::decode_project(std::str::from_utf8(&bytes).unwrap()).unwrap();
    let session = ecad_app::Session::new(project);
    let expected = ecad_adapters::encode_connection_csv(
        &ecad_app::ConnectionReport::from_session(&session),
        ecad_adapters::ConnectionCsvKind::WireList,
    );
    assert_eq!(csv, expected);
    assert!(csv.contains("project_id"));
    assert!(finish(&mut b, &token, false, 3).is_err());
    unchanged(&b, &before);
    assert_eq!(fs::read(path).unwrap(), bytes);
    assert!(serde_json::from_value::<Request>(json!({"type":"report_export","token":"x","cancel":false,"input":"4","path":"/tmp/unapproved.csv"})).is_err());
}
#[test]
fn cancellation_replacement_and_replays_do_not_mutate_the_project() {
    let mut b = DesktopBridge::demo().unwrap();
    let before = snapshot(&b);
    let old = prepare(&mut b, 1);
    let token = prepare(&mut b, 2);
    assert!(finish(&mut b, &old, false, 3).is_err());
    finish(&mut b, &token, true, 4).unwrap();
    assert!(finish(&mut b, &token, false, 5).is_err());
    let token = prepare(&mut b, 6);
    assert_eq!(
        finish(&mut b, &token, false, 6).unwrap_err().code,
        "replayed"
    );
    finish(&mut b, &token, false, 7).unwrap();
    unchanged(&b, &before);
}
#[test]
fn edits_and_undo_to_equal_contents_still_reject_captured_current_value_output() {
    let mut b = DesktopBridge::demo().unwrap();
    let token = prepare(&mut b, 1);
    let context = json!({"revision":snapshot(&b)["revision"],"view":format!("{:032x}",1),"selection":[{"kind":"route","id":format!("{:032x}",1)}],"focus":"canvas"});
    request(
        &mut b,
        json!({"type":"edit","context":context,"property":"stroke_width","value":"900"}),
    )
    .unwrap();
    let edited = snapshot(&b);
    assert_eq!(finish(&mut b, &token, false, 2).unwrap_err().code, "stale");
    unchanged(&b, &edited);
    action(&mut b, "document.undo", 3);
    let undone = snapshot(&b);
    assert_eq!(finish(&mut b, &token, false, 4).unwrap_err().code, "stale");
    unchanged(&b, &undone);
    finish(&mut b, &token, true, 5).unwrap();
}
#[test]
fn native_csv_write_cancel_failure_and_client_replacement_keep_project_bytes_and_history() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("project.csv");
    let output = dir.path().join("wire-list.csv");
    let mut b = DesktopBridge::demo().unwrap();
    b.save_as(&project).unwrap();
    let before = snapshot(&b);
    let bytes = fs::read(&project).unwrap();
    let token = prepare(&mut b, 1);
    let mut host = WindowBridge::new(b);
    let client = host.connect(WindowRole::Main).unwrap();
    assert_eq!(
        host.wire_list_export_filename(&client, &token).unwrap(),
        "wire-list.csv"
    );
    assert!(host.wire_list_export_filename(&client, "replaced").is_err());
    assert!(
        host.complete_wire_list_export(&client, &token, Some(&project))
            .is_err()
    );
    host.complete_wire_list_export(&client, &token, Some(&output))
        .unwrap();
    assert!(
        fs::read_to_string(&output)
            .unwrap()
            .starts_with("\"project_id\"")
    );
    let token = prepare(host.controller_mut(), 3);
    host.complete_wire_list_export(&client, &token, None)
        .unwrap();
    let token = prepare(host.controller_mut(), 5);
    assert!(
        host.complete_wire_list_export(&client, &token, Some(&dir.path().join("missing/out.csv")))
            .is_err()
    );
    let token = prepare(host.controller_mut(), 7);
    let new_client = host.connect(WindowRole::Main).unwrap();
    assert!(
        host.complete_wire_list_export(&client, &token, Some(&output))
            .is_err()
    );
    host.complete_wire_list_export(&new_client, &token, None)
        .unwrap();
    unchanged(host.controller(), &before);
    assert_eq!(fs::read(project).unwrap(), bytes);
}
#[test]
fn reopening_same_file_invalidates_the_old_report_epoch() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("project.json");
    let mut b = DesktopBridge::demo().unwrap();
    b.save_as(&path).unwrap();
    let token = prepare(&mut b, 1);
    b.open(&path).unwrap();
    let before = snapshot(&b);
    assert!(finish(&mut b, &token, false, 2).is_err());
    unchanged(&b, &before);
}

#[test]
fn optional_wire_number_editor_and_explicit_extended_export_keep_legacy_csv_and_stale_guards() {
    let mut b = DesktopBridge::demo().unwrap();
    let context = |b: &DesktopBridge, n: u128| json!({"revision":snapshot(b)["revision"],"view":null,"sheet":null,"selection":[{"kind":"conductor","id":format!("{n:032x}")}],"focus":"workspace"});
    let original = snapshot(&b);
    let captured = context(&b, 1);
    let inspected = request(&mut b, json!({"type":"inspect","context":captured})).unwrap();
    let row = inspected["properties"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["key"] == "wire_number")
        .unwrap();
    assert_eq!(row["kind"], "optional_text");
    assert_eq!(row["editable"], true);
    assert_eq!(row["value"], "");
    request(
        &mut b,
        json!({"type":"edit","context":captured,"property":"wire_number","value":"W001"}),
    )
    .unwrap();
    let mut expected_scene = original["scene"].clone();
    let route = expected_scene
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["route_conductor"] == format!("{:032x}", 1))
        .unwrap();
    route["route_wire_number"] = json!("W001");
    route["label"] = json!("Route · Wire W001");
    assert_eq!(snapshot(&b)["scene"], expected_scene);
    assert_eq!(
        request(
            &mut b,
            json!({"type":"edit","context":captured,"property":"wire_number","value":"W002"})
        )
        .unwrap_err()
        .code,
        "stale"
    );
    let second = context(&b, 2);
    assert!(
        request(
            &mut b,
            json!({"type":"edit","context":second,"property":"wire_number","value":"W001"})
        )
        .is_err()
    );
    let before = snapshot(&b);
    let row = action(&mut b, "reports.wires.export_numbered", 1);
    assert_eq!(row["wire_export"]["filename"], "wire-list-with-numbers.csv");
    let token = row["wire_export"]["token"].as_str().unwrap();
    let result = finish(&mut b, token, false, 2).unwrap();
    let csv = result["wire_export"]["csv"].as_str().unwrap();
    assert!(csv.lines().next().unwrap().ends_with(",\"wire_number\""));
    assert!(csv.contains(",\"W001\"\n"));
    unchanged(&b, &before);
    let legacy = prepare(&mut b, 3);
    let result = finish(&mut b, &legacy, false, 4).unwrap();
    assert!(
        !result["wire_export"]["csv"]
            .as_str()
            .unwrap()
            .contains("wire_number")
    );
    let row = action(&mut b, "reports.wires.export_numbered", 5);
    let token = row["wire_export"]["token"].as_str().unwrap();
    let current = context(&b, 1);
    request(
        &mut b,
        json!({"type":"edit","context":current,"property":"wire_number","value":""}),
    )
    .unwrap();
    assert_eq!(finish(&mut b, token, false, 6).unwrap_err().code, "stale");
    action(&mut b, "document.undo", 7);
    assert_eq!(finish(&mut b, token, false, 8).unwrap_err().code, "stale");
}

#[test]
fn native_numbered_export_retains_the_selected_format_and_host_filename() {
    let mut b = DesktopBridge::demo().unwrap();
    let row = action(&mut b, "reports.wires.export_numbered", 1);
    let token = row["wire_export"]["token"].as_str().unwrap().to_owned();
    let mut host = WindowBridge::new(b);
    let client = host.connect(WindowRole::Main).unwrap();
    assert_eq!(
        host.wire_list_export_filename(&client, &token).unwrap(),
        "wire-list-with-numbers.csv"
    );
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("numbered.csv");
    host.complete_wire_list_export(&client, &token, Some(&path))
        .unwrap();
    assert!(
        fs::read_to_string(path)
            .unwrap()
            .lines()
            .next()
            .unwrap()
            .ends_with(",\"wire_number\"")
    );
    assert!(host.wire_list_export_filename(&client, &token).is_err());
}
