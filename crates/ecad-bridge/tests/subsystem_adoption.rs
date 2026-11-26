//! Captured electrical revision review, part state, stale proposals and lifecycle guards.
use ecad_adapters::*;
use ecad_app::{Command, ProjectStore};
use ecad_bridge::{DesktopBridge, Request};
use ecad_domain::*;
use serde_json::{Value, json};
#[allow(dead_code)]
#[path = "../../ecad-adapters/tests/support/reusable_part_fixture.rs"]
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
        json!({"type":"action","action":id,"input":s["next_input"],"context":{"revision":s["revision"],"selection":[],"view":null,"sheet":null,"focus":"workspace"}}),
    )
}
fn setup(
    edit: impl FnOnce(&mut Project, &InstanceBinding),
) -> (
    tempfile::TempDir,
    DesktopBridge,
    InstanceBinding,
    InstanceBinding,
) {
    let (s, a, c) = fixture::setup();
    let mut p = s.project().clone();
    edit(&mut p, &a);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("project.json");
    JsonFile::new(&path).save(&p).unwrap();
    (dir, DesktopBridge::from_path(&path).unwrap(), a, c)
}
fn begin(b: &mut DesktopBridge) -> Value {
    action(b, "project.subsystems.update").unwrap()["subsystem_adoption"].clone()
}
fn edit(a: &InstanceBinding, n: u128) -> Value {
    json!({"root":a.root().to_string(),"target":fixture::source(n).to_string()})
}
fn preview(b: &mut DesktopBridge, r: &Value, edit: Value) -> Value {
    call(b,json!({"type":"subsystem_adoption","request":{"operation":"preview","review":r["review"],"edit":edit}})).unwrap()["subsystem_adoption"].clone()
}
fn commit(b: &mut DesktopBridge, r: &Value) -> Result<Value, ecad_bridge::BridgeError> {
    let input = snap(b)["next_input"].clone();
    call(
        b,
        json!({"type":"subsystem_adoption","request":{"operation":"commit","token":r["token"],"input":input}}),
    )
}
fn cancel(b: &mut DesktopBridge, r: &Value) {
    let input = snap(b)["next_input"].clone();
    call(b,json!({"type":"subsystem_adoption","request":{"operation":"cancel","review":r["review"],"input":input}})).unwrap();
}
#[test]
fn captured_part_only_adoption_reports_maps_and_keeps_other_pins_with_exact_history() {
    let (dir, mut b, a, c) = setup(|_, _| {});
    let store = JsonFile::new(dir.path().join("project.json")).with_saved_templates();
    let before = store.load().unwrap();
    let revision = snap(&b)["revision"].clone();
    let r = begin(&mut b);
    assert!(b.is_dirty());
    assert_eq!(r["occurrences"].as_array().unwrap().len(), 2);
    let p = preview(&mut b, &r, edit(&a, 2));
    assert!(p["token"].is_string());
    assert!(p["error"].is_null());
    let changes = p["changes"].as_array().unwrap();
    assert!(
        changes
            .iter()
            .any(|c| c["kind"] == "Device requirements and mapping")
    );
    assert!(
        changes
            .iter()
            .any(|c| c["kind"] == "Cable part declaration")
    );
    assert!(
        changes
            .iter()
            .filter(|c| c["kind"].as_str().unwrap().ends_with("part declaration"))
            .all(|c| !c.to_string().contains("role unknown"))
    );
    assert!(p["observations"].to_string().contains("Spare contact"));
    assert!(
        p["observations"]
            .to_string()
            .contains("Checked declarations")
    );
    assert_eq!(snap(&b)["revision"], revision);
    commit(&mut b, &p).unwrap();
    action(&mut b, "document.save").unwrap();
    let after = store.load().unwrap();
    assert_eq!(
        after.instance(a.root()).unwrap().source(),
        fixture::source(2)
    );
    assert_eq!(after.instance(c.root()), Some(&c));
    assert_eq!(after.instance(a.root()).unwrap().ids(), a.ids());
    assert_eq!(
        after.conductors().collect::<Vec<_>>(),
        before.conductors().collect::<Vec<_>>()
    );
    action(&mut b, "document.undo").unwrap();
    action(&mut b, "document.save").unwrap();
    assert_eq!(store.load().unwrap(), before);
    action(&mut b, "document.redo").unwrap();
    action(&mut b, "document.save").unwrap();
    assert_eq!(store.load().unwrap(), after);
    let mut reopened = DesktopBridge::from_path(&dir.path().join("project.json")).unwrap();
    let r = begin(&mut reopened);
    let p = preview(&mut reopened, &r, edit(&a, 1));
    assert!(p["token"].is_string());
}
#[test]
fn draft_recovery_native_guards_replay_and_matching_invalidations_keep_history() {
    let (_dir, mut b, a, _) = setup(|_, _| {});
    let r = begin(&mut b);
    let key = b.revision_key();
    let revision = snap(&b)["revision"].clone();
    let p = preview(&mut b, &r, edit(&a, 2));
    let foreign = call(
        &mut b,
        json!({"type":"subsystem_adoption","request":{"operation":"draft","review":"foreign","edit":null}}),
    );
    assert!(foreign.is_err());
    assert_eq!(
        serde_json::to_value(b.snapshot()).unwrap()["subsystem_adoption"]["token"],
        p["token"]
    );
    let draft = json!({"root":a.root().to_string(),"target":"unfinished exact value"});
    call(&mut b,json!({"type":"subsystem_adoption","request":{"operation":"draft","review":r["review"],"edit":draft}})).unwrap();
    assert_ne!(b.revision_key(), key);
    let recovered = serde_json::to_value(b.snapshot()).unwrap()["subsystem_adoption"].clone();
    assert_eq!(recovered["draft"], draft);
    assert!(recovered["token"].is_null());
    assert!(commit(&mut b, &p).is_err());
    assert!(action(&mut b, "document.save").is_err());
    assert!(action(&mut b, "project.cable_parts.edit").is_err());
    assert!(
        call(
            &mut b,
            json!({"type":"cable_parts","request":{"operation":"begin","context":{}}})
        )
        .is_err()
    );
    let dir = tempfile::tempdir().unwrap();
    assert!(b.save_as(&dir.path().join("blocked.json")).is_err());
    let invalid = preview(
        &mut b,
        &r,
        json!({"root":a.root().to_string(),"target":fixture::source(2).to_string(),"unknown":true}),
    );
    assert!(invalid["token"].is_null());
    assert!(invalid["error"].is_string());
    let p = preview(&mut b, &r, edit(&a, 2));
    let input = snap(&b)["next_input"]
        .as_str()
        .unwrap()
        .parse::<u64>()
        .unwrap();
    assert!(call(&mut b,json!({"type":"subsystem_adoption","request":{"operation":"commit","token":p["token"],"input":(input-1).to_string()}})).is_err());
    assert_eq!(snap(&b)["revision"], revision);
    cancel(&mut b, &r);
    assert!(
        serde_json::to_value(b.snapshot())
            .unwrap()
            .get("subsystem_adoption")
            .is_none()
    );
}
#[test]
fn local_variants_stay_read_only_and_replaced_reviews_cannot_commit_or_cancel() {
    let (_dir, mut b, a, c) = setup(|p, a| {
        p.detach_instance(a.root()).unwrap();
    });
    let r = begin(&mut b);
    let local = r["occurrences"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == a.root().to_string())
        .unwrap();
    assert_eq!(local["local"], true);
    assert_eq!(local["choices"], json!([]));
    let p = preview(&mut b, &r, edit(&a, 2));
    assert!(p["error"].as_str().unwrap().contains("Local variants"));
    let p = preview(&mut b, &r, edit(&c, 2));
    assert!(p["token"].is_string());
    cancel(&mut b, &r);
    let newer = begin(&mut b);
    assert!(commit(&mut b, &p).is_err());
    let input = snap(&b)["next_input"].clone();
    assert!(call(&mut b,json!({"type":"subsystem_adoption","request":{"operation":"cancel","review":r["review"],"input":input}})).is_err());
    assert_eq!(
        serde_json::to_value(b.snapshot()).unwrap()["subsystem_adoption"]["review"],
        newer["review"]
    );
    cancel(&mut b, &newer);
}
#[test]
fn incompatible_interface_updates_keep_source_diff_but_never_disconnect_external_wires() {
    let dir = tempfile::tempdir().unwrap();
    let mut original = decode_project(include_str!(
        "../../ecad-adapters/tests/fixtures/sensor-module-v3.json"
    ))
    .unwrap();
    let root = SubsystemId::new(10).unwrap();
    let a = fixture::source(1);
    let target = fixture::source(2);
    let before = std::sync::Arc::new(SubsystemRevision::new(a, root, original.clone()).unwrap());
    let exposed = original.ports().next().unwrap().id();
    original.remove_port(exposed).unwrap();
    let after = std::sync::Arc::new(SubsystemRevision::new(target, root, original).unwrap());
    let mut project = Project::new(ProjectId::new(90).unwrap());
    project.insert_definition(before).unwrap();
    project.insert_definition(after).unwrap();
    let mut s = ecad_app::Session::new(project);
    let binding = fixture::place(&mut s, a, "Externally connected");
    let terminal = binding.ids().terminals[&TerminalId::new(201).unwrap()];
    s.execute(
        s.revision(),
        Command::InsertConductor(Conductor::new(
            ConductorId::new(999).unwrap(),
            Some(terminal),
            None,
        )),
    )
    .unwrap();
    let path = dir.path().join("conflict.json");
    JsonFile::new(&path).save(s.project()).unwrap();
    let mut b = DesktopBridge::from_path(&path).unwrap();
    let revision = snap(&b)["revision"].clone();
    let r = begin(&mut b);
    let p = preview(&mut b, &r, edit(&binding, 2));
    assert!(p["token"].is_null());
    assert!(p["error"].is_string());
    assert!(
        p["changes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["kind"] == "Interface" && c["operation"] == "Removed")
    );
    assert_eq!(snap(&b)["revision"], revision);
}
#[test]
fn closed_preview_rejects_equal_content_undo_and_never_requeries_added_identities() {
    let (s, a, _) = fixture::setup();
    let mut project = s.project().clone();
    let wire = ConductorId::new(999).unwrap();
    let mut body = fixture::body(3, false);
    body.insert_conductor(Conductor::new(wire, None, None))
        .unwrap();
    let source = fixture::source(4);
    project
        .insert_definition(std::sync::Arc::new(
            SubsystemRevision::new(source, fixture::root(), body).unwrap(),
        ))
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut d = ecad_app::Document::new(project, JsonFile::new(dir.path().join("p.json")));
    let ids = RandomIds::instance_ids(
        d.session().project().definition(source).unwrap(),
        InstanceLimits::default(),
    )
    .unwrap();
    let p = ecad_app::preview_subsystem_adoption(
        d.session(),
        a.root(),
        source,
        ids,
        InstanceLimits::default(),
    )
    .unwrap();
    let original = d.session().project().clone();
    d.execute(
        d.session().revision(),
        Command::InsertSubsystem(
            Subsystem::new(SubsystemId::new(999).unwrap(), "Temporary", None).unwrap(),
        ),
    )
    .unwrap();
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &original);
    assert!(p.commit(&mut d).is_err());
    let ids = RandomIds::instance_ids(
        d.session().project().definition(source).unwrap(),
        InstanceLimits::default(),
    )
    .unwrap();
    let p = ecad_app::preview_subsystem_adoption(
        d.session(),
        a.root(),
        source,
        ids,
        InstanceLimits::default(),
    )
    .unwrap();
    let expected = p.candidate().instance(a.root()).unwrap().ids().conductors[&wire];
    p.commit(&mut d).unwrap();
    assert_eq!(
        d.session()
            .project()
            .instance(a.root())
            .unwrap()
            .ids()
            .conductors[&wire],
        expected
    );
}
