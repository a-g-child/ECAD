//! Strict reviewed geometry conversion; legacy assignment data never creates wiring.
use ecad_adapters::*;
use ecad_domain::*;
use serde_json::{Value, json};
fn reference(n: u128) -> ConnectorProfileRef {
    ConnectorProfileRef {
        definition: ConnectorProfileId::new(n).unwrap(),
        revision: ConnectorProfileRevisionId::new(n).unwrap(),
    }
}
fn point(x: i64, y: i64) -> DrawingPoint {
    DrawingPoint { x, y }
}
fn legacy() -> Value {
    json!({"document_version":1,"name":"Legacy two","source":"Schematic example","view":"rear","gender":"female","next_id":4,"next_contact":3,"items":[{"id":1,"kind":"circle","x":0.0,"y":0.0,"angle":0.0,"width":200.0,"height":200.0},{"id":2,"kind":"socket","x":-30.25,"y":0.0,"angle":0.0,"number":"A","radius":10.0,"label":"DO NOT APPLY","color":"#123456"},{"id":3,"kind":"socket","x":30.0,"y":0.0,"angle":0.0,"number":"B","radius":10.0,"label":"","color":"#ffffff"}],"label_options":{"pin_table":true}})
}
#[test]
fn legacy_geometry_retains_unapplied_assignment_and_presentation_for_review() {
    let result = import_connector_document(&legacy().to_string(), reference(8), 10).unwrap();
    assert_eq!(result.profile.content().reference_face, ConnectorFace::Rear);
    assert!(result.profile.content().opposite.is_none());
    assert_eq!(result.profile.content().contacts.len(), 2);
    assert_eq!(
        result.profile.content().contacts[0].position,
        point(-303, 0)
    );
    assert_eq!(result.assignments[0].label, "DO NOT APPLY");
    assert_eq!(result.presentation, Some(json!({"pin_table":true})));
    assert!(result.diagnostics.iter().any(|s| s.contains("rounded")));
    assert!(result.diagnostics.iter().any(|s| s.contains("64-segment")));
    assert!(
        result
            .diagnostics
            .iter()
            .any(|s| s.contains("no electrical terminals"))
    );
}
#[test]
fn legacy_import_rejects_unsupported_fields_versions_geometry_and_identifier_ambiguity() {
    for mode in 0..9 {
        let mut bad = legacy();
        match mode {
            0 => bad["document_version"] = json!(2),
            1 => bad["unknown"] = json!(true),
            2 => bad["items"][1]["angle"] = json!(45.0),
            3 => bad["items"][1]["kind"] = json!("dot"),
            4 => bad["items"][2]["number"] = json!("A"),
            5 => bad["items"][1]["x"] = json!(1001.0),
            6 => bad["items"][1]["unknown"] = json!(true),
            7 => bad["next_id"] = json!(3),
            _ => {
                bad["items"][0] = json!({"id":1,"kind":"path","x":0.0,"y":0.0,"angle":0.0,"points":[[0.001,0.0],[0.002,0.0]]})
            }
        }
        assert!(
            import_connector_document(&bad.to_string(), reference(8), 10).is_err(),
            "mode {mode}"
        );
    }
    assert!(import_connector_document(&legacy().to_string(), reference(8), 0).is_err());
}
