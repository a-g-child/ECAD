//! Identified artwork v2 strictness, old-library stability and project-v18 offline round trips.
use ecad_adapters::*;
use ecad_domain::*;
use serde_json::{Value, json};
use std::sync::Arc;
#[test]
fn identified_library_golden_and_project_evolution_preserve_exact_objects_and_explicit_false() {
    let text = include_str!("fixtures/symbol-library-v2.json");
    let catalog = decode_symbol_library(text).unwrap();
    assert_eq!(encode_symbol_library(&catalog).unwrap(), text);
    let body = catalog.revisions().next().unwrap().clone();
    let SymbolArtworkShape::Text(t) = &body.artwork()[2].shape else {
        panic!()
    };
    assert_eq!(t.content, "Signal {literal}\n第二行");
    assert_eq!(t.format.bold, Some(false));
    assert_eq!(
        body.pin_presentation(SymbolPinId::new(1).unwrap())
            .lead_length,
        2000
    );
    let mut project = Project::new(ProjectId::new(1).unwrap());
    project.insert_symbol_revision(Arc::new(body)).unwrap();
    let encoded = encode_project(&project).unwrap();
    let v: Value = serde_json::from_str(&encoded).unwrap();
    assert_eq!(v["schema_version"], 18);
    assert_eq!(v["symbols"]["schema_version"], 2);
    assert_eq!(decode_project(&encoded).unwrap(), project);
    assert_eq!(
        encode_project(&decode_project(&encoded).unwrap()).unwrap(),
        encoded
    );
    for (outer, inner) in [(17, 2), (17, 1), (16, 2), (18, 1)] {
        let mut wrong = v.clone();
        wrong["schema_version"] = json!(outer);
        wrong["symbols"]["schema_version"] = json!(inner);
        assert!(decode_project(&wrong.to_string()).is_err());
    }
    let old = include_str!("fixtures/symbol-library-v1.json");
    let old_catalog = decode_symbol_library(old).unwrap();
    assert_eq!(encode_symbol_library(&old_catalog).unwrap(), old);
}
#[test]
fn malformed_objects_and_old_envelopes_cannot_drop_rich_artwork() {
    let base: Value =
        serde_json::from_str(include_str!("fixtures/symbol-library-v2.json")).unwrap();
    for case in 0..8 {
        let mut v = base.clone();
        let b = &mut v["revisions"][0]["body"];
        match case {
            0 => v["schema_version"] = json!(1),
            1 => {
                b["artwork"][1]["id"] = b["artwork"][0]["id"].clone();
            }
            2 => b["artwork"][2]["shape"]["format"]["horizontal"] = json!("diagonal"),
            3 => b["pin_presentation"][0]["facing"] = json!("unknown"),
            4 => b["pin_presentation"][0]["pin"] = json!(format!("{:032x}", 99)),
            5 => b["artwork"][1]["shape"]["b_um"] = b["artwork"][1]["shape"]["a_um"].clone(),
            6 => b["artwork"][2]["shape"]["unexpected"] = json!(true),
            _ => b["artwork"][2]["shape"]["height_um"] = json!(0),
        };
        assert!(
            decode_symbol_library(&v.to_string()).is_err(),
            "case {case}"
        );
    }
}

#[test]
fn connector_graphics_require_new_envelopes_and_reopen_exactly_without_changing_legacy_bytes() {
    let mut v: Value =
        serde_json::from_str(include_str!("fixtures/symbol-library-v2.json")).unwrap();
    v["schema_version"] = json!(3);
    let p = &mut v["revisions"][0]["body"]["pin_presentation"][0];
    p["marker"] = json!("pill");
    p["label_offset_um"] = json!([3500, -2000]);
    let library = decode_symbol_library(&v.to_string()).unwrap();
    let text = encode_symbol_library(&library).unwrap();
    assert_eq!(decode_symbol_library(&text).unwrap(), library);
    let body = library.revisions().next().unwrap();
    let pin = SymbolPinId::new(1).unwrap();
    assert_eq!(body.pin_presentation(pin).marker, PinMarker::Pill);
    assert_eq!(
        body.pin_presentation(pin).label_offset,
        DrawingPoint { x: 3500, y: -2000 }
    );
    let mut project = Project::new(ProjectId::new(1).unwrap());
    project
        .insert_symbol_revision(Arc::new(body.clone()))
        .unwrap();
    let text = encode_project(&project).unwrap();
    let data: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(data["schema_version"], 19);
    assert_eq!(data["symbols"]["schema_version"], 3);
    assert_eq!(decode_project(&text).unwrap(), project);
    let mut downgraded = data.clone();
    downgraded["schema_version"] = json!(18);
    downgraded["symbols"]["schema_version"] = json!(2);
    assert!(decode_project(&downgraded.to_string()).is_err());
    for version in [1, 2] {
        let mut wrong = v.clone();
        wrong["schema_version"] = json!(version);
        assert!(decode_symbol_library(&wrong.to_string()).is_err());
    }
    for case in 0..3 {
        let mut wrong = v.clone();
        let p = &mut wrong["revisions"][0]["body"]["pin_presentation"][0];
        match case {
            0 => p["marker"] = json!("star"),
            1 => {
                p["label_offset_um"] = json!([0, i64::MAX]);
                wrong["revisions"][0]["body"]["pins"][0]["position_um"] = json!([0, 1]);
            }
            _ => p["label_offset_um"] = json!([1]),
        };
        assert!(decode_symbol_library(&wrong.to_string()).is_err());
    }
}
