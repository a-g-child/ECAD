//! Captured electrical reviews protect all views, lifecycle, proposal freshness and monotonic input.
use ecad_adapters::*;
use ecad_app::ProjectStore;
use ecad_bridge::{DesktopBridge, Request};
use ecad_domain::*;
use serde_json::{Value, json};
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn ctx(b: &DesktopBridge, conductor: ConductorId) -> Value {
    json!({"revision":snap(b)["revision"],"view":null,"sheet":null,"selection":[{"kind":"conductor","id":conductor.to_string()}],"focus":"workspace"})
}
fn call(b: &mut DesktopBridge, request: Value) -> Result<Value, ecad_bridge::BridgeError> {
    b.handle(serde_json::from_value::<Request>(request).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn op(b: &mut DesktopBridge, mut request: Value) -> Result<Value, ecad_bridge::BridgeError> {
    if matches!(request["operation"].as_str(), Some("commit" | "cancel")) {
        request["input"] = snap(b)["next_input"].clone();
    }
    call(b, json!({"type":"termination","request":request}))
}
fn setup() -> (tempfile::TempDir, DesktopBridge, ConductorId) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("project.json");
    let mut b = DesktopBridge::demo().unwrap();
    b.save_as(&path).unwrap();
    let store = JsonFile::new(&path);
    let mut p = store.load().unwrap();
    let original = p.drawing().routes().next().unwrap().clone();
    let view = ViewId::new(99001).unwrap();
    p.insert_drawing_view(DrawingView {
        id: view,
        name: "Hidden second view".into(),
        overrides: Default::default(),
    })
    .unwrap();
    let mut route = original.clone();
    route.id = RouteId::new(99001).unwrap();
    route.view = view;
    for (index, end) in [End::A, End::B].into_iter().enumerate() {
        if let Some(terminal) = p.conductor(original.conductor).unwrap().endpoint(end) {
            let id = AnchorId::new(99001 + index as u128).unwrap();
            let position = if index == 0 {
                route.points[0]
            } else {
                *route.points.last().unwrap()
            };
            p.insert_terminal_anchor(TerminalAnchor {
                label_offset: Default::default(),
                id,
                view,
                terminal,
                position,
            })
            .unwrap();
            route.anchors[index] = Some(id);
        }
    }
    p.insert_drawing_route(route).unwrap();
    store.save(&p).unwrap();
    b.open(&path).unwrap();
    (dir, b, original.conductor)
}
fn begin(b: &mut DesktopBridge, c: ConductorId) -> Value {
    let request = json!({"type":"action","action":"drawing.conductor.termination","context":ctx(b,c),"input":snap(b)["next_input"]});
    call(b, request).unwrap()["termination"].clone()
}
fn free(row: &Value) -> Value {
    Value::Array(
        row["routes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| json!({"route":r["id"],"disposition":"free","anchor":null}))
            .collect(),
    )
}
#[test]
fn disconnect_and_reconnect_cover_hidden_views_with_exact_undo_and_offline_reopening() {
    let (dir, mut b, c) = setup();
    let before = snap(&b);
    let lifecycle = b.revision_key();
    let row = begin(&mut b, c);
    assert_eq!(row["routes"].as_array().unwrap().len(), 2);
    assert!(
        row["routes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["sheets"].as_array().unwrap().is_empty())
    );
    assert!(b.is_dirty());
    assert_ne!(b.revision_key(), lifecycle);
    assert!(b.save_as(&dir.path().join("other.json")).is_err());
    assert!(b.open(&dir.path().join("project.json")).is_err());
    let context = ctx(&b, c);
    assert!(call(&mut b, json!({"type":"new_sheet","context":context})).is_err());
    let preview=op(&mut b,json!({"operation":"preview","review":row["review"],"end":"A","terminal":null,"routes":free(&row)})).unwrap()["termination"].clone();
    assert!(
        preview["routes"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["before"]["points"] == r["after"]["points"])
    );
    op(
        &mut b,
        json!({"operation":"commit","token":preview["token"]}),
    )
    .unwrap();
    let after = snap(&b);
    assert_ne!(after["revision"], before["revision"]);
    let request = json!({"type":"action","action":"document.undo","context":ctx(&b,c),"input":snap(&b)["next_input"]});
    call(&mut b, request).unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
    let request = json!({"type":"action","action":"document.redo","context":ctx(&b,c),"input":snap(&b)["next_input"]});
    call(&mut b, request).unwrap();
    assert_eq!(snap(&b)["scene"], after["scene"]);
    let row2 = begin(&mut b, c);
    let mappings = Value::Array(
        row["routes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| json!({"route":r["id"],"disposition":"anchor","anchor":r["anchors"][0]}))
            .collect(),
    );
    let preview=op(&mut b,json!({"operation":"preview","review":row2["review"],"end":"A","terminal":row["endpoints"][0],"routes":mappings})).unwrap()["termination"].clone();
    op(
        &mut b,
        json!({"operation":"commit","token":preview["token"]}),
    )
    .unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
    let request = json!({"type":"action","action":"document.save","context":ctx(&b,c),"input":snap(&b)["next_input"]});
    call(&mut b, request).unwrap();
    let reopened = DesktopBridge::from_path(&dir.path().join("project.json")).unwrap();
    assert_eq!(snap(&reopened)["scene"], before["scene"]);
}
#[test]
fn incomplete_duplicate_failed_and_replaced_reviews_cannot_commit_old_tokens() {
    let (_dir, mut b, c) = setup();
    let before = snap(&b);
    let row = begin(&mut b, c);
    let valid=op(&mut b,json!({"operation":"preview","review":row["review"],"end":"B","terminal":null,"routes":free(&row)})).unwrap()["termination"].clone();
    assert!(op(&mut b,json!({"operation":"preview","review":row["review"],"end":"B","terminal":null,"routes":[]})).is_err());
    assert!(op(&mut b, json!({"operation":"commit","token":valid["token"]})).is_err());
    let mut maps = free(&row).as_array().unwrap().clone();
    maps.push(maps[0].clone());
    assert!(op(&mut b,json!({"operation":"preview","review":row["review"],"end":"B","terminal":null,"routes":maps})).is_err());
    op(&mut b, json!({"operation":"cancel","review":row["review"]})).unwrap();
    assert_eq!(snap(&b)["revision"], before["revision"]);
    assert_eq!(snap(&b)["scene"], before["scene"]);
    assert!(!b.is_dirty());
    let new = begin(&mut b, c);
    assert!(op(&mut b, json!({"operation":"cancel","review":row["review"]})).is_err());
    assert!(b.is_dirty());
    op(&mut b, json!({"operation":"cancel","review":new["review"]})).unwrap();
}

#[test]
fn removing_all_routes_falls_back_to_the_real_conductor_and_undo_restores_views() {
    let (_dir, mut b, c) = setup();
    let before = snap(&b);
    let target = before["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["target"]["kind"] == "route")
        .unwrap()["target"]
        .clone();
    let mut context = ctx(&b, c);
    context["selection"] = json!([target]);
    let request = json!({"type":"action","action":"drawing.conductor.termination","context":context,"input":snap(&b)["next_input"]});
    let row = call(&mut b, request).unwrap()["termination"].clone();
    let mappings = Value::Array(
        row["routes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| json!({"route":r["id"],"disposition":"remove","anchor":null}))
            .collect(),
    );
    let preview=op(&mut b,json!({"operation":"preview","review":row["review"],"end":"A","terminal":null,"routes":mappings})).unwrap()["termination"].clone();
    let reply = op(
        &mut b,
        json!({"operation":"commit","token":preview["token"]}),
    )
    .unwrap();
    assert_eq!(
        reply["select"],
        json!([{"kind":"conductor","id":c.to_string()}])
    );
    let request = json!({"type":"action","action":"document.undo","context":ctx(&b,c),"input":snap(&b)["next_input"]});
    call(&mut b, request).unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
}
