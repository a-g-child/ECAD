//! Trace projection retains canonical members, repeated sheet appearances and captured authority.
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
fn context(b: &DesktopBridge) -> Value {
    let s = snapshot(b);
    let representation = s["objects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["target"]["kind"] == "route")
        .unwrap();
    json!({"revision":s["revision"],"selection":[representation["target"]],"view":representation["view"],"sheet":s["sheets"][0]["id"],"focus":"tree"})
}
fn action(b: &mut DesktopBridge, id: &str, ctx: &Value) -> Result<Value, ecad_bridge::BridgeError> {
    let input = snapshot(b)["next_input"].clone();
    call(
        b,
        json!({"type":"action","action":id,"context":ctx,"input":input}),
    )
}
fn fixture(duplicate: bool) -> (tempfile::TempDir, DesktopBridge) {
    let directory = tempfile::tempdir().unwrap();
    let mut p = ecad_adapters::decode_project(include_str!(
        "../../ecad-adapters/tests/fixtures/routed-conveyor-v8.json"
    ))
    .unwrap();
    for n in 1..=if duplicate { 2 } else { 1 } {
        p.insert_sheet(
            DrawingSheet {
                id: SheetId::new(n).unwrap(),
                number: format!("S{n}"),
                title: format!("Sheet {n}"),
                kind: SheetKind::Schematic,
                paper: SheetPaper::default(),
                template: None,
                entries: Default::default(),
                folder: String::new(),
                inherited_variant: None,
                placement: Some(SheetViewPlacement {
                    view: ViewId::new(1).unwrap(),
                    paper_origin: DrawingPoint::default(),
                    view_origin: DrawingPoint::default(),
                    numerator: 1,
                    denominator: 1,
                }),
            },
            (n - 1) as usize,
        )
        .unwrap();
    }
    let path = directory.path().join("navigation.json");
    std::fs::write(&path, ecad_adapters::encode_project(&p).unwrap()).unwrap();
    let b = DesktopBridge::from_path(&path).unwrap();
    (directory, b)
}
#[test]
fn trace_uses_physical_members_and_all_sheet_appearances_without_edits() {
    let (_directory, mut b) = fixture(true);
    let ctx = context(&b);
    let before = snapshot(&b);
    let trace = action(&mut b, "reports.trace", &ctx).unwrap()["physical_trace"].clone();
    assert_eq!(trace["revision"], before["revision"]);
    assert_eq!(trace["project_handle"], before["project_handle"]);
    assert_eq!(trace["seed"]["kind"], "conductor");
    assert_eq!(trace["members"].as_array().unwrap().len(), 5);
    for member in trace["members"].as_array().unwrap() {
        assert_eq!(member["locations"].as_array().unwrap().len(), 2);
        assert_ne!(
            member["locations"][0]["sheet"],
            member["locations"][1]["sheet"]
        );
    }
    let anchor = before["objects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["target"]["kind"] == "anchor")
        .unwrap();
    let mut anchor_context = ctx.clone();
    anchor_context["selection"] = json!([anchor["target"]]);
    let from_anchor = action(&mut b, "reports.trace", &anchor_context).unwrap();
    assert_eq!(from_anchor["physical_trace"]["seed"]["kind"], "terminal");
    assert_eq!(from_anchor["physical_trace"]["members"], trace["members"]);
    let after = snapshot(&b);
    for key in ["revision", "dirty", "scene"] {
        assert_eq!(after[key], before[key]);
    }
    assert_eq!(
        after["actions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["id"] == "document.undo")
            .unwrap()["enabled"],
        false
    );
}
#[test]
fn trace_rejects_missing_wrong_ambiguous_and_stale_seeds() {
    let (_directory, mut b) = fixture(false);
    let ctx = context(&b);
    for selection in [
        json!([]),
        json!([{"kind":"device","id":format!("{:032x}",1)}]),
        json!([
            ctx["selection"][0],
            json!({"kind":"conductor","id":format!("{:032x}",2)})
        ]),
        json!([{"kind":"terminal","id":format!("{:032x}",999)}]),
    ] {
        let mut invalid = ctx.clone();
        invalid["selection"] = selection;
        assert!(action(&mut b, "reports.trace", &invalid).is_err());
    }
    let mut physical = ctx.clone();
    physical["selection"] = json!([{"kind":"conductor","id":format!("{:032x}",1)}]);
    call(
        &mut b,
        json!({"type":"edit","context":physical,"property":"wire_number","value":"00042"}),
    )
    .unwrap();
    assert!(action(&mut b, "reports.trace", &ctx).is_err());
    physical["revision"] = snapshot(&b)["revision"].clone();
    let updated = action(&mut b, "reports.trace", &physical).unwrap();
    assert!(
        updated["physical_trace"]["members"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["label"] == "Wire 00042")
    );
}
