//! Occurrence ownership reviews retain exact targets, electrical state, source ancestry and history.
use ecad_adapters::*;
use ecad_app::ProjectStore;
use ecad_bridge::{DesktopBridge, Request};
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
fn context(b: &DesktopBridge, root: SubsystemId) -> Value {
    json!({"revision":snapshot(b)["revision"],"selection":[{"kind":"subsystem","id":root.to_string()}],"view":null,"sheet":null,"focus":"workspace"})
}
fn action(
    b: &mut DesktopBridge,
    root: SubsystemId,
    id: &str,
) -> Result<Value, ecad_bridge::BridgeError> {
    call(
        b,
        json!({"type":"action","context":context(b,root),"action":id,"input":snapshot(b)["next_input"]}),
    )
}
fn commit(b: &mut DesktopBridge, token: &Value) -> Result<Value, ecad_bridge::BridgeError> {
    call(
        b,
        json!({"type":"ownership_commit","token":token,"input":snapshot(b)["next_input"]}),
    )
}
fn setup() -> (
    tempfile::TempDir,
    DesktopBridge,
    InstanceBinding,
    InstanceBinding,
) {
    let (s, a, c) = fixture::setup();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("project.json");
    JsonFile::new(&path).save(s.project()).unwrap();
    (dir, DesktopBridge::from_path(&path).unwrap(), a, c)
}
fn saved(b: &mut DesktopBridge, dir: &tempfile::TempDir) -> Project {
    let request = json!({"type":"action","action":"document.save","input":snapshot(b)["next_input"],"context":{"revision":snapshot(b)["revision"],"selection":[],"view":null,"sheet":null,"focus":"workspace"}});
    call(b, request).unwrap();
    JsonFile::new(dir.path().join("project.json"))
        .load()
        .unwrap()
}

#[test]
fn reviewed_localization_and_forgetting_preserve_sources_equipment_other_pins_and_exact_undo() {
    let (dir, mut b, a, c) = setup();
    let before = saved(&mut b, &dir);
    let snapshot_before = snapshot(&b);
    let review =
        action(&mut b, a.root(), "project.subsystems.make_local").unwrap()["ownership"].clone();
    assert_eq!(review["source"], a.source().to_string());
    assert_eq!(review["root"], a.root().to_string());
    assert_eq!(snapshot(&b)["revision"], snapshot_before["revision"]);
    commit(&mut b, &review["token"]).unwrap();
    let local = saved(&mut b, &dir);
    assert!(local.instance(a.root()).is_none());
    assert_eq!(local.local_origin(a.root()), Some(&a));
    assert_eq!(local.instance(c.root()), Some(&c));
    let mut expected = before.clone();
    expected.detach_instance(a.root()).unwrap();
    assert_eq!(local, expected);
    assert!(commit(&mut b, &review["token"]).is_err());
    let forget =
        action(&mut b, a.root(), "project.subsystems.forget_ancestry").unwrap()["ownership"]
            .clone();
    commit(&mut b, &forget["token"]).unwrap();
    expected.forget_local_origin(a.root()).unwrap();
    assert_eq!(saved(&mut b, &dir), expected);
    action(&mut b, a.root(), "document.undo").unwrap();
    assert_eq!(saved(&mut b, &dir), local);
    action(&mut b, a.root(), "document.undo").unwrap();
    assert_eq!(saved(&mut b, &dir), before);
    action(&mut b, a.root(), "document.redo").unwrap();
    assert_eq!(saved(&mut b, &dir), local);
}
#[test]
fn changed_superseded_foreign_pending_and_replayed_reviews_cannot_commit() {
    let (dir, mut b, a, c) = setup();
    let first =
        action(&mut b, a.root(), "project.subsystems.make_local").unwrap()["ownership"].clone();
    let second =
        action(&mut b, c.root(), "project.subsystems.make_local").unwrap()["ownership"].clone();
    assert!(commit(&mut b, &first["token"]).is_err());
    let pending = context(&b, c.root());
    let request = json!({"type":"inspector_pending","context":pending,"pending":true,"input":snapshot(&b)["next_input"]});
    call(&mut b, request).unwrap();
    assert!(commit(&mut b, &second["token"]).is_err());
    let request = json!({"type":"inspector_pending","context":context(&b,c.root()),"pending":false,"input":snapshot(&b)["next_input"]});
    call(&mut b, request).unwrap();
    commit(&mut b, &second["token"]).unwrap();
    assert!(commit(&mut b, &second["token"]).is_err());
    let fresh =
        action(&mut b, a.root(), "project.subsystems.make_local").unwrap()["ownership"].clone();
    action(&mut b, c.root(), "document.undo").unwrap();
    assert!(commit(&mut b, &fresh["token"]).is_err());
    let before = saved(&mut b, &dir);
    b.open(&dir.path().join("project.json")).unwrap();
    assert!(commit(&mut b, &fresh["token"]).is_err());
    assert_eq!(saved(&mut b, &dir), before);
}
#[test]
fn inspector_scope_separates_occurrence_parameters_locks_and_historical_ancestry() {
    let (_dir, mut b, a, _c) = setup();
    let request = json!({"type":"inspect","context":context(&b,a.root())});
    let rows = call(&mut b, request).unwrap()["properties"].clone();
    assert!(
        rows.as_array()
            .unwrap()
            .iter()
            .any(|r| r["scope"] == "Source and ancestry"
                && r["display"].as_str().unwrap().contains("Pinned occurrence"))
    );
    let review =
        action(&mut b, a.root(), "project.subsystems.make_local").unwrap()["ownership"].clone();
    commit(&mut b, &review["token"]).unwrap();
    let request = json!({"type":"inspect","context":context(&b,a.root())});
    let rows = call(&mut b, request).unwrap()["properties"].clone();
    assert!(
        rows.as_array()
            .unwrap()
            .iter()
            .any(|r| r["display"].as_str().unwrap().contains("historical source"))
    );
    assert!(action(&mut b, a.root(), "project.subsystems.make_local").is_err());
}

#[test]
fn cancellation_revokes_only_its_token_and_registry_rejects_members_multiple_roots_and_active_tools()
 {
    use ecad_app::*;
    let (_dir, mut b, a, c) = setup();
    let first =
        action(&mut b, a.root(), "project.subsystems.make_local").unwrap()["ownership"].clone();
    let request = json!({"type":"ownership_cancel","token":first["token"],"input":snapshot(&b)["next_input"]});
    call(&mut b, request).unwrap();
    assert!(commit(&mut b, &first["token"]).is_err());
    let next =
        action(&mut b, c.root(), "project.subsystems.make_local").unwrap()["ownership"].clone();
    let request = json!({"type":"ownership_cancel","token":first["token"],"input":snapshot(&b)["next_input"]});
    call(&mut b, request).unwrap();
    commit(&mut b, &next["token"]).unwrap();
    let (s, a, c) = fixture::setup();
    let registry = ActionRegistry::builtins();
    let id = ActionId::new("project.subsystems.make_local").unwrap();
    let mut ctx = ActionContext::for_session(&s);
    ctx.selection.insert(ObjectRef::Subsystem(a.root()));
    assert!(registry.state(&id, &ctx, Some(&s)).enabled());
    ctx.tool_active = true;
    assert!(!registry.state(&id, &ctx, Some(&s)).enabled());
    ctx.tool_active = false;
    ctx.selection.insert(ObjectRef::Subsystem(c.root()));
    assert!(!registry.state(&id, &ctx, Some(&s)).enabled());
    ctx.selection = s
        .project()
        .devices()
        .take(1)
        .map(|d| ObjectRef::Device(d.id()))
        .collect();
    assert!(!registry.state(&id, &ctx, Some(&s)).enabled());
}
