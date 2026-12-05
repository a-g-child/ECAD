//! Live caption offsets remain attached, view-local and exactly undoable without electrical edits.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
#[path = "connectors/fixtures.rs"]
mod fixtures;
#[path = "symbols/support.rs"]
#[allow(dead_code)]
mod support;
use fixtures::*;
fn doc() -> (tempfile::TempDir, Document<JsonFile>) {
    let dir = tempfile::tempdir().unwrap();
    let mut d = Document::new(fixture(), JsonFile::new(dir.path().join("labels.json")));
    create(&mut d, true);
    (dir, d)
}
fn move_label(d: &mut Document<JsonFile>, owner: ObjectLabelOwner, delta: DrawingPoint) {
    let point = d
        .session()
        .project()
        .object_label_position(owner)
        .unwrap()
        .translated(delta)
        .unwrap();
    let preview = preview_move(
        d.session(),
        [ObjectRef::ObjectLabel(owner)],
        ObjectRef::ObjectLabel(owner),
        MovePlacement::Exact(point),
    )
    .unwrap();
    d.apply_layout_preview(preview.into_layout()).unwrap();
}
#[test]
fn labels_move_independently_keep_live_text_and_roundtrip_exact_offsets_and_history() {
    let (dir, mut d) = doc();
    let p = d.session().project();
    let pin = p
        .symbol_representation(sid(11))
        .unwrap()
        .pins
        .values()
        .next()
        .unwrap()
        .anchor;
    let owners = [
        ObjectLabelOwner::Symbol(sid(1)),
        ObjectLabelOwner::Anchor(pin),
        ObjectLabelOwner::Cable {
            view: view(1),
            cable: cable(),
        },
    ];
    let before = p.clone();
    let origins = owners.map(|o| p.object_label_position(o).unwrap());
    for owner in owners {
        move_label(&mut d, owner, DrawingPoint { x: 7000, y: 11000 });
    }
    let after = d.session().project().clone();
    for (owner, origin) in owners.into_iter().zip(origins) {
        assert_eq!(
            after.object_label_position(owner).unwrap(),
            origin
                .translated(DrawingPoint { x: 7000, y: 11000 })
                .unwrap()
        );
    }
    assert_eq!(
        after.symbol_representation(sid(1)).unwrap().origin,
        before.symbol_representation(sid(1)).unwrap().origin
    );
    assert_eq!(
        after.symbol_representation(sid(1)).unwrap().pins,
        before.symbol_representation(sid(1)).unwrap().pins
    );
    assert_eq!(
        after.drawing().terminal_anchor(pin).unwrap().position,
        before.drawing().terminal_anchor(pin).unwrap().position
    );
    assert_eq!(
        after.symbol_cable_link(view(1), cable()).unwrap().points,
        before.symbol_cable_link(view(1), cable()).unwrap().points
    );
    assert_eq!(
        after.cables().cloned().collect::<Vec<_>>(),
        before.cables().cloned().collect::<Vec<_>>()
    );
    assert_eq!(
        after.conductors().cloned().collect::<Vec<_>>(),
        before.conductors().cloned().collect::<Vec<_>>()
    );
    assert!(
        drawing_delete_plan(
            &after,
            view(1),
            &BTreeSet::from([ObjectRef::ObjectLabel(owners[0])])
        )
        .is_err()
    );
    let text = after.object_label_text(owners[0]).unwrap();
    assert!(
        property_edit_plan(
            &after,
            [ObjectRef::ObjectLabel(owners[0])],
            BTreeMap::from([(PropertyId::DrawingText, PropertyValue::Text(text))])
        )
        .unwrap()
        .commands
        .is_empty()
    );
    assert!(
        property_edit_plan(
            &after,
            [ObjectRef::ObjectLabel(owners[0])],
            BTreeMap::from([(
                PropertyId::DrawingText,
                PropertyValue::Text("Detached text".into())
            )])
        )
        .is_err()
    );
    let encoded = encode_project(&after).unwrap();
    let mut json: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    assert_eq!(json["schema_version"], 40);
    assert_eq!(decode_project(&encoded).unwrap(), after);
    json["schema_version"] = 39.into();
    assert!(decode_project(&json.to_string()).is_err());
    let path = dir.path().join("saved.json");
    d.save_as(JsonFile::new(path.clone())).unwrap();
    assert_eq!(JsonFile::new(path).load().unwrap(), after);
    for _ in owners {
        d.undo(d.session().revision()).unwrap();
    }
    assert_eq!(d.session().project(), &before);
    for _ in owners {
        d.redo(d.session().revision()).unwrap();
    }
    assert_eq!(d.session().project(), &after);
    let device = after.symbol_representation(sid(1)).unwrap().device;
    d.execute(
        d.session().revision(),
        Command::SetProperty {
            target: ObjectRef::Device(device),
            property: PropertyId::Designation,
            value: PropertyValue::Text("-RENAMED".into()),
        },
    )
    .unwrap();
    assert_eq!(
        d.session().project().object_label_text(owners[0]).unwrap(),
        "-RENAMED"
    );
    assert!(
        d.session()
            .project()
            .object_label_text(owners[1])
            .unwrap()
            .len()
            > 0
    );
    assert_eq!(
        d.session()
            .project()
            .object_label_position(owners[0])
            .unwrap(),
        after.object_label_position(owners[0]).unwrap()
    );
}
#[test]
fn selecting_owner_and_caption_moves_once_and_custom_pin_offsets_follow_symbol_moves() {
    let (_dir, mut d) = doc();
    let owner = ObjectLabelOwner::Symbol(sid(1));
    move_label(&mut d, owner, DrawingPoint { x: 9000, y: 3000 });
    let before = d.session().project().clone();
    let point = before.object_label_position(owner).unwrap();
    let preview = preview_move(
        d.session(),
        [ObjectRef::Symbol(sid(1)), ObjectRef::ObjectLabel(owner)],
        ObjectRef::ObjectLabel(owner),
        MovePlacement::Exact(
            point
                .translated(DrawingPoint { x: 10000, y: 20000 })
                .unwrap(),
        ),
    )
    .unwrap();
    d.apply_layout_preview(preview.into_layout()).unwrap();
    assert_eq!(
        d.session().project().object_label_position(owner).unwrap(),
        point
            .translated(DrawingPoint { x: 10000, y: 20000 })
            .unwrap()
    );
    assert_eq!(
        d.session().project().object_label_offset(owner).unwrap(),
        before.object_label_offset(owner).unwrap()
    );
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &before);
    let pin = before
        .symbol_representation(sid(11))
        .unwrap()
        .pins
        .values()
        .next()
        .unwrap()
        .anchor;
    let caption = ObjectLabelOwner::Anchor(pin);
    move_label(&mut d, caption, DrawingPoint { x: 2000, y: 3000 });
    let p = d.session().project().clone();
    let pos = p.object_label_position(caption).unwrap();
    let r = p.symbol_representation(sid(11)).unwrap();
    d.execute(
        d.session().revision(),
        SymbolCommand::MoveGroup {
            symbols: BTreeMap::from([(
                r.id,
                r.origin
                    .translated(DrawingPoint { x: 10000, y: 0 })
                    .unwrap(),
            )]),
            anchors: BTreeMap::new(),
        }
        .into(),
    )
    .unwrap();
    assert_eq!(
        d.session()
            .project()
            .object_label_position(caption)
            .unwrap(),
        pos.translated(DrawingPoint { x: 10000, y: 0 }).unwrap()
    );
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &p);
    d.execute(
        d.session().revision(),
        SymbolCommand::RemoveRepresentation(sid(11)).into(),
    )
    .unwrap();
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &p);
    d.redo(d.session().revision()).unwrap();
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &p);
}
#[test]
fn mixed_caption_and_one_connector_layout_uses_final_owner_base_and_rejects_overflow() {
    let (_dir, mut d) = doc();
    let owner = ObjectLabelOwner::Cable {
        view: view(1),
        cable: cable(),
    };
    let before = d.session().project().clone();
    let start = before.object_label_position(owner).unwrap();
    let selection = BTreeSet::from([ObjectRef::Symbol(sid(1)), ObjectRef::ObjectLabel(owner)]);
    let preview = preview_layout(
        d.session(),
        selection,
        LayoutOperation::Translate(DrawingPoint { x: 10000, y: 10000 }),
    )
    .unwrap();
    d.apply_layout_preview(preview).unwrap();
    assert_eq!(
        d.session().project().object_label_position(owner).unwrap(),
        start
            .translated(DrawingPoint { x: 10000, y: 10000 })
            .unwrap()
    );
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &before);
    let mut p = before;
    let symbol = ObjectLabelOwner::Symbol(sid(1));
    let original = p.clone();
    assert!(
        p.set_object_label_offset(symbol, DrawingPoint { x: i64::MAX, y: 0 })
            .is_err()
    );
    assert_eq!(p, original);
    p.set_object_label_offset(
        symbol,
        DrawingPoint {
            x: i64::MAX - 60000,
            y: 0,
        },
    )
    .unwrap();
    let original = p.clone();
    let r = p.symbol_representation(sid(1)).unwrap();
    let moved = r
        .origin
        .translated(DrawingPoint { x: 20000, y: 0 })
        .unwrap();
    assert!(
        p.move_symbol_representations(BTreeMap::from([(sid(1), moved)]))
            .is_err()
    );
    assert_eq!(p, original);
}
