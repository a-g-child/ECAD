//! Real cable catalogue storage, guarded publication and project-preset handoffs.
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn context(b: &DesktopBridge) -> Value {
    let s = snap(b);
    json!({"revision":s["revision"],"selection":[],"view":s["views"][0]["id"],"sheet":s["sheets"][0]["id"],"focus":"workspace"})
}
fn call(b: &mut DesktopBridge, mut value: Value) -> Result<Value, ecad_bridge::BridgeError> {
    if (value["type"] == "cable_library" && value["request"]["operation"] != "query")
        || (value["type"] == "cables" && value["request"]["operation"] != "preview")
    {
        value["request"]["input"] = snap(b)["next_input"].clone();
    } else if matches!(value["type"].as_str(), Some("action")) {
        value["input"] = snap(b)["next_input"].clone();
    }
    b.handle(serde_json::from_value::<Request>(value).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn query(b: &mut DesktopBridge) -> Value {
    call(
        b,
        json!({"type":"cable_library","request":{"operation":"query"}}),
    )
    .unwrap()["cable_library"]
        .clone()
}
fn mutate(
    b: &mut DesktopBridge,
    op: &str,
    values: Value,
) -> Result<Value, ecad_bridge::BridgeError> {
    let c = context(b);
    let token = query(b)["token"].clone();
    call(
        b,
        json!({"type":"cable_library","request":{"operation":"mutate","action":format!("library.cables.{op}"),"expected":token,"context":c,"values":values}}),
    )
}
fn entry(base: Value, cores: &str) -> Value {
    json!({"kind":"save","base":base,"name":"Data cable","cores":cores,"manufacturer":"Example","part_number":"D-4","reference":"Datasheet","properties":[{"label":"Jacket material","value":"PUR"}],"photos":[],"category":null,"description":"Shielded data cable","tags":["data","flexible"]})
}
#[test]
fn cable_library_publication_is_independent_and_exact_revision_presets_create_real_cores_with_one_undo()
 {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cables.json");
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_cable_store(&path).unwrap();
    let before = snap(&b);
    assert!(!path.exists());
    query(&mut b);
    assert!(!path.exists());
    let mut authored = entry(Value::Null, "4");
    authored["attributes"] = json!({"area_mm2":"2.5","class":"SDI / Video"});
    authored["core_layout"] =
        json!({"1":{"mark":"01","colours":["Blue","Black"],"area_mm2":"0.75"}});
    authored["groups"] =
        json!([{"name":"Mechanical","properties":[{"label":"Jacket","value":"PUR"}]}]);
    let first = mutate(&mut b, "save", authored).unwrap()["cable_library"].clone();
    assert_eq!(first["revisions"][0]["attributes"]["area_mm2"], "2.5");
    let key = first["selected"].clone();
    let second =
        mutate(&mut b, "revise", entry(key.clone(), "8")).unwrap()["cable_library"].clone();
    assert_eq!(second["revisions"].as_array().unwrap().len(), 2);
    assert_eq!(snap(&b)["revision"], before["revision"]);
    let organisation =
        mutate(&mut b, "save", entry(key.clone(), "4")).unwrap()["cable_library"].clone();
    assert_eq!(
        organisation["revisions"], second["revisions"],
        "Editing unchanged old-body metadata must not roll back the current recommendation"
    );

    let used = mutate(&mut b, "use", json!({"kind":"selected","key":key})).unwrap();
    assert_eq!(used["cable_preset"]["cores"], "4");
    assert_eq!(used["cable_preset"]["name"], "Data cable");
    assert_eq!(snap(&b)["revision"], before["revision"]);
    let review = &used["cables"];
    let endpoints = &review["endpoints"];
    assert!(endpoints.as_array().unwrap().len() >= 2);
    let p=call(&mut b,json!({"type":"cables","request":{"operation":"preview","review":review["review"],"edit":{"kind":"upsert","id":review["new_id"],"designation":"DRAFT-1","endpoints":[endpoints[0]["id"],endpoints[1]["id"]],"conductors":[],"transfers":[],"new_spares":"4"}}})).unwrap();
    call(
        &mut b,
        json!({"type":"cables","request":{"operation":"commit","token":p["cables"]["token"]}}),
    )
    .unwrap();
    let saved = dir.path().join("classified-project.json");
    b.save_as(&saved).unwrap();
    let project = ecad_adapters::decode_project(&std::fs::read_to_string(saved).unwrap()).unwrap();
    let cable = project
        .cable(review["new_id"].as_str().unwrap().parse().unwrap())
        .unwrap();
    assert_eq!(cable.class(), "SDI / Video");
    let physical: Vec<_> = cable
        .conductors()
        .map(|id| project.conductor(id).unwrap().physical())
        .collect();
    let marked = physical.iter().find(|p| p.core_mark.is_some()).unwrap();
    assert_eq!(marked.core_mark.as_ref().unwrap().as_str(), "01");
    assert_eq!(
        marked.colours.as_ref().unwrap().descriptions(),
        &["Blue", "Black"]
    );
    assert_eq!(marked.nominal_area.unwrap().format_mm2(), "0.75");
    assert_eq!(
        physical
            .iter()
            .filter(|p| p.nominal_area.unwrap().format_mm2() == "2.5")
            .count(),
        3
    );
    let reedit_context = context(&b);
    let reopened_review = call(
        &mut b,
        json!({"type":"action","action":"project.cables.edit","context":reedit_context}),
    )
    .unwrap();
    let state = &reopened_review["cables"];
    let target = state["cables"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == review["new_id"])
        .unwrap();
    let core = state["conductors"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["physical"]["mark"] == "01")
        .unwrap();
    let edit = json!({"kind":"upsert","id":target["id"],"designation":target["designation"],"endpoints":target["endpoints"],"conductors":target["conductors"],"transfers":[],
        "physical":{(core["id"].as_str().unwrap()):{"mark":"02","colours":["Green","Yellow"],"area_mm2":"1.5"}}});
    let proposal = call(&mut b,json!({"type":"cables","request":{"operation":"preview","review":state["review"],"edit":edit}})).unwrap();
    call(&mut b,json!({"type":"cables","request":{"operation":"commit","token":proposal["cables"]["token"]}})).unwrap();
    let edited_path = dir.path().join("edited.json");
    b.save_as(&edited_path).unwrap();
    let edited =
        ecad_adapters::decode_project(&std::fs::read_to_string(edited_path).unwrap()).unwrap();
    let id = core["id"].as_str().unwrap().parse().unwrap();
    assert_eq!(
        edited
            .conductor(id)
            .unwrap()
            .physical()
            .core_mark
            .as_ref()
            .unwrap()
            .as_str(),
        "02"
    );
    let undo_context = context(&b);
    call(
        &mut b,
        json!({"type":"action","action":"document.undo","context":undo_context}),
    )
    .unwrap();
    let restored_path = dir.path().join("restored.json");
    b.save_as(&restored_path).unwrap();
    let restored =
        ecad_adapters::decode_project(&std::fs::read_to_string(restored_path).unwrap()).unwrap();
    assert_eq!(restored.conductor(id), project.conductor(id));
    let after = snap(&b);
    let count = |s: &Value| {
        s["objects"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["target"]["kind"] == "conductor")
            .count()
    };
    assert_eq!(count(&after), count(&before) + 4);
    let c = context(&b);
    call(
        &mut b,
        json!({"type":"action","action":"document.undo","context":c}),
    )
    .unwrap();
    assert_eq!(count(&snap(&b)), count(&before));
    assert_eq!(snap(&b)["scene"], before["scene"]);
    let mut reopened = DesktopBridge::demo().unwrap();
    reopened.configure_cable_store(&path).unwrap();
    assert_eq!(query(&mut reopened)["revisions"], second["revisions"]);
}
#[test]
fn catalogue_tokens_pending_fields_and_invalid_edits_preserve_document_and_library() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_cable_store(dir.path().join("cables.json"))
        .unwrap();
    let initial = query(&mut b);
    let before = snap(&b);
    let category = mutate(
        &mut b,
        "category",
        json!({"kind":"category","id":null,"parent":null,"name":"Data"}),
    )
    .unwrap()["cable_library"]
        .clone();
    let c = context(&b);
    assert!(call(&mut b,json!({"type":"cable_library","request":{"operation":"mutate","action":"library.cables.save","expected":initial["token"],"context":c,"values":entry(Value::Null,"4")}})).is_err());
    let token = category["token"].clone();
    call(&mut b,json!({"type":"cable_library","request":{"operation":"pending","expected":token,"pending":true}})).unwrap();
    assert!(b.is_dirty());
    let c = context(&b);
    assert!(
        call(
            &mut b,
            json!({"type":"action","action":"document.undo","context":c})
        )
        .is_err()
    );
    assert!(mutate(&mut b, "save", entry(Value::Null, "0")).is_err());
    assert_eq!(query(&mut b)["token"], token);
    assert_eq!(snap(&b)["revision"], before["revision"]);
    call(&mut b,json!({"type":"cable_library","request":{"operation":"pending","expected":token,"pending":false}})).unwrap();
    let mut v = entry(Value::Null, "4");
    v["unexpected"] = true.into();
    assert!(mutate(&mut b, "save", v).is_err());
    assert_eq!(query(&mut b)["revisions"], json!([]));
    let last = snap(&b)["next_input"]
        .as_str()
        .unwrap()
        .parse::<u64>()
        .unwrap()
        - 1;
    let r:Request=serde_json::from_value(json!({"type":"cable_library","request":{"operation":"pending","pending":false,"expected":token,"input":last.to_string()}})).unwrap();
    assert!(b.handle(r).is_err());
}
#[test]
fn failed_external_publication_and_reload_keep_the_observed_catalogue() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cables.json");
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_cable_store(&path).unwrap();
    let good = mutate(&mut b, "save", entry(Value::Null, "4")).unwrap()["cable_library"].clone();
    std::fs::write(&path, "external invalid edit").unwrap();
    assert!(mutate(&mut b, "save", entry(good["selected"].clone(), "8")).is_err());
    assert_eq!(query(&mut b)["revisions"], good["revisions"]);
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "external invalid edit"
    );
    assert!(mutate(&mut b, "reload", json!({"kind":"empty"})).is_err());
    assert_eq!(query(&mut b)["token"], good["token"]);
}

#[test]
fn routine_metadata_saves_and_explicit_milestones_roundtrip_separately() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cables.json");
    let mut bridge = DesktopBridge::demo().unwrap();
    bridge.configure_cable_store(&path).unwrap();
    let first =
        mutate(&mut bridge, "save", entry(Value::Null, "4")).unwrap()["cable_library"]["selected"]
            .clone();
    let mut edit = entry(first.clone(), "4");
    edit["description"] = json!("Measured on site");
    let second =
        mutate(&mut bridge, "save", edit.clone()).unwrap()["cable_library"]["selected"].clone();
    edit["base"] = second.clone();
    let unchanged = mutate(&mut bridge, "save", edit.clone()).unwrap();
    assert_eq!(unchanged["cable_library"]["selected"], second);
    let milestone = mutate(&mut bridge, "revise", edit).unwrap()["cable_library"].clone();
    assert_eq!(milestone["revisions"].as_array().unwrap().len(), 2);
    let mut reopened = DesktopBridge::demo().unwrap();
    reopened.configure_cable_store(path).unwrap();
    let data = query(&mut reopened);
    let row = |key: &Value| {
        data["revisions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| &r["key"] == key)
            .unwrap()
    };
    assert!(
        !data["revisions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["key"] == first)
    );
    assert_eq!(row(&second)["description"], "Measured on site");
    assert_eq!(row(&second)["number"], "1");
    assert_eq!(row(&milestone["selected"])["number"], "2");
    assert!(mutate(&mut reopened, "revise", entry(first, "8")).is_err());
}
