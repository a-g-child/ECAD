//! Versioned logical nets survive storage independently of physical wiring.
use ecad_adapters::{decode_project, encode_project};
use ecad_domain::{NetId, Project, ProjectId};
use serde_json::{Value, json};

#[test]
fn named_net_envelope_preserves_identity_and_rejects_ambiguous_names_or_ids() {
    let mut project = Project::new(ProjectId::new(1).unwrap());
    let original = encode_project(&project).unwrap();
    let id = NetId::new(1).unwrap();
    project.set_named_net(id, Some("  24 V  ")).unwrap();
    let saved = encode_project(&project).unwrap();
    assert_eq!(decode_project(&saved).unwrap(), project);
    let envelope: Value = serde_json::from_str(&saved).unwrap();
    assert_eq!(envelope["schema_version"], 45);
    for (key, value) in [
        ("schema_version", json!(44)),
        (
            "named_nets",
            json!([{"id":id.to_string(),"name":"24 V"},{"id":id.to_string(),"name":"Other"}]),
        ),
        (
            "named_nets",
            json!([{"id":id.to_string(),"name":"24 V"},{"id":NetId::new(2).unwrap().to_string(),"name":"24 V"}]),
        ),
    ] {
        let mut bad = envelope.clone();
        bad[key] = value;
        assert!(decode_project(&bad.to_string()).is_err());
    }
    project.set_named_net(id, None).unwrap();
    assert_eq!(encode_project(&project).unwrap(), original);
}
