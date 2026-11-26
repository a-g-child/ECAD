//! Exact physical editor strings, captured property revisions and selected native CSV format.
use ecad_bridge::{DesktopBridge, Request, WindowBridge, WindowRole};
use serde_json::{Value, json};

fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn context(b: &DesktopBridge) -> Value {
    json!({"revision":snap(b)["revision"],"selection":[{"kind":"conductor","id":format!("{:032x}",1)}],"view":null,"sheet":null,"focus":"workspace"})
}
fn call(b: &mut DesktopBridge, v: Value) -> Result<Value, ecad_bridge::BridgeError> {
    b.handle(serde_json::from_value::<Request>(v).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn edit(b: &mut DesktopBridge, key: &str, value: &str) -> Result<Value, ecad_bridge::BridgeError> {
    let context = context(b);
    call(
        b,
        json!({"type":"edit","context":context,"property":key,"value":value}),
    )
}
fn action(b: &mut DesktopBridge, name: &str) -> Value {
    let context = context(b);
    let input = snap(b)["next_input"].clone();
    call(
        b,
        json!({"type":"action","action":name,"context":context,"input":input}),
    )
    .unwrap()
}

#[test]
fn physical_inputs_preserve_exact_values_reject_invalid_or_stale_changes_and_clear_explicitly() {
    let mut b = DesktopBridge::demo().unwrap();
    let before = snap(&b);
    let captured = context(&b);
    edit(&mut b, "nominal_area", "18446744073709.551615").unwrap();
    edit(&mut b, "core_mark", "001").unwrap();
    edit(&mut b, "physical_colours", r#"["green, pale","yellow Ω"]"#).unwrap();
    let mut scene = snap(&b)["scene"].clone();
    let route = scene
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["route_core_mark"] == "001")
        .unwrap();
    route.as_object_mut().unwrap().remove("route_core_mark");
    route["label"] = json!("Route · -Controller:1 ↔ -Junction:1");
    assert_eq!(scene, before["scene"]);
    let current = snap(&b);
    for (key, value) in [
        ("nominal_area", "0"),
        ("nominal_area", "1e3"),
        ("nominal_area", "0.7500001"),
        ("nominal_area", "18446744073709.551616"),
        ("physical_colours", r#"["red","red"]"#),
        ("physical_colours", r#"["","yellow"]"#),
        ("physical_colours", "green,yellow"),
        ("core_mark", " 1"),
    ] {
        assert!(edit(&mut b, key, value).is_err(), "{key}={value}");
        assert_eq!(snap(&b)["revision"], current["revision"]);
    }
    assert_eq!(
        call(
            &mut b,
            json!({"type":"edit","context":captured,"property":"core_mark","value":"stale"})
        )
        .unwrap_err()
        .code,
        "stale"
    );
    let ctx = context(&b);
    let rows = call(&mut b, json!({"type":"inspect","context":ctx})).unwrap();
    let rows = rows["properties"].as_array().unwrap();
    let area = rows.iter().find(|r| r["key"] == "nominal_area").unwrap();
    assert_eq!(area["kind"], "nominal_area");
    assert_eq!(area["value"], "18446744073709.551615");
    let colours = rows
        .iter()
        .find(|r| r["key"] == "physical_colours")
        .unwrap();
    assert_eq!(colours["display"], "green, pale / yellow Ω");
    assert_eq!(
        serde_json::from_str::<Value>(colours["value"].as_str().unwrap()).unwrap(),
        json!(["green, pale", "yellow Ω"])
    );
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("physical.json");
    b.save_as(&path).unwrap();
    let stored: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(stored["schema_version"], 22);
    assert_eq!(
        stored["conductors"][0]["physical"]["nominal_area_um2"],
        u64::MAX.to_string()
    );
    for (key, value) in [
        ("core_mark", ""),
        ("physical_colours", "[]"),
        ("nominal_area", ""),
    ] {
        edit(&mut b, key, value).unwrap();
    }
    action(&mut b, "document.undo");
    let ctx = context(&b);
    let rows = call(&mut b, json!({"type":"inspect","context":ctx})).unwrap();
    assert_eq!(
        rows["properties"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["key"] == "nominal_area")
            .unwrap()["value"],
        "18446744073709.551615"
    );
}

#[test]
fn physical_export_format_is_retained_through_native_chooser_and_old_formats_remain_distinct() {
    let mut b = DesktopBridge::demo().unwrap();
    edit(&mut b, "nominal_area", "0.75").unwrap();
    edit(&mut b, "core_mark", "001").unwrap();
    let row = action(&mut b, "reports.wires.export_physical");
    assert_eq!(
        row["wire_export"]["filename"],
        "wire-list-with-physical-fields.csv"
    );
    let token = row["wire_export"]["token"].as_str().unwrap().to_owned();
    let mut host = WindowBridge::new(b);
    let client = host.connect(WindowRole::Main).unwrap();
    assert_eq!(
        host.wire_list_export_filename(&client, &token).unwrap(),
        "wire-list-with-physical-fields.csv"
    );
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("physical.csv");
    host.complete_wire_list_export(&client, &token, Some(&path))
        .unwrap();
    let csv = std::fs::read_to_string(path).unwrap();
    assert!(
        csv.lines()
            .next()
            .unwrap()
            .ends_with("\"core_mark\",\"physical_colours_json\",\"nominal_area_mm2\"")
    );
    assert!(csv.contains("\"001\",\"\",\"0.75\""));
    let row = action(host.controller_mut(), "reports.wires.export_physical");
    let token = row["wire_export"]["token"].as_str().unwrap().to_owned();
    edit(host.controller_mut(), "core_mark", "002").unwrap();
    assert!(host.wire_list_export_filename(&client, &token).is_err());
    assert!(
        host.complete_wire_list_export(&client, &token, None)
            .is_ok()
    );
}
