//! Search projections preserve physical identity and exact numbers without editing documents.
use ecad_bridge::{DesktopBridge, Request};
use ecad_domain::*;
use serde_json::{Value, json};
fn snapshot(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn call(b: &mut DesktopBridge, value: Value) -> Result<Value, ecad_bridge::BridgeError> {
    b.handle(serde_json::from_value::<Request>(value).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
#[test]
fn projection_keeps_occurrences_duplicates_unplaced_objects_exact_numbers_and_sheet_scope() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("search.json");
    let mut project = ecad_adapters::decode_project(include_str!(
        "../../ecad-adapters/tests/fixtures/routed-conveyor-v8.json"
    ))
    .unwrap();
    project
        .set_wire_number(ConductorId::new(1).unwrap(), Some("00042".into()))
        .unwrap();
    project
        .insert_device(Device::new(DeviceId::new(99).unwrap(), "-Sensor", []).unwrap())
        .unwrap();
    project
        .insert_conductor(Conductor::new(ConductorId::new(99).unwrap(), None, None))
        .unwrap();
    let view = ViewId::new(99).unwrap();
    project
        .insert_drawing_view(DrawingView {
            id: view,
            name: "Another drawing copy".into(),
            overrides: Default::default(),
        })
        .unwrap();
    let mut anchor = project
        .drawing()
        .terminal_anchor(AnchorId::new(1).unwrap())
        .unwrap()
        .clone();
    anchor.id = AnchorId::new(99).unwrap();
    anchor.view = view;
    project.insert_terminal_anchor(anchor).unwrap();
    for n in 1..=2 {
        project
            .insert_sheet(
                DrawingSheet {
                    id: SheetId::new(n).unwrap(),
                    number: format!("S{n}"),
                    title: "Duplicate title Ω".into(),
                    kind: SheetKind::Schematic,
                    paper: SheetPaper::default(),
                    template: None,
                    entries: Default::default(),
                    folder: String::new(),
                    inherited_variant: None,
                    placement: None,
                },
                project.sheets().len(),
            )
            .unwrap();
    }
    let encoded = ecad_adapters::encode_project(&project).unwrap();
    std::fs::write(&path, &encoded).unwrap();
    let bridge = DesktopBridge::from_path(&path).unwrap();
    let before = snapshot(&bridge);
    let rows = before["design_search"].as_array().unwrap();
    for (category, count) in [
        ("device", project.devices().count()),
        ("wire", project.conductors().count()),
        ("cable", project.cables().count()),
        ("sheet", 2),
    ] {
        assert_eq!(
            rows.iter().filter(|r| r["category"] == category).count(),
            count
        );
    }
    let duplicates: Vec<_> = rows.iter().filter(|r| r["label"] == "-Sensor").collect();
    assert_eq!(duplicates.len(), 2);
    assert_ne!(duplicates[0]["target"], duplicates[1]["target"]);
    assert_ne!(duplicates[0]["context"], duplicates[1]["context"]);
    let wire = rows.iter().find(|r| r["label"] == "Wire 00042").unwrap();
    assert!(wire["terms"].as_array().unwrap().contains(&json!("00042")));
    assert!(
        wire["context"]
            .as_str()
            .unwrap()
            .contains("-Controller : 1")
    );
    assert!(rows.iter().any(|r| r["label"] == "Unnumbered conductor"
        && r["context"].as_str().unwrap().contains("Free end")));
    let sheets: Vec<_> = rows.iter().filter(|r| r["category"] == "sheet").collect();
    assert_ne!(sheets[0]["target"], sheets[1]["target"]);
    assert!(
        sheets
            .iter()
            .all(|s| s["context"].as_str().unwrap().contains("Drawings"))
    );
    assert_eq!(snapshot(&bridge), before);
    assert_eq!(std::fs::read_to_string(path).unwrap(), encoded);
}
#[test]
fn renumbered_search_rows_never_authorize_navigation_at_an_old_revision() {
    let mut bridge = DesktopBridge::demo().unwrap();
    let original = snapshot(&bridge);
    let target = json!({"kind":"conductor","id":format!("{:032x}",1)});
    let context = json!({"revision":original["revision"],"selection":[target],"view":null,"sheet":null,"focus":"workspace"});
    call(
        &mut bridge,
        json!({"type":"edit","context":context,"property":"wire_number","value":"0007"}),
    )
    .unwrap();
    let current = snapshot(&bridge);
    assert!(
        current["design_search"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["label"] == "Wire 0007" && r["target"]["target"] == target)
    );
    let input = current["next_input"].clone();
    assert!(call(&mut bridge, json!({"type":"action","action":"selection.find_in_explorer","context":context,"input":input})).is_err());
    let before = snapshot(&bridge);
    let fresh = json!({"revision":before["revision"],"selection":[target],"view":null,"sheet":null,"focus":"workspace"});
    let reply = call(&mut bridge, json!({"type":"action","action":"selection.find_in_explorer","context":fresh,"input":before["next_input"]})).unwrap();
    assert_eq!(reply["object_navigation"]["target"], target);
    for key in ["revision", "dirty", "scene", "design_search"] {
        assert_eq!(snapshot(&bridge)[key], before[key]);
    }
}
