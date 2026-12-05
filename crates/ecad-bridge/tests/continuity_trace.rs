//! Typed continuity projection retains real navigation targets without inventing wire identities.
use ecad_bridge::{DesktopBridge, Request};
use ecad_domain::*;
use serde_json::{Value, json};
fn t(n: u128) -> TerminalId {
    TerminalId::new(n).unwrap()
}
fn c(n: u128) -> ConductorId {
    ConductorId::new(n).unwrap()
}
fn project() -> Project {
    let mut p = Project::new(ProjectId::new(1).unwrap());
    let device = DeviceId::new(1).unwrap();
    p.insert_device(
        Device::new(
            device,
            "X",
            (1..=6).map(|n| Terminal::new(t(n), n.to_string()).unwrap()),
        )
        .unwrap()
        .with_internal_links([
            InternalLink::new(InternalLinkId::new(1).unwrap(), [t(1), t(2)]).unwrap(),
        ])
        .unwrap(),
    )
    .unwrap();
    p.insert_terminal_bridge(
        TerminalBridge::new(TerminalBridgeId::new(1).unwrap(), None, [t(2), t(3)]).unwrap(),
    )
    .unwrap();
    p.insert_conductor(Conductor::new(c(1), None, None))
        .unwrap();
    p.insert_conductor(Conductor::new(c(2), Some(t(5)), Some(t(6))))
        .unwrap();
    let structure = CableStructure::new(
        [],
        [CableShield::new(ShieldId::new(1).unwrap(), [c(1)]).unwrap()],
        [
            ScreenBond::new(
                ScreenBondId::new(1).unwrap(),
                ShieldId::new(1).unwrap(),
                End::A,
                t(3),
            ),
            ScreenBond::new(
                ScreenBondId::new(2).unwrap(),
                ShieldId::new(1).unwrap(),
                End::B,
                t(5),
            ),
        ],
    )
    .unwrap();
    p.insert_cable(
        Cable::new(
            CableId::new(1).unwrap(),
            "W",
            CableEndpoint::Device(device),
            CableEndpoint::Device(device),
            [c(1)],
        )
        .unwrap()
        .with_structure(structure)
        .unwrap(),
    )
    .unwrap();
    p
}

fn snapshot(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn call(b: &mut DesktopBridge, q: Value) -> Result<Value, ecad_bridge::BridgeError> {
    b.handle(serde_json::from_value::<Request>(q).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(b: &mut DesktopBridge, id: &str, ctx: &Value) -> Result<Value, ecad_bridge::BridgeError> {
    let input = snapshot(b)["next_input"].clone();
    call(
        b,
        json!({"type":"action","action":id,"context":ctx,"input":input}),
    )
}
fn fixture() -> (tempfile::TempDir, DesktopBridge, Value) {
    let directory = tempfile::tempdir().unwrap();
    let mut p = project();
    let view = ViewId::new(1).unwrap();
    p.insert_drawing_view(DrawingView {
        id: view,
        name: "Trace".into(),
        overrides: Default::default(),
    })
    .unwrap();
    for n in 1..=6 {
        p.insert_terminal_anchor(TerminalAnchor {
            label_offset: Default::default(),
            id: AnchorId::new(n).unwrap(),
            view,
            terminal: t(n),
            position: DrawingPoint {
                x: 10000 * n as i64,
                y: 0,
            },
        })
        .unwrap();
    }
    for n in 1..=2 {
        p.insert_sheet(
            DrawingSheet {
                id: SheetId::new(n).unwrap(),
                number: format!("S{n}"),
                title: "Trace".into(),
                kind: SheetKind::Schematic,
                paper: Default::default(),
                template: None,
                entries: Default::default(),
                folder: String::new(),
                inherited_variant: None,
                placement: Some(SheetViewPlacement {
                    view,
                    paper_origin: Default::default(),
                    view_origin: Default::default(),
                    numerator: 1,
                    denominator: 1,
                }),
            },
            (n - 1) as usize,
        )
        .unwrap();
    }
    let path = directory.path().join("trace.json");
    std::fs::write(&path, ecad_adapters::encode_project(&p).unwrap()).unwrap();
    let b = DesktopBridge::from_path(&path).unwrap();
    let ctx = json!({"revision":snapshot(&b)["revision"],"selection":[{"kind":"anchor","id":AnchorId::new(1).unwrap().to_string()}],"view":view.to_string(),"sheet":SheetId::new(1).unwrap().to_string(),"focus":"workspace"});
    (directory, b, ctx)
}
#[test]
fn non_wire_relations_have_scoped_keys_and_only_actual_participant_targets() {
    let (_directory, mut b, ctx) = fixture();
    let before = snapshot(&b);
    let trace = action(&mut b, "reports.continuity", &ctx).unwrap()["physical_trace"].clone();
    assert_eq!(trace["mode"], "continuity");
    assert_eq!(
        trace["seed"],
        json!({"kind":"terminal","id":t(1).to_string()})
    );
    assert_eq!(trace["project_handle"], before["project_handle"]);
    assert_eq!(trace["revision"], before["revision"]);
    assert_eq!(trace["members"].as_array().unwrap().len(), 6);
    assert_eq!(trace["relations"].as_array().unwrap().len(), 6);
    for (kind, count) in [
        ("internal_link", 1),
        ("terminal_bridge", 1),
        ("screen_port", 2),
        ("screen_bond", 2),
    ] {
        assert_eq!(
            trace["relations"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|r| r["kind"] == kind)
                .count(),
            count
        );
    }
    for relation in trace["relations"].as_array().unwrap() {
        assert!(relation.get("target").is_none());
        for participant in relation["participants"].as_array().unwrap() {
            let kind = participant["target"]["kind"].as_str().unwrap();
            assert!(["terminal", "cable"].contains(&kind));
            if kind == "terminal" {
                assert_eq!(participant["locations"].as_array().unwrap().len(), 2);
            }
        }
    }
    let physical = action(&mut b, "reports.trace", &ctx).unwrap();
    assert_eq!(
        physical["physical_trace"]["members"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert!(
        physical["physical_trace"]["relations"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    for key in ["revision", "dirty", "scene"] {
        assert_eq!(snapshot(&b)[key], before[key]);
    }
    let mut spare = ctx.clone();
    spare["selection"] = json!([{"kind":"conductor","id":c(1).to_string()}]);
    let trace = action(&mut b, "reports.continuity", &spare).unwrap();
    assert_eq!(
        trace["physical_trace"]["members"].as_array().unwrap().len(),
        1
    );
    assert!(
        trace["physical_trace"]["relations"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}
#[test]
fn continuity_rejects_stale_replay_wrong_targets_and_protected_drafts() {
    let (_directory, mut b, ctx) = fixture();
    let input = snapshot(&b)["next_input"].clone();
    let query = json!({"type":"action","action":"reports.continuity","context":ctx,"input":input});
    call(&mut b, query.clone()).unwrap();
    assert!(call(&mut b, query).is_err());
    for target in [
        json!({"kind":"device","id":DeviceId::new(1).unwrap().to_string()}),
        json!({"kind":"terminal","id":t(99).to_string()}),
    ] {
        let mut wrong = ctx.clone();
        wrong["selection"] = json!([target]);
        assert!(action(&mut b, "reports.continuity", &wrong).is_err());
    }
    let mut wire = ctx.clone();
    wire["selection"] = json!([{"kind":"conductor","id":c(2).to_string()}]);
    call(
        &mut b,
        json!({"type":"edit","context":wire,"property":"wire_number","value":"0007"}),
    )
    .unwrap();
    assert!(action(&mut b, "reports.continuity", &ctx).is_err());
    let mut current = ctx.clone();
    current["revision"] = snapshot(&b)["revision"].clone();
    let input = snapshot(&b)["next_input"].clone();
    call(
        &mut b,
        json!({"type":"inspector_pending","context":current,"pending":true,"input":input}),
    )
    .unwrap();
    assert!(action(&mut b, "reports.continuity", &current).is_err());
    assert!(snapshot(&b)["inspector_pending"].is_object());
}
