//! Captured cable declaration/mapping reviews preserve actual physical/topological intent.
use ecad_adapters::*;
use ecad_app::ProjectStore;
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};
#[allow(dead_code)]
#[path = "../../ecad-adapters/tests/support/cable_part_fixture.rs"]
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
    action(b, "project.cable_parts.edit").unwrap()["cable_parts"].clone()
}
fn edit(r: &Value) -> Value {
    let c = r["new_cores"].as_array().unwrap();
    let wires = r["cables"][0]["cores"].as_array().unwrap();
    json!({"cable":r["cables"][0]["id"],"source":{"key":r["new_part"],"manufacturer":"Fictional cable maker","order_code":"TEST-CABLE","description":"Fixture only","source":"Local fictional declaration","cores":(0..3).map(|i|json!({"id":c[i],"designation":format!("P{}",i+1),"roles":["signal"],"max_voltage_mv":u64::MAX.to_string(),"max_current_ma":"1000","nominal_area_mm2":"0.75"})).collect::<Vec<_>>(),"construction":{"pairs":[[c[0],c[1]]],"screens":[[c[0],c[1],c[2]],[c[0],c[1],c[2]]]}},"state":{"requirements":wires.iter().map(|w|json!({"conductor":w["id"],"role":"signal","voltage_mv":"24000","current_ma":"1000"})).collect::<Vec<_>>(),"assignment":{"part":r["new_part"],"cores":[[c[0],wires[1]["id"]],[c[1],wires[0]["id"]],[c[2],wires[2]["id"]]],"allow_unverified":false}}})
}
fn preview(b: &mut DesktopBridge, r: &Value, e: Value) -> Value {
    call(b,json!({"type":"cable_parts","request":{"operation":"preview","review":r["review"],"edit":e}})).unwrap()["cable_parts"].clone()
}
fn commit(b: &mut DesktopBridge, r: &Value) -> Result<Value, ecad_bridge::BridgeError> {
    let input = snap(b)["next_input"].clone();
    call(
        b,
        json!({"type":"cable_parts","request":{"operation":"commit","token":r["token"],"input":input}}),
    )
}
fn cancel(b: &mut DesktopBridge, r: &Value) {
    let input = snap(b)["next_input"].clone();
    call(b,json!({"type":"cable_parts","request":{"operation":"cancel","review":r["review"],"input":input}})).unwrap();
}
#[test]
fn captured_selection_undo_save_and_reopen_preserve_spares_bonds_and_physical_fields() {
    let (dir, mut b) = setup();
    let original = JsonFile::new(dir.path().join("p.json"))
        .with_saved_templates()
        .load()
        .unwrap();
    let revision = snap(&b)["revision"].clone();
    let r = begin(&mut b);
    assert!(b.is_dirty());
    assert_eq!(r["cables"].as_array().unwrap().len(), 2);
    assert_eq!(r["cables"][0]["cores"][0]["core_mark"], "M3");
    assert_eq!(r["cables"][0]["cores"][0]["wire_number"], "W1");
    assert_eq!(r["cables"][0]["cores"][0]["colours"], json!(["blue"]));
    assert!(
        r["cables"][0]["cores"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["spare"] == true)
    );
    assert_eq!(r["cables"][1]["cores"], json!([]));
    let p = preview(&mut b, &r, edit(&r));
    assert!(p["token"].is_string());
    assert_eq!(p["findings"], json!([]));
    assert_eq!(snap(&b)["revision"], revision);
    commit(&mut b, &p).unwrap();
    action(&mut b, "document.save").unwrap();
    let selected =
        decode_project(&std::fs::read_to_string(dir.path().join("p.json")).unwrap()).unwrap();
    assert_eq!(
        selected.conductors().collect::<Vec<_>>(),
        original.conductors().collect::<Vec<_>>()
    );
    assert_eq!(
        selected.cables().collect::<Vec<_>>(),
        original.cables().collect::<Vec<_>>()
    );
    assert_eq!(selected.cable_part_states().len(), 1);
    action(&mut b, "document.undo").unwrap();
    action(&mut b, "document.save").unwrap();
    assert_eq!(
        decode_project(&std::fs::read_to_string(dir.path().join("p.json")).unwrap()).unwrap(),
        original
    );
    action(&mut b, "document.redo").unwrap();
    action(&mut b, "document.save").unwrap();
    let mut reopened = DesktopBridge::from_path(&dir.path().join("p.json")).unwrap();
    let r = begin(&mut reopened);
    assert_eq!(r["parts"][0]["cores"][0]["nominal_area_mm2"], "0.75");
    assert_eq!(r["cables"][0]["status"], "Checked declarations");
    cancel(&mut reopened, &r);
}
#[test]
fn hard_area_rating_pair_and_screen_mismatches_revoke_old_proposals_even_when_acknowledged() {
    let (_dir, mut b) = setup();
    let r = begin(&mut b);
    let good = preview(&mut b, &r, edit(&r));
    for n in 0..4 {
        let mut e = edit(&r);
        e["state"]["assignment"]["allow_unverified"] = json!(true);
        match n {
            0 => e["source"]["cores"][0]["nominal_area_mm2"] = json!("1.5"),
            1 => e["state"]["requirements"][0]["current_ma"] = json!("1001"),
            2 => e["source"]["construction"]["pairs"] = json!([]),
            _ => {
                e["source"]["construction"]["screens"]
                    .as_array_mut()
                    .unwrap()
                    .pop();
            }
        }
        let p = preview(&mut b, &r, e);
        assert!(p["token"].is_null());
        assert!(
            p["findings"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f["incompatible"] == true)
        );
        assert!(commit(&mut b, &good).is_err());
    }
    cancel(&mut b, &r);
}
#[test]
fn unknown_construction_stays_unverified_and_clearing_state_preserves_catalogue_and_actual_cores() {
    let (_dir, mut b) = setup();
    let r = begin(&mut b);
    let mut e = edit(&r);
    e["source"]["construction"] = Value::Null;
    let p = preview(&mut b, &r, e.clone());
    assert!(p["token"].is_null());
    assert_eq!(p["findings"][0]["code"], "ConstructionUnknown");
    e["state"]["assignment"]["allow_unverified"] = json!(true);
    let p = preview(&mut b, &r, e);
    commit(&mut b, &p).unwrap();
    let r = begin(&mut b);
    assert_eq!(r["cables"][0]["status"], "Unverified");
    let empty = json!({"cable":r["cables"][0]["id"],"source":null,"state":{"requirements":[],"assignment":null}});
    let p = preview(&mut b, &r, empty);
    commit(&mut b, &p).unwrap();
    let r = begin(&mut b);
    assert_eq!(r["parts"].as_array().unwrap().len(), 1);
    assert_eq!(
        r["cables"][0]["state"],
        json!({"requirements":[],"assignment":null})
    );
    assert_eq!(r["cables"][0]["cores"].as_array().unwrap().len(), 3);
    cancel(&mut b, &r);
}
#[test]
fn draft_recovery_replay_and_cross_tool_lifecycle_guards_preserve_exact_unfinished_values() {
    let (dir, mut b) = setup();
    let before = snap(&b);
    let r = begin(&mut b);
    let good = preview(&mut b, &r, edit(&r));
    let key = b.revision_key();
    let mut raw = edit(&r);
    raw["source"]["cores"][0]["nominal_area_mm2"] = json!("unfinished exact input");
    call(&mut b,json!({"type":"cable_parts","request":{"operation":"draft","review":r["review"],"edit":raw}})).unwrap();
    assert_ne!(b.revision_key(), key);
    let recovered = serde_json::to_value(b.snapshot()).unwrap()["cable_parts"].clone();
    assert_eq!(recovered["draft"], raw);
    assert!(recovered["token"].is_null());
    assert!(commit(&mut b, &good).is_err());
    for name in [
        "document.undo",
        "document.save",
        "project.manufacturer_parts.edit",
        "project.cables.edit",
        "project.cable_parts.edit",
    ] {
        assert!(action(&mut b, name).is_err());
    }
    assert!(b.save_as(&dir.path().join("other.json")).is_err());
    assert!(b.open(&dir.path().join("p.json")).is_err());
    assert_eq!(snap(&b)["revision"], before["revision"]);
    let input = snap(&b)["next_input"].clone();
    cancel(&mut b, &r);
    assert!(!b.is_dirty());
    assert!(call(&mut b,json!({"type":"cable_parts","request":{"operation":"cancel","review":r["review"],"input":input}})).is_err());
}
#[test]
fn malformed_mapping_coverage_unknown_fields_and_replaced_reviews_cannot_edit() {
    let (_dir, mut b) = setup();
    let r = begin(&mut b);
    let revision = snap(&b)["revision"].clone();
    for n in 0..6 {
        let mut e = edit(&r);
        match n {
            0 => {
                e["state"]["assignment"]["cores"][0][1] =
                    e["state"]["assignment"]["cores"][1][1].clone()
            }
            1 => {
                e["state"]["assignment"]["cores"]
                    .as_array_mut()
                    .unwrap()
                    .pop();
            }
            2 => e["source"]["cores"][0]["nominal_area_mm2"] = json!(0.75),
            3 => {
                e["source"]["construction"]["screens"][0] =
                    json!([r["new_cores"][0], r["new_cores"][0]])
            }
            4 => e["extra"] = json!(true),
            _ => e["cable"] = r["cables"][1]["id"].clone(),
        }
        let p = preview(&mut b, &r, e);
        assert!(p["token"].is_null());
        assert!(p["error"].is_string());
        assert_eq!(snap(&b)["revision"], revision);
    }
    assert!(serde_json::from_value::<Request>(json!({"type":"cable_parts","request":{"operation":"cancel","review":"r","input":"1","extra":true}})).is_err());
    cancel(&mut b, &r);
    let newer = begin(&mut b);
    assert!(call(&mut b,json!({"type":"cable_parts","request":{"operation":"preview","review":r["review"],"edit":edit(&r)}})).is_err());
    cancel(&mut b, &newer);
}
#[test]
fn pinned_cables_are_visible_but_cannot_select_parts_without_make_local() {
    use ecad_app::{Session, instance_commands};
    use ecad_domain::*;
    use std::sync::Arc;
    let root = SubsystemId::new(1).unwrap();
    let reference = DefinitionRef::new(
        DefinitionId::new(1).unwrap(),
        DefinitionRevisionId::new(1).unwrap(),
    );
    let original = fixture::project();
    let mut source = Project::new(ProjectId::new(9).unwrap());
    source
        .insert_subsystem(Subsystem::new(root, "Module", None).unwrap())
        .unwrap();
    for d in original.devices() {
        source.insert_device(d.clone().in_subsystem(root)).unwrap();
    }
    for c in original.conductors().filter(|c| c.id() != fixture::wire(4)) {
        source.insert_conductor(c.clone()).unwrap();
    }
    source
        .insert_cable(original.cable(fixture::cable(1)).unwrap().clone())
        .unwrap();
    let source = Arc::new(SubsystemRevision::new(reference, root, source).unwrap());
    let mut p = Project::new(ProjectId::new(1).unwrap());
    p.insert_definition(source.clone()).unwrap();
    let ids = RandomIds::instance_ids(&source, InstanceLimits::default()).unwrap();
    let mut s = Session::new(p);
    s.execute_batch(
        s.revision(),
        instance_commands(
            s.project(),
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
    JsonFile::new(&path).save(s.project()).unwrap();
    let mut b = DesktopBridge::from_path(&path).unwrap();
    let revision = snap(&b)["revision"].clone();
    let r = begin(&mut b);
    assert_eq!(r["cables"][0]["editable"], false);
    let p = preview(&mut b, &r, edit(&r));
    assert!(p["token"].is_null());
    assert!(p["error"].as_str().unwrap().contains("Make local"));
    assert_eq!(snap(&b)["revision"], revision);
    cancel(&mut b, &r);
}
#[test]
fn actual_core_labels_remain_unambiguous_when_marks_collide_with_generated_qualifiers() {
    use ecad_domain::*;
    use std::collections::BTreeSet;
    let mut p = fixture::project();
    p.set_wire_number(fixture::wire(1), Some("M2".into()))
        .unwrap();
    let mut unmarked = p.conductor(fixture::wire(1)).unwrap().physical().clone();
    unmarked.core_mark = None;
    p.set_conductor_physical(fixture::wire(1), unmarked)
        .unwrap();
    let mut physical = p.conductor(fixture::wire(3)).unwrap().physical().clone();
    physical.core_mark = Some(CoreMark::new("M2 · core 2".into()).unwrap());
    p.set_conductor_physical(fixture::wire(3), physical)
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("p.json");
    JsonFile::new(&path).save(&p).unwrap();
    let mut b = DesktopBridge::from_path(&path).unwrap();
    let r = begin(&mut b);
    let cores = r["cables"][0]["cores"].as_array().unwrap();
    let labels = cores
        .iter()
        .map(|c| c["label"].as_str().unwrap())
        .collect::<BTreeSet<_>>();
    assert_eq!(labels.len(), 3);
    assert_eq!(cores[1]["label"], "M2 · core 2");
    assert_eq!(cores[2]["label"], "M2 · core 2 · core 3");
    cancel(&mut b, &r);
}
