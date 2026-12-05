//! Captured hierarchy layouts, actual core projections and guarded return navigation.
use ecad_adapters::*;
use ecad_app::ProjectStore;
use ecad_bridge::{DesktopBridge, Request};
use ecad_domain::*;
use serde_json::{Value, json};
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn context(b: &DesktopBridge) -> Value {
    json!({"revision":snap(b)["revision"],"selection":[],"view":format!("{:032x}",1),"sheet":format!("{:032x}",1),"focus":"workspace"})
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
#[path = "../../ecad-domain/tests/support/hierarchy_fixture.rs"]
mod fixture;
use fixture::*;
fn setup() -> (tempfile::TempDir, DesktopBridge) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("hierarchy.json");
    JsonFile::new(&path).save(&fixture()).unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    b.open(&path).unwrap();
    (dir, b)
}
fn begin(b: &mut DesktopBridge) -> Value {
    action(b, "project.hierarchy.edit").unwrap()["hierarchy"].clone()
}
fn preview(
    b: &mut DesktopBridge,
    row: &Value,
    edit: Value,
) -> Result<Value, ecad_bridge::BridgeError> {
    call(b,json!({"type":"hierarchy","request":{"operation":"preview","review":row["review"],"edit":edit}})).map(|r|r["hierarchy"].clone())
}
fn finish(
    b: &mut DesktopBridge,
    op: &str,
    field: &str,
    value: Value,
) -> Result<Value, ecad_bridge::BridgeError> {
    let mut req = json!({"operation":op,"input":snap(b)["next_input"]});
    req[field] = value;
    call(b, json!({"type":"hierarchy","request":req}))
}
fn follow(
    b: &mut DesktopBridge,
    ctx: Value,
    kind: &str,
    id: String,
    sheet: Value,
    route: Value,
) -> Result<Value, ecad_bridge::BridgeError> {
    let input = snap(b)["next_input"].clone();
    call(
        b,
        json!({"type":"hierarchy","request":{"operation":"follow","context":ctx,"kind":kind,"id":id,"sheet":sheet,"route":route,"input":input}}),
    )
}
#[test]
fn live_overview_has_real_interfaces_actual_core_ends_and_explicit_detail_return_navigation() {
    let (_, mut b) = setup();
    let initial = snap(&b);
    assert!(
        initial["actions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["id"] == "project.hierarchy.edit" && a["enabled"] == true)
    );
    let scene = initial["hierarchy"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["sheet"] == sheet(1).to_string())
        .unwrap();
    assert_eq!(scene["cables"][0]["cores"].as_array().unwrap().len(), 2);
    assert!(
        scene["cables"][0]["cores"][0]["ends"][1]
            .as_str()
            .unwrap()
            .contains("Sensor")
    );
    let ctx = context(&b);
    let result = follow(
        &mut b,
        ctx.clone(),
        "detail",
        sub(10).to_string(),
        Value::Null,
        Value::Null,
    )
    .unwrap();
    assert_eq!(result["activate_sheet"], sheet(2).to_string());
    assert_eq!(snap(&b)["revision"], initial["revision"]);
    assert!(!b.is_dirty());
    let mut detail = ctx.clone();
    detail["sheet"] = json!(sheet(2).to_string());
    detail["view"] = json!(ViewId::new(2).unwrap().to_string());
    let input = snap(&b)["next_input"].clone();
    let result = call(
        &mut b,
        json!({"type":"action","action":"hierarchy.back","context":detail,"input":input}),
    )
    .unwrap();
    assert_eq!(result["activate_sheet"], sheet(1).to_string());
    let result = follow(
        &mut b,
        ctx.clone(),
        "continuation",
        port(1).to_string(),
        Value::Null,
        Value::Null,
    )
    .unwrap();
    assert_eq!(result["activate_sheet"], sheet(2).to_string());
    let result = follow(
        &mut b,
        ctx,
        "core",
        wire(1).to_string(),
        json!(sheet(2).to_string()),
        json!(RouteId::new(1).unwrap().to_string()),
    )
    .unwrap();
    assert_eq!(result["select"][0]["kind"], "route");
}
#[test]
fn captured_review_protects_lifecycle_and_bad_preview_revokes_tokens_without_losing_exact_history()
{
    let (dir, mut b) = setup();
    let original = snap(&b);
    let key = b.revision_key();
    let row = begin(&mut b);
    assert!(b.is_dirty());
    assert_ne!(b.revision_key(), key);
    assert!(b.save_as(&dir.path().join("blocked.json")).is_err());
    let mut layout = row["layouts"][0].clone();
    layout["nodes"][0]["position"] = json!(["9007199254740993", "30000"]);
    let good = preview(&mut b, &row, json!({"kind":"layout","layout":layout})).unwrap();
    assert_eq!(
        good["candidate"][0]["nodes"][0]["position"][0],
        "9007199254740993"
    );
    let mut bad = good["candidate"][0].clone();
    bad["nodes"][0]["position"] = json!(["9223372036854775807", "0"]);
    assert!(preview(&mut b, &row, json!({"kind":"layout","layout":bad})).is_err());
    assert!(finish(&mut b, "commit", "token", good["token"].clone()).is_err());
    assert_eq!(snap(&b)["revision"], original["revision"]);
    let good = preview(&mut b, &row, json!({"kind":"layout","layout":layout})).unwrap();
    finish(&mut b, "commit", "token", good["token"].clone()).unwrap();
    let path = dir.path().join("saved.json");
    b.save_as(&path).unwrap();
    let saved = JsonFile::new(&path).load().unwrap();
    assert_eq!(
        saved.hierarchy_drawings()[&sheet(1)].nodes[&HierarchyNode::Device(device(1))].x,
        9007199254740993
    );
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["hierarchy"], original["hierarchy"]);
    action(&mut b, "document.redo").unwrap();
    action(&mut b, "document.save").unwrap();
    assert_eq!(JsonFile::new(&path).load().unwrap(), saved);
    b.open(&path).unwrap();
    assert!(finish(&mut b, "commit", "token", good["token"].clone()).is_err());
}
#[test]
fn stale_foreign_and_replayed_navigation_cannot_retarget_another_sheet_or_occurrence() {
    let (_, mut b) = setup();
    let ctx = context(&b);
    let input = snap(&b)["next_input"].clone();
    let request = json!({"type":"hierarchy","request":{"operation":"follow","context":ctx,"kind":"detail","id":sub(10).to_string(),"sheet":null,"route":null,"input":input}});
    call(&mut b, request.clone()).unwrap();
    assert_eq!(call(&mut b, request).unwrap_err().code, "replayed");
    assert!(
        follow(
            &mut b,
            ctx.clone(),
            "core",
            wire(1).to_string(),
            json!(sheet(3).to_string()),
            json!(RouteId::new(1).unwrap().to_string())
        )
        .is_err()
    );
    let row = begin(&mut b);
    let good = preview(
        &mut b,
        &row,
        json!({"kind":"subsystem","name":"New local","parent":null}),
    )
    .unwrap();
    finish(&mut b, "commit", "token", good["token"].clone()).unwrap();
    assert!(
        follow(
            &mut b,
            ctx,
            "detail",
            sub(10).to_string(),
            Value::Null,
            Value::Null
        )
        .is_err()
    );
    let row = begin(&mut b);
    let mut foreign = row.clone();
    foreign["review"] = json!("foreign");
    let good = preview(
        &mut b,
        &row,
        json!({"kind":"subsystem","name":"Next local","parent":null}),
    )
    .unwrap();
    assert!(
        preview(
            &mut b,
            &foreign,
            json!({"kind":"subsystem","name":"Foreign","parent":null})
        )
        .is_err()
    );
    finish(&mut b, "commit", "token", good["token"].clone()).unwrap();
}

#[test]
fn navigation_projection_retains_real_visit_identity_and_clears_on_project_replacement() {
    let (dir, mut b) = setup();
    let before = snap(&b);
    assert_eq!(before["project_id"], fixture().id().to_string());
    assert!(before["hierarchy_trail"].as_array().unwrap().is_empty());
    let ctx = context(&b);
    let reply = follow(
        &mut b,
        ctx.clone(),
        "detail",
        sub(10).to_string(),
        Value::Null,
        Value::Null,
    )
    .unwrap();
    let trace = snap(&b);
    assert_eq!(
        reply["snapshot"]["hierarchy_trail"],
        trace["hierarchy_trail"]
    );
    assert_eq!(
        trace["hierarchy_trail"][0]["source"]["id"],
        sheet(1).to_string()
    );
    assert_eq!(
        trace["hierarchy_trail"][0]["destination"]["id"],
        sheet(2).to_string()
    );
    assert_eq!(trace["revision"], before["revision"]);
    assert_eq!(trace["scene"], before["scene"]);
    let mut detail = ctx;
    detail["sheet"] = json!(sheet(2).to_string());
    detail["view"] = json!(ViewId::new(2).unwrap().to_string());
    let input = snap(&b)["next_input"].clone();
    call(
        &mut b,
        json!({"type":"action","action":"hierarchy.back","context":detail,"input":input}),
    )
    .unwrap();
    assert!(snap(&b)["hierarchy_trail"].as_array().unwrap().is_empty());
    let context = context(&b);
    follow(
        &mut b,
        context,
        "detail",
        sub(10).to_string(),
        Value::Null,
        Value::Null,
    )
    .unwrap();
    b.open(&dir.path().join("hierarchy.json")).unwrap();
    assert!(snap(&b)["hierarchy_trail"].as_array().unwrap().is_empty());
}

#[test]
fn sheet_copy_retains_hierarchy_layout_and_detail_destinations() {
    let (_dir, mut b) = setup();
    let before = snap(&b);
    let reply = action(&mut b, "drawing.sheet.duplicate").unwrap();
    let scenes = reply["snapshot"]["hierarchy"].as_array().unwrap();
    let original = scenes
        .iter()
        .find(|s| s["sheet"] == sheet(1).to_string())
        .unwrap();
    let copy = scenes
        .iter()
        .find(|s| s["sheet"] == reply["activate_sheet"])
        .unwrap();
    assert_eq!(copy["nodes"], original["nodes"]);
    assert_eq!(copy["markers"], original["markers"]);
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["hierarchy"], before["hierarchy"]);
}
