//! Cable appearance and simultaneous span movement retain view scope and exact override intent.
use super::*;
use std::collections::BTreeMap;
#[test]
fn explicit_equal_cable_vertices_restore_legacy_authorship_exactly_on_undo() {
    let (_dir, mut d) = path_editing::document();
    let before = d.session().project().clone();
    let target = ObjectRef::CablePath {
        view: view(1),
        cable: cable(),
    };
    let value = before
        .property(target, PropertyId::DrawingVertices)
        .unwrap()
        .value;
    let plan = property_edit_plan(
        &before,
        [target],
        BTreeMap::from([(PropertyId::DrawingVertices, value.clone())]),
    )
    .unwrap();
    assert_eq!(plan.changes.len(), 1);
    d.execute_batch(d.session().revision(), plan.commands)
        .unwrap();
    assert_eq!(
        d.session()
            .project()
            .property(target, PropertyId::DrawingVertices)
            .unwrap()
            .value,
        value
    );
    assert!(
        !d.session()
            .project()
            .symbol_cable_link(view(1), cable())
            .unwrap()
            .points
            .is_empty()
    );
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &before);
    // An offset parallel to the sole horizontal span is also an exact no-op.
    let c = ActionContext {
        view: Some(view(1)),
        selection: [ObjectRef::Cable(cable())].into(),
        cable_segments: BTreeMap::from([(cable(), [0].into())]),
        ..ActionContext::for_session(d.session())
    };
    assert!(
        !preview_connection_segments(d.session(), &c, DrawingPoint { x: 1000, y: 0 })
            .unwrap()
            .commit(&mut d)
            .unwrap()
    );
    assert_eq!(d.session().project(), &before);
}
#[test]
fn cable_colour_width_pattern_reset_and_storage_are_view_local_with_exact_history() {
    let (_dir, mut d) = path_editing::document();
    for n in [1, 2] {
        let mut r = d
            .session()
            .project()
            .symbol_representation(sid(n))
            .unwrap()
            .clone();
        r.id = sid(n + 20);
        r.view = view(2);
        d.execute(
            d.session().revision(),
            SymbolCommand::InsertRepresentation(Box::new(r)).into(),
        )
        .unwrap();
    }
    preview_connector_cable(
        d.session(),
        view(2),
        [sid(21), sid(22)],
        CableId::new(999).unwrap(),
        "ignored".into(),
        vec![],
        true,
    )
    .unwrap()
    .commit(&mut d)
    .unwrap();
    let before = d.session().project().clone();
    let target = ObjectRef::CablePath {
        view: view(1),
        cable: cable(),
    };
    let patch = BTreeMap::from([
        (
            PropertyId::DrawingColour,
            PropertyEdit::Set(PropertyValue::Colour(DrawingColour {
                red: 255,
                green: 0,
                blue: 64,
            })),
        ),
        (
            PropertyId::StrokeWidth,
            PropertyEdit::Set(PropertyValue::Length(DrawingLength::new(750).unwrap())),
        ),
        (
            PropertyId::LinePattern,
            PropertyEdit::Set(PropertyValue::Text("dash_dot".into())),
        ),
    ]);
    let plan = property_patch_plan(&before, [target], patch).unwrap();
    d.execute_batch(d.session().revision(), plan.commands)
        .unwrap();
    let after = d.session().project().clone();
    assert_eq!(
        after.symbol_cable_link(view(2), cable()),
        before.symbol_cable_link(view(2), cable())
    );
    assert_eq!(
        after.devices().cloned().collect::<Vec<_>>(),
        before.devices().cloned().collect::<Vec<_>>()
    );
    assert_eq!(
        after.cables().cloned().collect::<Vec<_>>(),
        before.cables().cloned().collect::<Vec<_>>()
    );
    assert_eq!(
        after.conductors().cloned().collect::<Vec<_>>(),
        before.conductors().cloned().collect::<Vec<_>>()
    );
    let encoded = encode_project(&after).unwrap();
    let mut json: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    assert_eq!(json["schema_version"], 39);
    assert_eq!(decode_project(&encoded).unwrap(), after);
    json["schema_version"] = 38.into();
    assert!(decode_project(&json.to_string()).is_err());
    let plan = property_patch_plan(
        &after,
        [target],
        BTreeMap::from([(PropertyId::DrawingColour, PropertyEdit::Reset)]),
    )
    .unwrap();
    d.execute_batch(d.session().revision(), plan.commands)
        .unwrap();
    assert_eq!(
        d.session()
            .project()
            .property_state(target, PropertyId::DrawingColour)
            .unwrap(),
        PropertyState::Override(None)
    );
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &after);
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &before);
    d.redo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &after);
    let same = property_patch_plan(
        &after,
        [target],
        BTreeMap::from([(
            PropertyId::DrawingColour,
            PropertyEdit::Set(
                after
                    .property(target, PropertyId::DrawingColour)
                    .unwrap()
                    .value,
            ),
        )]),
    )
    .unwrap();
    assert!(same.commands.is_empty());
    let mut invalid = after.clone();
    assert!(
        invalid
            .set_property(
                target,
                PropertyId::DrawingStyle,
                PropertyValue::Style(Some(StyleId::new(999).unwrap()))
            )
            .is_err()
    );
    assert_eq!(invalid, after);
}
#[test]
fn selected_cable_spans_nudge_together_and_zero_offsets_preserve_authored_intent() {
    let (_dir, mut d) = path_editing::document();
    path_editing::bend(&mut d);
    let before = d.session().project().clone();
    let c = ActionContext {
        view: Some(view(1)),
        selection: [ObjectRef::Cable(cable())].into(),
        cable_segments: BTreeMap::from([(cable(), [0, 1].into())]),
        ..ActionContext::for_session(d.session())
    };
    assert!(
        !preview_connection_segments(d.session(), &c, DrawingPoint { x: 0, y: 0 })
            .unwrap()
            .commit(&mut d)
            .unwrap()
    );
    let stale =
        preview_connection_segments(d.session(), &c, DrawingPoint { x: 10000, y: 10000 }).unwrap();
    preview_connection_segments(d.session(), &c, DrawingPoint { x: 10000, y: 10000 })
        .unwrap()
        .commit(&mut d)
        .unwrap();
    assert!(stale.commit(&mut d).is_err());
    let after = d.session().project().clone();
    assert_ne!(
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
    assert_eq!(
        decode_project(&encode_project(&after).unwrap()).unwrap(),
        after
    );
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &before);
    d.redo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &after);
    let mut bad = c;
    bad.cable_segments.get_mut(&cable()).unwrap().insert(999);
    assert!(preview_connection_segments(d.session(), &bad, DrawingPoint { x: 1, y: 1 }).is_err());
}
