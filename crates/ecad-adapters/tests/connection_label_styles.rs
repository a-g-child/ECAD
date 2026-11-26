//! Label style ownership and complete immutable profile validation.
use ecad_domain::*;
#[path = "support/connection_label_fixture.rs"]
mod fixture;
use fixture::*;
#[test]
fn appearance_resolves_each_property_and_protects_referenced_styles() {
    let mut p = fixture();
    let style = StyleId::new(1).unwrap();
    let view = ViewId::new(1).unwrap();
    let len = |n| DrawingLength::new(n).unwrap();
    p.insert_drawing_style(
        DrawingStyle::new(
            style,
            "Pinout text",
            DrawingRole::Text,
            StylePatch {
                text_height: Some(len(3000)),
                ..Default::default()
            },
        )
        .unwrap(),
    )
    .unwrap();
    let mut l = label();
    l.text_appearance.style = Some(style);
    p.upsert_connection_label(l.clone()).unwrap();
    let observe = |p: &Project| {
        p.connection_label_property(label_id(), PropertyId::TextHeight, true)
            .unwrap()
    };
    assert_eq!(observe(&p).origin, Some(PropertyOrigin::NamedStyle(style)));
    p.replace_drawing_view(DrawingView {
        id: view,
        name: "Schematic".into(),
        overrides: StylePatch {
            text_height: Some(len(4000)),
            ..Default::default()
        },
    })
    .unwrap();
    assert_eq!(observe(&p).origin, Some(PropertyOrigin::View(view)));
    l.text_appearance.overrides.text_height = Some(len(4000));
    p.upsert_connection_label(l.clone()).unwrap();
    assert_eq!(observe(&p).origin, Some(PropertyOrigin::Object));
    let before = p.clone();
    assert!(p.remove_drawing_style(style).is_err());
    assert_eq!(p, before);
    l.text_appearance.overrides.text_height = None;
    p.upsert_connection_label(l.clone()).unwrap();
    assert_eq!(observe(&p).origin, Some(PropertyOrigin::View(view)));
    l.text_appearance.style = None;
    p.upsert_connection_label(l.clone()).unwrap();
    p.remove_drawing_style(style).unwrap();
    l.text_appearance.overrides.stroke_width = Some(len(250));
    let before = p.clone();
    assert!(p.upsert_connection_label(l).is_err());
    assert_eq!(p, before);
}
#[test]
fn complete_profile_validation_rejects_duplicate_identity_identifier_geometry_and_incomplete_opposite()
 {
    for mode in 0..8 {
        let mut c = profile().content().clone();
        match mode {
            0 => c.contacts[1].id = c.contacts[0].id,
            1 => c.contacts[1].identifier = c.contacts[0].identifier.clone(),
            2 => c.contacts[1].position = c.contacts[0].position,
            3 => {
                c.opposite.as_mut().unwrap().positions.remove(&contact(1));
            }
            4 => c.contacts[0].position.x = i64::MIN,
            5 => c.outlines = vec![vec![point(0, 0)]],
            6 => c.outlines = vec![vec![point(0, 0), point(0, 0)]],
            _ => c.name = " ".into(),
        }
        assert!(ConnectorProfile::new(c).is_err(), "mode {mode}");
    }
}
#[test]
fn large_exact_origin_survives_json_and_undo_without_float_conversion() {
    use ecad_adapters::*;
    use ecad_app::*;
    let mut p = fixture();
    let mut l = label();
    l.origin = point(9_007_199_254_740_993, -9_007_199_254_740_993);
    p.upsert_connection_label(l.clone()).unwrap();
    assert_eq!(
        decode_project(&encode_project(&p).unwrap())
            .unwrap()
            .connection_label(label_id())
            .unwrap(),
        &l
    );
    let original = p.clone();
    let mut s = Session::new(p);
    l.origin.x += 1;
    s.execute(
        s.revision(),
        Command::ConnectionLabel {
            id: label_id(),
            label: Some(l),
        },
    )
    .unwrap();
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &original);
}
