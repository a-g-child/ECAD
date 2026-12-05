//! Navigation preserves exact captured identities, sheet ambiguity and document history.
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
fn exact_navigation_is_read_only_and_uses_the_captured_sheet() {
    let (_directory, mut b) = fixture(false);
    let ctx = context(&b);
    let before = snapshot(&b);
    for (id, explorer) in [
        ("selection.find_in_explorer", true),
        ("selection.locate_on_drawing", false),
    ] {
        let reply = action(&mut b, id, &ctx).unwrap();
        assert_eq!(reply["object_navigation"]["target"], ctx["selection"][0]);
        assert_eq!(reply["object_navigation"]["revision"], ctx["revision"]);
        assert_eq!(reply["object_navigation"]["explorer"], explorer);
        assert_eq!(
            reply["object_navigation"]["sheet"],
            if explorer {
                Value::Null
            } else {
                ctx["sheet"].clone()
            }
        );
        let after = snapshot(&b);
        for key in ["revision", "dirty", "scene"] {
            assert_eq!(after[key], before[key], "{key}");
        }
    }
}
#[test]
fn ambiguous_sheets_and_physical_sources_offer_choices_without_guessing() {
    let (_directory, mut b) = fixture(true);
    let mut ctx = context(&b);
    ctx["sheet"] = Value::Null;
    let choices = action(&mut b, "selection.locate_on_drawing", &ctx).unwrap();
    assert_eq!(
        choices["object_locations"]["candidates"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert!(choices["object_navigation"].is_null());
    let second = snapshot(&b)["sheets"][1]["id"].clone();
    ctx["sheet"] = second.clone();
    assert_eq!(
        action(&mut b, "selection.locate_on_drawing", &ctx).unwrap()["object_navigation"]["sheet"],
        second
    );
    let s = snapshot(&b);
    let device = s["objects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["target"]["kind"] == "device")
        .unwrap()["target"]
        .clone();
    ctx["selection"] = json!([device]);
    let choices = action(&mut b, "selection.locate_on_drawing", &ctx).unwrap();
    assert_eq!(
        choices["object_locations"]["context"]["selection"],
        ctx["selection"]
    );
    assert_eq!(
        choices["object_locations"]["candidates"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert!(choices["object_navigation"].is_null());
    assert!(action(&mut b, "selection.find_in_explorer", &ctx).is_ok());
    let label = context(&b)["selection"][0].clone();
    ctx["selection"].as_array_mut().unwrap().push(label);
    assert!(action(&mut b, "selection.find_in_explorer", &ctx).is_err());
}
#[test]
fn stale_and_replayed_navigation_cannot_retarget_or_edit() {
    let (_directory, mut b) = fixture(false);
    let stale = context(&b);
    let input = snapshot(&b)["next_input"].clone();
    let request = json!({"type":"action","action":"selection.find_in_explorer","context":stale,"input":input});
    call(&mut b, request.clone()).unwrap();
    assert!(call(&mut b, request).is_err());
    let current = context(&b);
    call(
        &mut b,
        json!({"type":"edit","context":current,"property":"drawing_colour","value":"#123456"}),
    )
    .unwrap();
    let changed = snapshot(&b);
    assert!(action(&mut b, "selection.locate_on_drawing", &stale).is_err());
    for key in ["revision", "dirty", "scene"] {
        assert_eq!(snapshot(&b)[key], changed[key]);
    }
}
#[test]
fn contextual_availability_returns_registry_reasons_for_physical_targets() {
    let (_directory, mut b) = fixture(false);
    let mut ctx = context(&b);
    let s = snapshot(&b);
    ctx["selection"] = json!([s["objects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["target"]["kind"] == "device")
        .unwrap()["target"]]);
    let reply = call(&mut b, json!({"type":"drawing_actions","context":ctx})).unwrap();
    assert_eq!(reply["drawing_actions"]["selection.find_in_explorer"], true);
    assert_eq!(
        reply["drawing_actions"]["selection.locate_on_drawing"],
        true
    );
    assert!(reply["drawing_action_reasons"]["selection.locate_on_drawing"].is_null());
    ctx["selection"] = json!([s["objects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["target"]["kind"] == "subsystem")
        .unwrap()["target"]]);
    let reply = call(&mut b, json!({"type":"drawing_actions","context":ctx})).unwrap();
    assert_eq!(
        reply["drawing_actions"]["selection.locate_on_drawing"],
        false
    );
    assert_eq!(
        reply["drawing_action_reasons"]["selection.locate_on_drawing"],
        "DrawingRepresentationRequired"
    );
}

#[test]
fn active_tools_block_navigation_without_discarding_the_preview() {
    let (_directory, mut b) = fixture(false);
    let ctx = context(&b);
    let before = snapshot(&b);
    call(&mut b, json!({"type":"begin_annotation","context":ctx})).unwrap();
    assert!(action(&mut b, "selection.find_in_explorer", &ctx).is_err());
    assert!(action(&mut b, "selection.locate_on_drawing", &ctx).is_err());
    action(&mut b, "placement.cancel", &ctx).unwrap();
    for key in ["revision", "dirty", "scene"] {
        assert_eq!(snapshot(&b)[key], before[key]);
    }
}

#[test]
fn representation_links_follow_model_ownership_not_coincident_geometry() {
    let (_directory, b) = fixture(false);
    let s = snapshot(&b);
    let links = s["object_links"].as_array().unwrap();
    let route = links
        .iter()
        .find(|row| row["drawing"]["kind"] == "route")
        .unwrap();
    assert_eq!(route["sources"][0]["kind"], "conductor");
    assert_eq!(route["sources"][1]["kind"], "cable");
    assert_eq!(route["sources"].as_array().unwrap().len(), 2);
    let anchor = links
        .iter()
        .find(|row| row["drawing"]["kind"] == "anchor")
        .unwrap();
    assert_eq!(anchor["sources"][0]["kind"], "terminal");
    assert_eq!(
        anchor["sources"][0]["id"],
        "00000000000000000000000000000065"
    );
    assert_eq!(
        anchor["sources"][1],
        json!({"kind":"device","id":"00000000000000000000000000000001"})
    );
    for link in links {
        assert!(
            s["scene"]
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row["target"] == link["drawing"] && row["view"] == link["view"])
        );
        for source in link["sources"].as_array().unwrap() {
            assert!(
                s["objects"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|row| row["target"] == *source)
            );
        }
    }
}

#[test]
fn pick_request_captures_view_and_revision_without_selection_or_history_changes() {
    let (_directory, mut b) = fixture(false);
    let mut ctx = context(&b);
    ctx["selection"] = json!([]);
    let before = snapshot(&b);
    let reply = action(&mut b, "drawing.selection.other", &ctx).unwrap();
    assert_eq!(
        reply["object_pick"],
        json!({"revision":ctx["revision"],"view":ctx["view"],"sheet":ctx["sheet"]})
    );
    assert!(reply["select"].is_null());
    for key in ["revision", "dirty", "scene", "actions", "object_links"] {
        assert_eq!(snapshot(&b)[key], before[key]);
    }
    ctx["view"] = Value::Null;
    ctx["sheet"] = Value::Null;
    assert!(action(&mut b, "drawing.selection.other", &ctx).is_err());
}

#[test]
fn stale_pick_and_active_tools_cannot_open_a_picker_for_replacement_targets() {
    let (_directory, mut b) = fixture(false);
    let stale = context(&b);
    call(
        &mut b,
        json!({"type":"edit","context":stale,"property":"drawing_colour","value":"#123456"}),
    )
    .unwrap();
    assert!(action(&mut b, "drawing.selection.other", &stale).is_err());
    let ctx = context(&b);
    call(&mut b, json!({"type":"begin_annotation","context":ctx})).unwrap();
    assert!(action(&mut b, "drawing.selection.other", &ctx).is_err());
    action(&mut b, "placement.cancel", &ctx).unwrap();
    assert!(action(&mut b, "drawing.selection.other", &ctx).is_ok());
}

fn choose(
    b: &mut DesktopBridge,
    ctx: &Value,
    row: &Value,
) -> Result<Value, ecad_bridge::BridgeError> {
    let input = snapshot(b)["next_input"].clone();
    call(
        b,
        json!({"type":"locate_representation","context":ctx,"target":row["target"],"sheet":row["sheet"],"input":input}),
    )
}
#[test]
fn physical_source_choices_preserve_exact_target_sheet_and_history() {
    let (_directory, mut b) = fixture(true);
    for (kind, expected) in [
        ("device", 2),
        ("terminal", 2),
        ("conductor", 2),
        ("cable", 2),
    ] {
        let before = snapshot(&b);
        let mut ctx = context(&b);
        let source = before["objects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["target"]["kind"] == kind)
            .unwrap()["target"]
            .clone();
        ctx["selection"] = json!([source]);
        let reply = action(&mut b, "selection.locate_on_drawing", &ctx).unwrap();
        let choices = &reply["object_locations"];
        assert_eq!(choices["context"]["selection"], ctx["selection"]);
        let rows = choices["candidates"].as_array().unwrap();
        assert_eq!(rows.len(), expected);
        if kind == "cable" {
            assert!(
                rows.iter()
                    .all(|row| row["target"]["id"] == "00000000000000000000000000000001")
            );
        }
        assert!(reply["select"].is_null());
        assert!(reply["object_navigation"].is_null());
        let chosen = rows.last().unwrap();
        let located = choose(&mut b, &choices["context"], chosen).unwrap();
        assert_eq!(located["object_navigation"]["target"], chosen["target"]);
        assert_eq!(located["object_navigation"]["sheet"], chosen["sheet"]);
        assert_eq!(located["object_navigation"]["revision"], ctx["revision"]);
        assert!(located["select"].is_null());
        for key in ["revision", "dirty", "scene", "actions"] {
            assert_eq!(snapshot(&b)[key], before[key]);
        }
    }
}
#[test]
fn destination_choices_reject_foreign_targets_sheets_replay_and_stale_sources() {
    let (_directory, mut b) = fixture(true);
    let mut ctx = context(&b);
    let s = snapshot(&b);
    ctx["selection"] = json!([s["objects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["target"]["kind"] == "device")
        .unwrap()["target"]]);
    let reply = action(&mut b, "selection.locate_on_drawing", &ctx).unwrap();
    let captured = &reply["object_locations"]["context"];
    let destination = &reply["object_locations"]["candidates"][0];
    let mut foreign = destination.clone();
    foreign["target"] = s["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["target"]["kind"] == "route")
        .unwrap()["target"]
        .clone();
    assert!(choose(&mut b, captured, &foreign).is_err());
    foreign = destination.clone();
    foreign["sheet"] = json!("00000000000000000000000000000099");
    assert!(choose(&mut b, captured, &foreign).is_err());
    let input = snapshot(&b)["next_input"].clone();
    let request = json!({"type":"locate_representation","context":captured,"target":destination["target"],"sheet":destination["sheet"],"input":input});
    call(&mut b, request.clone()).unwrap();
    assert!(call(&mut b, request).is_err());
    let current = context(&b);
    call(
        &mut b,
        json!({"type":"edit","context":current,"property":"drawing_colour","value":"#123456"}),
    )
    .unwrap();
    assert!(choose(&mut b, captured, destination).is_err());
}
#[test]
fn destination_choices_preserve_active_previews_and_pending_inspector_input() {
    let (_directory, mut b) = fixture(false);
    let mut ctx = context(&b);
    let s = snapshot(&b);
    ctx["selection"] = json!([s["objects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["target"]["kind"] == "device")
        .unwrap()["target"]]);
    let reply = action(&mut b, "selection.locate_on_drawing", &ctx).unwrap();
    let captured = &reply["object_locations"]["context"];
    let destination = &reply["object_locations"]["candidates"][0];
    let drawing_context = context(&b);
    call(
        &mut b,
        json!({"type":"begin_annotation","context":drawing_context}),
    )
    .unwrap();
    assert!(choose(&mut b, captured, destination).is_err());
    action(&mut b, "placement.cancel", &ctx).unwrap();
    let input = snapshot(&b)["next_input"].clone();
    call(
        &mut b,
        json!({"type":"inspector_pending","context":ctx,"pending":true,"input":input}),
    )
    .unwrap();
    assert!(choose(&mut b, captured, destination).is_err());
    assert!(snapshot(&b)["inspector_pending"].is_object());
}

#[test]
fn group_layout_queries_report_captured_whole_selection_eligibility_without_edits() {
    let (_directory, mut b) = fixture(false);
    let before = snapshot(&b);
    let mut ctx = context(&b);
    ctx["focus"] = json!("canvas");
    let anchors: Vec<_> = before["objects"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["target"]["kind"] == "anchor")
        .take(2)
        .map(|row| row["target"].clone())
        .collect();
    ctx["selection"] = json!(anchors);
    let reply = call(&mut b, json!({"type":"drawing_actions","context":ctx})).unwrap();
    for id in [
        "drawing.selection.move",
        "drawing.selection.rotate",
        "drawing.selection.mirror",
    ] {
        assert_eq!(reply["drawing_actions"][id], true);
        assert!(reply["drawing_action_reasons"][id].is_null());
    }
    ctx["selection"]
        .as_array_mut()
        .unwrap()
        .push(context(&b)["selection"][0].clone());
    let reply = call(&mut b, json!({"type":"drawing_actions","context":ctx})).unwrap();
    for id in [
        "drawing.selection.move",
        "drawing.selection.rotate",
        "drawing.selection.mirror",
    ] {
        assert_eq!(reply["drawing_actions"][id], false);
        assert!(
            reply["drawing_action_reasons"][id]
                .as_str()
                .unwrap()
                .starts_with("Layout(")
        );
    }
    for key in ["revision", "dirty", "scene", "next_input"] {
        assert_eq!(snapshot(&b)[key], before[key]);
    }
}
