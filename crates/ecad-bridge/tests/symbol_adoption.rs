//! Explicit update reviews capture exact revisions and preserve wires, offline bodies and history.
use ecad_adapters::{JsonFile, decode_project, encode_symbol_library};
use ecad_app::{Command, RouteCommand, Session, SymbolCommand, new_project};
use ecad_bridge::{DesktopBridge, Request};
use ecad_domain::*;
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::Arc};
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn ctx(b: &DesktopBridge, ids: &[u128]) -> Value {
    let s = snap(b);
    json!({"revision":s["revision"],"selection":ids.iter().map(|n|json!({"kind":"symbol","id":format!("{n:032x}")})).collect::<Vec<_>>(),"view":s["views"][0]["id"],"sheet":s["sheets"][0]["id"],"focus":"canvas"})
}
fn call(b: &mut DesktopBridge, mut r: Value) -> Result<Value, ecad_bridge::BridgeError> {
    if r["type"] == "symbol_adoption" && r["request"]["operation"] == "commit" {
        r["request"]["input"] = snap(b)["next_input"].clone();
    } else if r["type"] == "action" {
        r["input"] = snap(b)["next_input"].clone();
    }
    b.handle(serde_json::from_value::<Request>(r).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(
    b: &mut DesktopBridge,
    id: &str,
    ids: &[u128],
) -> Result<Value, ecad_bridge::BridgeError> {
    let c = ctx(b, ids);
    call(b, json!({"type":"action","action":id,"context":c}))
}
fn reference(n: u128) -> SymbolRef {
    SymbolRef {
        definition: SymbolDefinitionId::new(1).unwrap(),
        revision: SymbolRevisionId::new(n).unwrap(),
    }
}
fn body(n: u128, replace: bool, extra: bool) -> Arc<SymbolRevision> {
    let original = SymbolRevision::generic_two_pin(
        reference(1),
        [SymbolPinId::new(1).unwrap(), SymbolPinId::new(2).unwrap()],
    )
    .unwrap();
    let mut pins = original.pins().cloned().collect::<Vec<_>>();
    if n > 1 {
        for pin in &mut pins {
            pin.position.y += 3000;
            pin.label = format!("R{}", pin.label);
        }
    }
    if replace {
        pins[0].id = SymbolPinId::new(3).unwrap();
    }
    if extra {
        pins.push(SymbolPin {
            id: SymbolPinId::new(4).unwrap(),
            label: "Extra".into(),
            position: DrawingPoint::default(),
        });
    }
    Arc::new(
        SymbolRevision::from_artwork(
            reference(n),
            format!("Body {n}"),
            original.artwork().to_vec(),
            pins,
            BTreeMap::new(),
        )
        .unwrap(),
    )
}
fn setup() -> (tempfile::TempDir, DesktopBridge, SymbolLibrary) {
    let dir = tempfile::tempdir().unwrap();
    let mut session = Session::new(
        new_project(
            ProjectId::new(1).unwrap(),
            SheetId::new(1).unwrap(),
            ViewId::new(1).unwrap(),
        )
        .unwrap(),
    );
    session
        .execute(
            session.revision(),
            SymbolCommand::InsertRevision(body(1, false, false)).into(),
        )
        .unwrap();
    for n in [1, 2] {
        session
            .execute_batch(
                session.revision(),
                vec![
                    Command::InsertDevice(
                        Device::new(
                            DeviceId::new(n).unwrap(),
                            format!("-X{n}"),
                            [1, 2].map(|p| {
                                Terminal::new(TerminalId::new(n * 10 + p).unwrap(), p.to_string())
                                    .unwrap()
                            }),
                        )
                        .unwrap(),
                    ),
                    SymbolCommand::InsertRepresentation(Box::new(SymbolRepresentation {
                        overview_device: None,
                        label_offset: Default::default(),
                        connector: None,
                        id: SymbolRepresentationId::new(n).unwrap(),
                        symbol: reference(1),
                        device: DeviceId::new(n).unwrap(),
                        view: ViewId::new(1).unwrap(),
                        origin: DrawingPoint {
                            x: if n == 1 { 0 } else { 80000 },
                            y: 0,
                        },
                        mirrored: [false; 2],
                        pins: [1, 2]
                            .map(|p| {
                                (
                                    SymbolPinId::new(p).unwrap(),
                                    SymbolTerminal {
                                        terminal: TerminalId::new(n * 10 + p).unwrap(),
                                        anchor: AnchorId::new(n * 10 + p).unwrap(),
                                    },
                                )
                            })
                            .into(),
                        appearance: Appearance::default(),
                        text_appearance: Appearance::default(),
                    }))
                    .into(),
                ],
            )
            .unwrap();
    }
    session
        .execute_batch(
            session.revision(),
            vec![
                Command::InsertConductor(Conductor::new(
                    ConductorId::new(1).unwrap(),
                    Some(TerminalId::new(12).unwrap()),
                    Some(TerminalId::new(21).unwrap()),
                )),
                Command::Route(RouteCommand::Create {
                    id: RouteId::new(1).unwrap(),
                    view: ViewId::new(1).unwrap(),
                    conductor: ConductorId::new(1).unwrap(),
                    anchors: [
                        Some(AnchorId::new(12).unwrap()),
                        Some(AnchorId::new(21).unwrap()),
                    ],
                    points: vec![
                        DrawingPoint { x: 25000, y: 5000 },
                        DrawingPoint { x: 75000, y: 5000 },
                    ],
                    mode: RouteMode::Orthogonal,
                }),
            ],
        )
        .unwrap();
    let file = dir.path().join("project.json");
    session.save(&JsonFile::new(&file)).unwrap();
    let mut library = SymbolLibrary::default();
    for n in 1..=4 {
        library.publish(body(n, n == 3, n == 4)).unwrap();
    }
    library
        .set_recommended(reference(1).definition, Some(reference(2)))
        .unwrap();
    write_library(&dir, &library);
    let mut bridge = DesktopBridge::from_path(&file).unwrap();
    bridge
        .configure_symbol_store(dir.path().join("symbols.json"))
        .unwrap();
    (dir, bridge, library)
}
fn write_library(dir: &tempfile::TempDir, lib: &SymbolLibrary) {
    std::fs::write(
        dir.path().join("symbols.json"),
        encode_symbol_library(lib).unwrap(),
    )
    .unwrap();
}
fn begin(b: &mut DesktopBridge, ids: &[u128]) -> Value {
    let r = action(b, "drawing.symbol.update", ids).unwrap();
    assert_eq!(r["request"], "symbol_revision_review");
    r["symbol_adoption"].clone()
}
fn preview(
    b: &mut DesktopBridge,
    row: &Value,
    n: u128,
    ids: &[u128],
    replace: bool,
) -> Result<Value, ecad_bridge::BridgeError> {
    let target = row["choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| {
            c["body"]["key"]
                .as_str()
                .unwrap()
                .ends_with(&format!("{n:032x}"))
        })
        .unwrap()["body"]["key"]
        .clone();
    let maps=ids.iter().flat_map(|id|[1,2].map(|pin|json!({"symbol":format!("{id:032x}"),"pin":format!("{:032x}",if replace && pin==1 {3} else {pin}),"terminal":format!("{:032x}",id*10+pin)}))).collect::<Vec<_>>();
    call(b,json!({"type":"symbol_adoption","request":{"operation":"preview","review":row["review"],"target":target,"mappings":maps}})).map(|r|r["symbol_adoption"].clone())
}
fn commit(b: &mut DesktopBridge, token: &Value) -> Result<Value, ecad_bridge::BridgeError> {
    call(
        b,
        json!({"type":"symbol_adoption","request":{"operation":"commit","token":token}}),
    )
}
fn model(dir: &tempfile::TempDir) -> Project {
    decode_project(&std::fs::read_to_string(dir.path().join("project.json")).unwrap()).unwrap()
}
#[test]
fn captured_recommendation_group_adoption_exact_undo_and_offline_reopen() {
    let (dir, mut b, mut library) = setup();
    let before = snap(&b);
    let original = model(&dir);
    let row = begin(&mut b, &[1, 2]);
    assert_eq!(row["choices"][0]["number"], "2");
    assert!(b.is_dirty()); // transient review participates in native close protection
    assert!(b.save_as(&dir.path().join("blocked.json")).is_err());
    assert!(action(&mut b, "document.undo", &[]).is_err());
    let proposed = preview(&mut b, &row, 2, &[1, 2], false).unwrap();
    assert_eq!(proposed["routes"], "1");
    assert_eq!(snap(&b)["scene"], before["scene"]);
    assert_eq!(snap(&b)["revision"], before["revision"]);
    // A changed external recommendation and even missing file cannot replace the captured body.
    library
        .set_recommended(reference(1).definition, Some(reference(4)))
        .unwrap();
    write_library(&dir, &library);
    std::fs::remove_file(dir.path().join("symbols.json")).unwrap();
    commit(&mut b, &proposed["token"]).unwrap();
    assert!(commit(&mut b, &proposed["token"]).is_err());
    let after = snap(&b);
    action(&mut b, "document.save", &[]).unwrap();
    assert!(!b.is_dirty());
    let adopted = model(&dir);
    assert!(
        adopted
            .symbol_representations()
            .all(|r| r.symbol == reference(2))
    );
    assert_eq!(adopted.symbol_revisions().len(), 2);
    assert_eq!(
        adopted.conductors().collect::<Vec<_>>(),
        original.conductors().collect::<Vec<_>>()
    );
    let old = original.drawing().route(RouteId::new(1).unwrap()).unwrap();
    let new = adopted.drawing().route(old.id).unwrap();
    assert_eq!(old.anchors, new.anchors);
    assert_eq!(
        new.points,
        old.points
            .iter()
            .map(|p| DrawingPoint {
                x: p.x,
                y: p.y + 3000
            })
            .collect::<Vec<_>>()
    );
    let reopened = DesktopBridge::from_path(&dir.path().join("project.json")).unwrap();
    assert_eq!(snap(&reopened)["scene"], after["scene"]);
    action(&mut b, "document.undo", &[]).unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
    action(&mut b, "document.redo", &[]).unwrap();
    assert_eq!(snap(&b)["scene"], after["scene"]);
    assert!(!b.is_dirty());
}
#[test]
fn incompatible_and_incomplete_previews_invalidate_tokens_cancel_is_transient_and_selection_is_bounded()
 {
    let (dir, mut b, _) = setup();
    let before = snap(&b);
    assert!(action(&mut b, "drawing.symbol.update", &[]).is_err());
    let row = begin(&mut b, &[1]);
    let valid = preview(&mut b, &row, 2, &[1], false).unwrap();
    let error = preview(&mut b, &row, 4, &[1], false).unwrap_err();
    assert!(error.message.contains("3 pins, device has 2 terminals"));
    assert!(commit(&mut b, &valid["token"]).is_err());
    // Missing replacement pin cannot inherit by label/position; it needs an explicit terminal.
    assert!(preview(&mut b, &row, 3, &[1], false).is_err());
    assert!(preview(&mut b, &row, 3, &[1, 2], true).is_err());
    let valid = preview(&mut b, &row, 3, &[1], true).unwrap();
    action(&mut b, "placement.cancel", &[]).unwrap();
    assert!(commit(&mut b, &valid["token"]).is_err());
    assert_eq!(snap(&b)["revision"], before["revision"]);
    assert!(!b.is_dirty());
    let row = begin(&mut b, &[1]);
    let proposal = preview(&mut b, &row, 3, &[1], true).unwrap();
    commit(&mut b, &proposal["token"]).unwrap();
    action(&mut b, "document.save", &[]).unwrap();
    let p = model(&dir);
    let changed = p
        .symbol_representation(SymbolRepresentationId::new(1).unwrap())
        .unwrap();
    assert_eq!(changed.symbol, reference(3));
    assert_eq!(
        changed.pins[&SymbolPinId::new(3).unwrap()].anchor,
        AnchorId::new(11).unwrap()
    );
    assert_eq!(
        p.symbol_representation(SymbolRepresentationId::new(2).unwrap())
            .unwrap()
            .symbol,
        reference(1)
    );
    action(&mut b, "document.undo", &[]).unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
}
#[test]
fn unavailable_library_keeps_bundled_choices_and_rejects_stale_review_and_foreign_terminal() {
    let (dir, mut b, _) = setup();
    std::fs::write(dir.path().join("symbols.json"), "invalid catalogue").unwrap();
    let row = begin(&mut b, &[1]);
    assert!(
        row["message"]
            .as_str()
            .unwrap()
            .contains("Library unavailable")
    );
    assert_eq!(row["choices"].as_array().unwrap().len(), 1);
    let valid = preview(&mut b, &row, 1, &[1], false).unwrap();
    let bad = json!({"type":"symbol_adoption","request":{"operation":"preview","review":row["review"],"target":row["choices"][0]["body"]["key"],"mappings":[{"symbol":format!("{:032x}",1),"pin":format!("{:032x}",1),"terminal":format!("{:032x}",21)}]}});
    assert!(call(&mut b, bad).is_err());
    assert!(commit(&mut b, &valid["token"]).is_err());
    action(&mut b, "placement.cancel", &[]).unwrap();
    let new = begin(&mut b, &[1]);
    assert_ne!(row["review"], new["review"]);
    assert!(preview(&mut b, &row, 1, &[1], false).is_err());
    action(&mut b, "placement.cancel", &[]).unwrap();
}

#[test]
fn symbol_mirror_preview_matches_commit_and_preserves_orientation_through_adoption() {
    let (dir, mut b, _) = setup();
    let before = snap(&b);
    let context = ctx(&b, &[1, 2]);
    let row = call(
        &mut b,
        json!({"type":"begin_transform","kind":"mirror","context":context,
        "reference":{"kind":"symbol","id":format!("{:032x}",1)}}),
    )
    .unwrap()["transform"]
        .clone();
    assert_eq!(row["valid"], true);
    assert_eq!(snap(&b), before);
    let input = snap(&b)["next_input"].clone();
    let committed = call(
        &mut b,
        json!({"type":"commit_transform","token":row["token"],"input":input}),
    )
    .unwrap();
    for object in row["scene"].as_array().unwrap() {
        assert!(
            committed["snapshot"]["scene"]
                .as_array()
                .unwrap()
                .contains(object),
            "preview differs: {object}"
        );
    }
    let mirrored = snap(&b);
    let pin = mirrored["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["target"]["kind"] == "anchor" && r["target"]["id"] == format!("{:032x}", 11))
        .unwrap();
    assert_eq!(pin["points"], json!([[5.0, 5.0]]));
    assert_eq!(pin["symbol_pin"]["facing"], "left");
    assert_eq!(pin["symbol_pin"]["position"], json!(["5000", "5000"]));
    action(&mut b, "document.undo", &[1, 2]).unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
    action(&mut b, "document.redo", &[1, 2]).unwrap();
    assert_eq!(snap(&b)["scene"], mirrored["scene"]);
    let review = begin(&mut b, &[1, 2]);
    let proposed = preview(&mut b, &review, 2, &[1, 2], false).unwrap();
    commit(&mut b, &proposed["token"]).unwrap();
    action(&mut b, "document.save", &[1, 2]).unwrap();
    for value in model(&dir).symbol_representations() {
        assert_eq!(value.mirrored, [true, false]);
        assert_eq!(value.symbol, reference(2));
    }
    let loaded = DesktopBridge::from_path(&dir.path().join("project.json")).unwrap();
    assert_eq!(snap(&loaded)["scene"], snap(&b)["scene"]);
}

#[test]
fn complete_assembly_move_accepts_the_selected_wire_as_the_grab_reference() {
    let (_dir, mut b, _) = setup();
    let before = snap(&b);
    let mut context = ctx(&b, &[1, 2]);
    context["selection"] = before["scene"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| {
            matches!(
                r["target"]["kind"].as_str(),
                Some("symbol" | "anchor" | "route")
            )
        })
        .map(|r| r["target"].clone())
        .collect::<Vec<_>>()
        .into();
    let requested = call(
        &mut b,
        json!({"type":"action","action":"drawing.selection.move","context":context}),
    )
    .unwrap();
    assert_eq!(requested["request"], "move");
    let reference = json!({"kind":"route","id":format!("{:032x}",1)});
    let initial = call(
        &mut b,
        json!({"type":"begin_move","context":context,"reference":reference}),
    )
    .unwrap()["movement"]
        .clone();
    let preview = call(
        &mut b,
        json!({"type":"preview_move","session":initial["session"],"x":"35000","y":"12000",
        "exact":true,"suppressed":false,"candidate":null,"tolerance_um":0}),
    )
    .unwrap()["movement"]
        .clone();
    let input = snap(&b)["next_input"].clone();
    let committed = call(
        &mut b,
        json!({"type":"commit_move","token":preview["token"],"input":input}),
    )
    .unwrap();
    for row in preview["scene"].as_array().unwrap() {
        assert!(
            committed["snapshot"]["scene"]
                .as_array()
                .unwrap()
                .contains(row)
        );
    }
    let route = committed["snapshot"]["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["target"] == reference)
        .unwrap();
    assert_eq!(route["points"], json!([[35.0, 12.0], [85.0, 12.0]]));
    action(&mut b, "document.undo", &[1, 2]).unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
}
