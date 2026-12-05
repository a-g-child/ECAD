//! Default manufacturer selection is part of placement, including simplified symbols and exact undo.
use ecad_adapters::*;
use ecad_app::VersionedManufacturerLibraryStore;
use ecad_bridge::{DesktopBridge, Request, WindowBridge, WindowRole};
use ecad_domain::*;
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::Arc};
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn context(b: &DesktopBridge) -> Value {
    let s = snap(b);
    json!({"revision":s["revision"],"view":s["views"][0]["id"],"sheet":s["sheets"][0]["id"],"selection":[],"focus":"canvas"})
}
fn call(b: &mut DesktopBridge, mut value: Value) -> Result<Value, ecad_bridge::BridgeError> {
    if value["request"].is_object()
        && !matches!(
            value["request"]["operation"].as_str(),
            Some("query" | "preview" | "draft")
        )
    {
        value["request"]["input"] = snap(b)["next_input"].clone();
    } else if !value["request"].is_object()
        && matches!(
            value["type"].as_str(),
            Some("action" | "new_project" | "place_symbol" | "commit_symbol")
        )
    {
        value["input"] = snap(b)["next_input"].clone();
    }
    b.handle(serde_json::from_value::<Request>(value).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(b: &mut DesktopBridge, action: &str) {
    let c = context(b);
    call(b, json!({"type":"action","action":action,"context":c})).unwrap();
}
fn setup() -> (
    tempfile::TempDir,
    DesktopBridge,
    String,
    ManufacturerPartRef,
) {
    let dir = tempfile::tempdir().unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    let s = snap(&b);
    call(&mut b, json!({"type":"new_project","context":{"revision":s["revision"],"selection":[],"focus":"canvas"},"discard":false})).unwrap();
    b.configure_symbol_store(dir.path().join("symbols.json"))
        .unwrap();
    let symbols = call(
        &mut b,
        json!({"type":"symbol_library","request":{"operation":"query"}}),
    )
    .unwrap();
    let body = symbols["symbol_library"]["revisions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["body"]["name"] == "Generic two-pin device")
        .unwrap()["body"]
        .clone();
    let key = body["key"].as_str().unwrap().to_string();
    let (d, r) = key.split_once(':').unwrap();
    let symbol = SymbolRevision::generic_two_pin(
        SymbolRef {
            definition: d.parse().unwrap(),
            revision: r.parse().unwrap(),
        },
        ["1", "2"].map(|label| {
            body["pins"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["label"] == label)
                .unwrap()["id"]
                .as_str()
                .unwrap()
                .parse()
                .unwrap()
        }),
    )
    .unwrap();
    let part_ref = ManufacturerPartRef {
        definition: ManufacturerPartId::new(55).unwrap(),
        revision: ManufacturerPartRevisionId::new(56).unwrap(),
    };
    let part = Arc::new(
        ManufacturerPart::new(ManufacturerPartContent {
            reference: part_ref,
            manufacturer: "Mapping maker".into(),
            order_code: "3-CONNECTIONS".into(),
            description: "".into(),
            source: "Local declaration".into(),
            kind: PartKind::Connector,
            interface: None,
            terminals: vec![],
        })
        .unwrap(),
    );
    let details = ManufacturerLibraryDetails {
        series: "Captured mapping family".into(),
        record: ManufacturerCatalogueRecord {
            connections: Some(
                (1..=3)
                    .map(|i| ManufacturerConnection {
                        id: ManufacturerConnectionId::new(i).unwrap(),
                        reference: i.to_string(),
                        details: "".into(),
                    })
                    .collect(),
            ),
            ..Default::default()
        },
        ..Default::default()
    };
    let mut library = ManufacturerLibrary::default();
    library
        .publish_with_details(part.clone(), details.clone())
        .unwrap();
    let mut map = SymbolPartMapping {
        mode: ecad_domain::MappingMode::Custom,
        symbol: symbol.reference(),
        part: part_ref,
        links: BTreeMap::new(),
    };
    map.auto_map(&symbol, &part, &details.record);
    library
        .mappings
        .publish(map, &symbol, &part, &details.record, true, true)
        .unwrap();
    ManufacturerLibraryFile::new(dir.path().join("parts.json"))
        .save_if_unchanged(&library, None)
        .unwrap();
    b.configure_manufacturer_store(dir.path().join("parts.json"))
        .unwrap();
    let c = context(&b);
    call(&mut b, json!({"type":"symbol_library","request":{"operation":"mutate","context":c,"action":"library.symbols.place","values":{"key":key,"source":"builtin"}}})).unwrap();
    (dir, b, key, part_ref)
}
#[test]
fn automatic_default_is_atomic_undoable_and_bundled_offline_with_unused_real_terminals() {
    let (dir, mut b, key, part) = setup();
    let before = snap(&b);
    let c = context(&b);
    call(&mut b, json!({"type":"place_symbol","context":c,"symbol":key,"device":null,"designation":"-X1","position":["0","0"]})).unwrap();
    let scene = snap(&b)["scene"].clone();
    let path = dir.path().join("project.json");
    b.save_as(&path).unwrap();
    let model = decode_project(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let device = model.devices().next().unwrap();
    assert_eq!(device.terminals().count(), 3);
    assert_eq!(model.symbol_representations().next().unwrap().pins.len(), 2);
    assert_eq!(
        model
            .device_part_state(device.id())
            .unwrap()
            .assignment
            .as_ref()
            .unwrap()
            .part,
        part
    );
    assert!(model.manufacturer_part(part).is_some());
    action(&mut b, "document.undo");
    assert_eq!(snap(&b)["scene"], before["scene"]);
    action(&mut b, "document.redo");
    assert_eq!(snap(&b)["scene"], scene);
    // Existing-device placement uses an explicit subset without reassigning the physical part.
    let c = context(&b);
    let pins = model.symbol_representations().next().unwrap().pins.clone();
    call(&mut b, json!({"type":"place_symbol","context":c,"symbol":key,"device":device.id().to_string(),"designation":"ignored","position":["50000","0"],"mapping":pins.iter().map(|(pin,t)| json!({"pin":pin.to_string(),"terminal":t.terminal.to_string(),"number":null})).collect::<Vec<_>>()})).unwrap();
    action(&mut b, "document.save");
    let offline = DesktopBridge::from_path(&path).unwrap();
    assert_eq!(snap(&offline)["scene"], snap(&b)["scene"]);
}
#[test]
fn pointer_default_is_captured_and_mapper_role_cannot_mutate_the_project() {
    let (_dir, mut b, key, _part) = setup();
    let c = context(&b);
    let begin = call(&mut b, json!({"type":"begin_symbol","context":c,"symbol":key,"device":null,"designation":"-POINTER","position":["0","0"]})).unwrap();
    assert!(begin.to_string().contains("symbol:"));
    assert!(
        !snap(&b)["scene"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["label"] == "-POINTER")
    );
    let draft = begin["symbol_placement"].clone();
    let preview = call(&mut b, json!({"type":"preview_symbol","session":draft["session"],"placement":{"text":"-POINTER","x":"20000","y":"20000","exact":true,"suppressed":false,"candidate":null,"tolerance_um":5000}})).unwrap();
    call(
        &mut b,
        json!({"type":"commit_symbol","token":preview["symbol_placement"]["token"]}),
    )
    .unwrap();
    let path = _dir.path().join("pointer.json");
    b.save_as(&path).unwrap();
    let model = decode_project(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(model.devices().next().unwrap().terminals().count(), 3);
    assert!(model.device_part_states().next().is_some());
    // The dedicated webview has an independent replay slot and a narrow request surface.
    let mut host = WindowBridge::new(b);
    let client = host.connect(WindowRole::SymbolPartMapping).unwrap();
    assert!(
        host.dispatch(
            WindowRole::SymbolPartMapping,
            &client,
            json!({"type":"action","input":"1","action":"document.undo","context":c})
        )
        .is_err()
    );
    assert!(
        host.dispatch(
            WindowRole::SymbolPartMapping,
            &client,
            json!({"type":"manufacturer_library","request":{"operation":"query"}})
        )
        .is_ok()
    );
}
#[test]
fn checked_contacts_retain_all_real_terminals_and_exact_physical_assignment() {
    let (dir, mut b, key, _) = setup();
    let store = ManufacturerLibraryFile::new(dir.path().join("parts.json"));
    let observed = store.load_snapshot().unwrap();
    let mut catalog = observed.catalog;
    let old = catalog.parts().next().unwrap().clone();
    let mut content = old.content().clone();
    content.reference.revision = ManufacturerPartRevisionId::new(57).unwrap();
    content.terminals = (1..=3)
        .map(|i| PartTerminal {
            id: PartTerminalId::new(i).unwrap(),
            designation: i.to_string(),
            roles: std::collections::BTreeSet::from([TerminalRole::Signal]),
            max_voltage_mv: None,
            max_current_ma: None,
        })
        .collect();
    let part = Arc::new(ManufacturerPart::new(content).unwrap());
    catalog.publish(part.clone()).unwrap();
    let (d, r) = key.split_once(':').unwrap();
    let symbol_ref = SymbolRef {
        definition: d.parse().unwrap(),
        revision: r.parse().unwrap(),
    };
    let pins: Vec<_> = catalog
        .mappings
        .for_symbol(symbol_ref)
        .unwrap()
        .links
        .keys()
        .copied()
        .collect();
    let symbol = SymbolRevision::generic_two_pin(
        symbol_ref,
        [
            SymbolPinId::new(u128::MAX - 102).unwrap(),
            SymbolPinId::new(u128::MAX - 103).unwrap(),
        ],
    )
    .unwrap();
    let map = SymbolPartMapping {
        mode: ecad_domain::MappingMode::Custom,
        symbol: symbol_ref,
        part: part.reference(),
        links: BTreeMap::from([
            (
                pins[0],
                PartConnectionRef::Terminal(PartTerminalId::new(1).unwrap()),
            ),
            (
                pins[1],
                PartConnectionRef::Terminal(PartTerminalId::new(3).unwrap()),
            ),
        ]),
    };
    catalog
        .mappings
        .publish(map, &symbol, &part, &Default::default(), true, true)
        .unwrap();
    store
        .save_if_unchanged(&catalog, Some(&observed.version))
        .unwrap();
    let c = context(&b);
    call(&mut b, json!({"type":"place_symbol","context":c,"symbol":key,"device":null,"designation":"-CHECKED","position":["0","0"]})).unwrap();
    let path = dir.path().join("checked.json");
    b.save_as(&path).unwrap();
    let model = decode_project(&std::fs::read_to_string(path).unwrap()).unwrap();
    let device = model.devices().next().unwrap();
    let assignment = model
        .device_part_state(device.id())
        .unwrap()
        .assignment
        .as_ref()
        .unwrap();
    assert_eq!(assignment.part, part.reference());
    assert_eq!(assignment.terminals.len(), 3);
    assert!(assignment.terminals.values().all(Option::is_some));
    assert_eq!(device.terminals().count(), 3);
}
#[test]
fn mapping_pending_guards_source_edits_lifecycle_and_interrupted_recovery() {
    let (dir, mut b, _key, _part) = setup();
    let original_dirty = b.is_dirty();
    call(&mut b, json!({"type":"manufacturer_library","request":{"operation":"mapping_pending","pending":true}})).unwrap();
    assert!(b.is_dirty());
    assert!(b.save_as(&dir.path().join("blocked.json")).is_err());
    let row = call(
        &mut b,
        json!({"type":"manufacturer_library","request":{"operation":"query"}}),
    )
    .unwrap()["manufacturer_library"]
        .clone();
    assert_eq!(row["mapping_pending"], true);
    assert!(call(&mut b, json!({"type":"manufacturer_library","request":{"operation":"pending","pending":true,"expected":row["token"]}})).is_err());
    call(&mut b, json!({"type":"manufacturer_library","request":{"operation":"mapping_pending","pending":false}})).unwrap();
    assert_eq!(b.is_dirty(), original_dirty);
}
#[test]
fn native_mapping_opening_retains_exact_source_and_pending_refocus_cannot_retarget() {
    let (_dir, bridge, key, part) = setup();
    let mut host = WindowBridge::new(bridge);
    let part_key = format!("{}:{}", part.definition, part.revision);
    host.open_mapping(Some(key.clone()), Some(part_key.clone()))
        .unwrap();
    let state = serde_json::to_value(host.mapping_window_state()).unwrap();
    assert_eq!(state["mapping_symbol"], key);
    assert_eq!(state["mapping_part"], part_key);
    let client = host.connect(WindowRole::SymbolPartMapping).unwrap();
    host.dispatch(WindowRole::SymbolPartMapping, &client, json!({"type":"manufacturer_library","request":{"operation":"mapping_pending","pending":true,"input":"1"}})).unwrap();
    host.open_mapping(None, None).unwrap();
    assert_eq!(
        serde_json::to_value(host.mapping_window_state()).unwrap()["mapping_part"],
        state["mapping_part"]
    );
}

#[test]
fn occurrence_part_graph_captures_actual_pin_links_and_keeps_undisplayed_terminals() {
    let (dir, mut b, key, _) = setup();
    let c = context(&b);
    call(&mut b, json!({"type":"place_symbol","context":c,"symbol":key,"device":null,"designation":"-GRAPH","position":["0","0"]})).unwrap();
    let path = dir.path().join("graph.json");
    b.save_as(&path).unwrap();
    let project = decode_project(&std::fs::read_to_string(path).unwrap()).unwrap();
    let representation = project.symbol_representations().next().unwrap();
    let before = snap(&b);
    let mut c = context(&b);
    c["selection"] = json!([{"kind":"symbol","id":representation.id.to_string()}]);
    let review = call(
        &mut b,
        json!({"type":"action","action":"project.manufacturer_parts.edit","context":c}),
    )
    .unwrap()["manufacturer_parts"]
        .clone();
    assert_eq!(review["selected_device"], representation.device.to_string());
    let device = review["devices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["id"] == review["selected_device"])
        .unwrap();
    assert_eq!(device["terminals"].as_array().unwrap().len(), 3);
    let part_key = device["mapping"]["part"].as_str().unwrap();
    assert_eq!(
        review["catalogue_series"][part_key],
        "Captured mapping family"
    );
    assert_eq!(review["catalogue_numbers"][part_key], "1");
    assert_eq!(device["symbol"]["body"]["key"], key);
    assert!(
        review["mappings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["symbol"] == key && m["mode"] == "custom")
    );
    let links = device["symbol"]["terminals"].as_array().unwrap();
    assert_eq!(links.len(), 2);
    for (pin, target) in &representation.pins {
        assert!(links.contains(&json!([pin.to_string(), target.terminal.to_string()])));
    }
    assert_eq!(snap(&b)["scene"], before["scene"]);
    assert_eq!(snap(&b)["revision"], before["revision"]);
}

#[test]
fn occurrence_reference_mode_roundtrips_offline_and_undo_restores_exact_custom_evidence() {
    let (dir, mut b, key, _) = setup();
    let c = context(&b);
    call(&mut b, json!({"type":"place_symbol","context":c,"symbol":key,"device":null,"designation":"-OFFLINE","position":["0","0"]})).unwrap();
    let path = dir.path().join("reference.json");
    b.save_as(&path).unwrap();
    let before = decode_project(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let repr = before.symbol_representations().next().unwrap();
    let mut c = context(&b);
    c["selection"] = json!([{"kind":"symbol","id":repr.id.to_string()}]);
    let row = call(
        &mut b,
        json!({"type":"action","action":"project.manufacturer_parts.edit","context":c}),
    )
    .unwrap()["manufacturer_parts"]
        .clone();
    let d = row["devices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["id"] == row["selected_device"])
        .unwrap();
    let mut edit = json!({"kind":"reference_mapping","device":d["id"],"symbol":key,"part":d["mapping"]["part"],"mode":"automatic","links":d["mapping"]["links"]});
    let mut wrong = edit.clone();
    wrong["symbol"] = "wrong".into();
    let rejected = call(&mut b, json!({"type":"manufacturer_parts","request":{"operation":"preview","review":row["review"],"edit":wrong}})).unwrap();
    assert!(rejected["manufacturer_parts"]["token"].is_null());
    edit["mode"] = "automatic".into();
    let preview = call(&mut b, json!({"type":"manufacturer_parts","request":{"operation":"preview","review":row["review"],"edit":edit}})).unwrap();
    assert!(
        preview["manufacturer_parts"]["error"].is_null(),
        "{}",
        preview["manufacturer_parts"]["error"]
    );
    call(&mut b, json!({"type":"manufacturer_parts","request":{"operation":"commit","token":preview["manufacturer_parts"]["token"]}})).unwrap();
    action(&mut b, "document.save");
    let text = std::fs::read_to_string(&path).unwrap();
    let after = decode_project(&text).unwrap();
    assert_eq!(
        after
            .part_reference_mapping(repr.device)
            .unwrap()
            .mapping
            .mode,
        MappingMode::Automatic
    );
    assert_eq!(
        after
            .part_reference_mapping(repr.device)
            .unwrap()
            .connections
            .len(),
        3
    );
    assert_eq!(
        after.devices().collect::<Vec<_>>(),
        before.devices().collect::<Vec<_>>()
    );
    assert_eq!(
        after.symbol_representations().collect::<Vec<_>>(),
        before.symbol_representations().collect::<Vec<_>>()
    );
    let mut downgraded: Value = serde_json::from_str(&text).unwrap();
    downgraded["schema_version"] = 35.into();
    assert!(decode_project(&downgraded.to_string()).is_err());
    let mut null: Value = serde_json::from_str(&text).unwrap();
    null["part_mappings"] = Value::Null;
    assert!(decode_project(&null.to_string()).is_err());
    let mut malformed: Value = serde_json::from_str(&text).unwrap();
    malformed["part_mappings"][0]["connections"][2]["terminal"] = Value::Null;
    assert!(decode_project(&malformed.to_string()).is_err());
    action(&mut b, "document.undo");
    action(&mut b, "document.save");
    assert_eq!(
        decode_project(&std::fs::read_to_string(&path).unwrap()).unwrap(),
        before
    );
    action(&mut b, "document.redo");
    action(&mut b, "document.save");
    assert_eq!(
        decode_project(&std::fs::read_to_string(&path).unwrap()).unwrap(),
        after
    );
    std::fs::remove_file(dir.path().join("parts.json")).unwrap();
    let mut offline = DesktopBridge::from_path(&path).unwrap();
    let mut c = context(&offline);
    c["selection"] = json!([{"kind":"symbol","id":repr.id.to_string()}]);
    let row = call(
        &mut offline,
        json!({"type":"action","action":"project.manufacturer_parts.edit","context":c}),
    )
    .unwrap()["manufacturer_parts"]
        .clone();
    assert_eq!(
        row["connections"][edit["part"].as_str().unwrap()]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    let preview = call(&mut offline, json!({"type":"manufacturer_parts","request":{"operation":"preview","review":row["review"],"edit":edit}})).unwrap();
    assert!(
        preview["manufacturer_parts"]["error"].is_null(),
        "{}",
        preview["manufacturer_parts"]["error"]
    );
}

#[test]
fn symbol_library_can_manage_assignment_defaults_but_cannot_author_part_sources() {
    let (_dir, mut bridge, key, _) = setup();
    let row = call(
        &mut bridge,
        json!({"type":"manufacturer_library","request":{"operation":"query"}}),
    )
    .unwrap()["manufacturer_library"]
        .clone();
    let c = context(&bridge);
    let mut host = WindowBridge::new(bridge);
    host.set_context(c.clone(), false).unwrap();
    let client = host.connect(WindowRole::SymbolLibrary).unwrap();
    let mut map = row["mappings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["symbol"] == key && m["current"] == true)
        .unwrap()
        .clone();
    map["symbol_default"] = false.into();
    let result = host.dispatch(WindowRole::SymbolLibrary, &client, json!({"type":"manufacturer_library","request":{"operation":"mutate","context":c,"action":"library.manufacturer_parts.save_mapping","expected":row["token"],"input":"1","values":{"kind":"mapping","map":map}}}));
    assert!(result.is_ok(), "{result:?}");
    assert!(host.dispatch(WindowRole::SymbolLibrary, &client, json!({"type":"manufacturer_library","request":{"operation":"mutate","context":c,"action":"library.manufacturer_parts.publish","expected":row["token"],"input":"2","values":{"kind":"part"}}})).is_err());
}

#[test]
fn selecting_equipment_retains_its_mfp_while_a_selected_port_has_its_own_assignment() {
    let (dir, mut b, key, part) = setup();
    let c = context(&b);
    call(&mut b,json!({"type":"place_symbol","context":c,"symbol":key,"device":null,"designation":"-A1","position":["0","0"]})).unwrap();
    let s = snap(&b);
    let symbol = s["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["target"]["kind"] == "symbol")
        .unwrap();
    let target = symbol["target"].clone();
    let device = symbol["symbol"]["device"].clone();
    let mut c = context(&b);
    c["selection"] = json!([target]);
    let input = snap(&b)["next_input"].clone();
    call(&mut b,json!({"type":"connector_edit","context":c,"edit":{"kind":"group","symbol":target["id"],"name":"ETH1"},"input":input})).unwrap();
    let part_key = format!("{}:{}", part.definition, part.revision);
    for (selection, expected) in [
        (
            json!([{"kind":"device","id":device}]),
            Some(part_key.as_str()),
        ),
        (json!([target]), None),
    ] {
        let mut c = context(&b);
        c["selection"] = selection;
        let row = call(
            &mut b,
            json!({"type":"action","action":"project.manufacturer_parts.edit","context":c}),
        )
        .unwrap()["manufacturer_parts"]
            .clone();
        let selected = row["devices"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["id"] == device)
            .unwrap();
        assert_eq!(selected["state"]["assignment"]["part"].as_str(), expected);
        call(&mut b,json!({"type":"manufacturer_parts","request":{"operation":"cancel","review":row["review"]}})).unwrap();
    }
    let path = dir.path().join("equipment-port.json");
    b.save_as(&path).unwrap();
    let model = decode_project(&std::fs::read_to_string(path).unwrap()).unwrap();
    let actual: DeviceId = device.as_str().unwrap().parse().unwrap();
    assert_eq!(
        model
            .device_part_state(actual)
            .unwrap()
            .assignment
            .as_ref()
            .unwrap()
            .part,
        part
    );
    assert!(
        model
            .device(actual)
            .unwrap()
            .connectors()
            .next()
            .unwrap()
            .part
            .is_none()
    );
}
