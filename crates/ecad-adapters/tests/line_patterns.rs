//! Stroke patterns retain inheritance intent, exact history and portable persistence.
#[allow(dead_code)]
#[path = "styles/support.rs"]
mod support;
use ecad_adapters::{decode_project, encode_project};
use ecad_app::{Command, DrawingCommand, PropertyEdit, property_patch_plan};
use ecad_domain::*;
use std::collections::BTreeMap;
use support::*;

#[test]
fn line_patterns_resolve_all_layers_and_restore_equal_overrides_exactly() {
    let mut session = setup();
    let value = |s: &str| PropertyValue::Text(s.into());
    let read = |s: &ecad_app::Session| {
        s.project()
            .property(path(), PropertyId::LinePattern)
            .unwrap()
    };
    assert_eq!(read(&session).value, value("solid"));
    let mut settings = session.project().drawing().settings().clone();
    settings.base.line_pattern = LinePattern::Dotted;
    run(&mut session, DrawingCommand::Settings(settings));
    assert_eq!(read(&session).value, value("dotted"));
    let mut patch = session
        .project()
        .drawing()
        .style(stroke_style())
        .unwrap()
        .patch()
        .clone();
    patch.line_pattern = Some(LinePattern::Dashed);
    run(
        &mut session,
        DrawingCommand::ReplaceStyle(
            DrawingStyle::new(stroke_style(), "Strokes", DrawingRole::Stroke, patch).unwrap(),
        ),
    );
    assert_eq!(
        read(&session).origin,
        Some(PropertyOrigin::NamedStyle(stroke_style()))
    );
    assert_eq!(read(&session).value, value("dashed"));
    let mut scope = session.project().drawing().view(view()).unwrap().clone();
    scope.overrides.line_pattern = Some(LinePattern::DashDot);
    run(&mut session, DrawingCommand::ReplaceView(scope));
    assert_eq!(read(&session).origin, Some(PropertyOrigin::View(view())));
    let before = session.project().clone();
    set(
        &mut session,
        path(),
        PropertyId::LinePattern,
        value("dash_dot"),
    );
    assert_eq!(read(&session).origin, Some(PropertyOrigin::Object));
    let explicit = session.project().clone();
    session.undo(session.revision()).unwrap();
    assert_eq!(session.project(), &before);
    session.redo(session.revision()).unwrap();
    assert_eq!(session.project(), &explicit);
    let plan = property_patch_plan(
        session.project(),
        [path()],
        BTreeMap::from([(PropertyId::LinePattern, PropertyEdit::Reset)]),
    )
    .unwrap();
    session
        .execute_batch(session.revision(), plan.commands)
        .unwrap();
    assert_eq!(session.project(), &before);
    session.undo(session.revision()).unwrap();
    assert_eq!(session.project(), &explicit);
    assert!(
        session
            .execute(
                session.revision(),
                Command::SetProperty {
                    target: path(),
                    property: PropertyId::LinePattern,
                    value: value("unknown")
                }
            )
            .is_err()
    );
    assert_eq!(session.project(), &explicit);
    assert!(!PropertyId::LinePattern.applies_to(label(1)));
    assert!(
        DrawingStyle::new(
            StyleId::new(9).unwrap(),
            "Text",
            DrawingRole::Text,
            StylePatch {
                line_pattern: Some(LinePattern::Solid),
                ..Default::default()
            }
        )
        .is_err()
    );
}

#[test]
fn line_patterns_save_with_a_new_envelope_and_reject_downgrades_and_unknown_values() {
    let mut session = setup();
    let plain = encode_project(session.project()).unwrap();
    assert!(!plain.contains("line_pattern"));
    for pattern in ["solid", "dashed", "dotted", "dash_dot"] {
        set(
            &mut session,
            path(),
            PropertyId::LinePattern,
            PropertyValue::Text(pattern.into()),
        );
        let encoded = encode_project(session.project()).unwrap();
        assert_eq!(decode_project(&encoded).unwrap(), *session.project());
        let mut data: serde_json::Value = serde_json::from_str(&encoded).unwrap();
        assert_eq!(data["schema_version"], 35);
        data["schema_version"] = 34.into();
        assert!(decode_project(&data.to_string()).is_err());
        data["schema_version"] = 35.into();
        data["drawing"]["polylines"][0]["appearance"]["overrides"]["line_pattern"] =
            "unknown".into();
        assert!(decode_project(&data.to_string()).is_err());
    }
}
