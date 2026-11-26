//! Diagnostic targets retain actual membership and revision when opening electrical review tools.
use ecad_adapters::*;
use ecad_app::ProjectStore;
use ecad_bridge::{DesktopBridge, Request};
use ecad_domain::*;
use serde_json::{Value, json};
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn ctx(b: &DesktopBridge, target: Value) -> Value {
    json!({"revision":snap(b)["revision"],"view":null,"sheet":null,"selection":target.as_array().cloned().unwrap_or_default(),"focus":"workspace"})
}
fn call(b: &mut DesktopBridge, v: Value) -> Result<Value, ecad_bridge::BridgeError> {
    b.handle(serde_json::from_value::<Request>(v).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(
    b: &mut DesktopBridge,
    name: &str,
    context: Value,
) -> Result<Value, ecad_bridge::BridgeError> {
    let request =
        json!({"type":"action","action":name,"context":context,"input":snap(b)["next_input"]});
    call(b, request)
}
fn fixture() -> (tempfile::TempDir, DesktopBridge) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("p.json");
    let mut p = Project::new(ProjectId::new(1).unwrap());
    for id in 1..=2 {
        p.insert_device(
            Device::new(
                DeviceId::new(id).unwrap(),
                format!("-X{id}"),
                [Terminal::new(TerminalId::new(id).unwrap(), "1").unwrap()],
            )
            .unwrap(),
        )
        .unwrap();
    }
    p.insert_conductor(Conductor::new(ConductorId::new(1).unwrap(), None, None))
        .unwrap();
    p.insert_conductor(Conductor::new(
        ConductorId::new(2).unwrap(),
        Some(TerminalId::new(1).unwrap()),
        None,
    ))
    .unwrap();
    for (id, cores) in [(10, vec![ConductorId::new(1).unwrap()]), (20, vec![])] {
        p.insert_cable(
            Cable::new(
                CableId::new(id).unwrap(),
                format!("-C{id}"),
                CableEndpoint::Device(DeviceId::new(1).unwrap()),
                CableEndpoint::Device(DeviceId::new(2).unwrap()),
                cores,
            )
            .unwrap(),
        )
        .unwrap();
    }
    for id in 1..=2 {
        let view = ViewId::new(id).unwrap();
        p.insert_drawing_view(DrawingView {
            id: view,
            name: format!("Unplaced {id}"),
            overrides: Default::default(),
        })
        .unwrap();
        p.insert_drawing_route(DrawingRoute {
            id: RouteId::new(id).unwrap(),
            view,
            conductor: ConductorId::new(1).unwrap(),
            anchors: [None, None],
            points: vec![DrawingPoint { x: 0, y: 0 }, DrawingPoint { x: 10000, y: 0 }],
            mode: RouteMode::Orthogonal,
            appearance: Default::default(),
        })
        .unwrap();
    }
    JsonFile::new(&path).save(&p).unwrap();
    (dir, DesktopBridge::from_path(&path).unwrap())
}
#[test]
fn counts_end_metadata_and_cable_context_open_the_exact_unplaced_reviews_without_edits() {
    let (_dir, mut b) = fixture();
    let before = snap(&b);
    let context = ctx(&b, json!([]));
    let diagnostics =
        action(&mut b, "reports.diagnostics", context).unwrap()["diagnostics"].clone();
    assert_eq!(
        diagnostics["counts"],
        json!({"unconnected_terminals":"1","free_ends":"3","unterminated_conductors":"1","empty_cables":"1"})
    );
    let spare = diagnostics["drafts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["kind"] == "unterminated_conductor")
        .unwrap();
    assert_eq!(spare["free_ends"], json!(["A", "B"]));
    assert_eq!(spare["cable"]["kind"], "cable");
    assert!(spare["locations"].as_array().unwrap().is_empty());
    assert_eq!(snap(&b)["revision"], before["revision"]);
    assert!(!b.is_dirty());
    let context = ctx(&b, json!([spare["target"]]));
    let review =
        action(&mut b, "drawing.conductor.termination", context).unwrap()["termination"].clone();
    assert_eq!(review["routes"].as_array().unwrap().len(), 2);
    assert_eq!(review["endpoints"], json!([null, null]));
    let input = snap(&b)["next_input"].clone();
    call(&mut b,json!({"type":"termination","request":{"operation":"cancel","review":review["review"],"input":input}})).unwrap();
    for target in [
        spare["target"].clone(),
        json!({"kind":"cable","id":CableId::new(20).unwrap().to_string()}),
    ] {
        let context = ctx(&b, json!([target]));
        let review = action(&mut b, "project.cables.edit", context).unwrap()["cables"].clone();
        let expected = if target["kind"] == "conductor" {
            10
        } else {
            20
        };
        assert_eq!(
            review["selected_id"],
            CableId::new(expected).unwrap().to_string()
        );
        let input = snap(&b)["next_input"].clone();
        call(&mut b,json!({"type":"cables","request":{"operation":"cancel","review":review["review"],"input":input}})).unwrap();
    }
    assert_eq!(snap(&b)["revision"], before["revision"]);
    assert_eq!(snap(&b)["scene"], before["scene"]);
    assert!(!b.is_dirty());
}
#[test]
fn edits_undo_and_reopen_reject_captured_diagnostic_revision_even_for_identical_targets() {
    let (dir, mut b) = fixture();
    let mut captured = ctx(
        &b,
        json!([{"kind":"cable","id":CableId::new(20).unwrap().to_string()}]),
    );
    let review = action(&mut b, "project.cables.edit", captured.clone()).unwrap()["cables"].clone();
    let input = snap(&b)["next_input"].clone();
    let preview=call(&mut b,json!({"type":"cables","request":{"operation":"preview","review":review["review"],"edit":{"kind":"remove","id":CableId::new(20).unwrap().to_string()}}})).unwrap()["cables"].clone();
    call(&mut b,json!({"type":"cables","request":{"operation":"commit","token":preview["token"],"input":input}})).unwrap();
    assert_eq!(
        action(&mut b, "project.cables.edit", captured.clone())
            .unwrap_err()
            .code,
        "stale"
    );
    let context = ctx(&b, json!([]));
    action(&mut b, "document.undo", context).unwrap();
    assert_eq!(
        action(&mut b, "project.cables.edit", captured.clone())
            .unwrap_err()
            .code,
        "stale"
    );
    assert!(!b.is_dirty());
    captured["revision"] = snap(&b)["revision"].clone();
    b.open(&dir.path().join("p.json")).unwrap();
    assert_eq!(
        action(&mut b, "project.cables.edit", captured)
            .unwrap_err()
            .code,
        "stale"
    );
    assert!(!b.is_dirty());
}
