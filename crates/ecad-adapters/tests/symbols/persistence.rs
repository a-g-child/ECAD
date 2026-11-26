//! Strict saved symbols, checked ownership reconstruction and legacy canonical preservation.
use super::*;
use serde_json::{Value, json};
#[test]
fn symbol_projects_round_trip_offline_with_exact_mappings_routes_styles_and_no_equipment_duplication()
 {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("symbols.json");
    let mut s = wired();
    // An equal-valued explicit override is retained, including new shared text attributes.
    let mut extra = representation(3, 1, DrawingPoint { x: 0, y: 30_000 });
    extra.text_appearance.overrides.text_format.bold = Some(false);
    s.execute(
        s.revision(),
        SymbolCommand::InsertRepresentation(Box::new(extra)).into(),
    )
    .unwrap();
    let before = s.project().clone();
    let encoded = encode_project(&before).unwrap();
    let json: Value = serde_json::from_str(&encoded).unwrap();
    assert_eq!(json["schema_version"], 17);
    assert_eq!(json["symbols"]["schema_version"], 1);
    assert_eq!(decode_project(&encoded).unwrap(), before);
    let mut document = Document::new(before.clone(), JsonFile::new(&file).with_saved_templates());
    document.save().unwrap();
    let mut reopened = Document::open(JsonFile::new(&file).with_saved_templates()).unwrap();
    assert_eq!(reopened.session().project(), &before);
    let report = ConnectionReport::from_session(reopened.session());
    assert_eq!(report.devices().len(), 2);
    assert_eq!(report.conductors().len(), 1);
    let csv =
        encode_current_connection_csv(reopened.session(), &report, ConnectionCsvKind::WireList)
            .unwrap();
    assert!(csv.contains("-X1"));
    assert!(csv.contains("-X2"));
    reopened
        .execute(
            reopened.session().revision(),
            SymbolCommand::Move(origins(&[(1, 10_000, 10_000)])).into(),
        )
        .unwrap();
    reopened.undo(reopened.session().revision()).unwrap();
    assert_eq!(reopened.session().project(), &before);
    assert!(!reopened.session().is_dirty());
    assert_eq!(
        encode_project(reopened.session().project()).unwrap(),
        encoded
    );
}
#[test]
fn malformed_symbol_payloads_and_older_version_headers_never_drop_or_rebind_content() {
    let encoded = encode_project(wired().project()).unwrap();
    let base: Value = serde_json::from_str(&encoded).unwrap();
    for case in 0..11 {
        let mut v = base.clone();
        match case {
            0 => v["schema_version"] = json!(16),
            1 => v["symbols"]["schema_version"] = json!(99),
            2 => {
                v["symbols"]["representations"][0]["pins"][0]["terminal"] =
                    json!(format!("{:032x}", 999))
            }
            3 => v["symbols"]["representations"][0]["origin_um"] = json!([2, 3]),
            4 => {
                let r = v["symbols"]["revisions"][0].clone();
                v["symbols"]["revisions"].as_array_mut().unwrap().push(r);
            }
            5 => {
                let r = v["symbols"]["representations"][0].clone();
                v["symbols"]["representations"]
                    .as_array_mut()
                    .unwrap()
                    .push(r);
            }
            6 => {
                let r = v["symbols"]["representations"][0]["pins"][0].clone();
                v["symbols"]["representations"][0]["pins"][1] = r;
            }
            7 => v["symbols"]["revisions"][0]["unknown"] = json!(true),
            8 => {
                v.as_object_mut().unwrap().remove("symbols");
            }
            9 => {
                v["symbols"]["representations"][0]["symbol"]["revision"] =
                    json!(format!("{:032x}", 999))
            }
            _ => {
                v["symbols"]["representations"][0]["pins"][0]["anchor"] =
                    json!(format!("{:032x}", 999))
            }
        }
        assert!(
            decode_project(&v.to_string()).is_err(),
            "malformed symbol case {case}"
        );
    }
}
#[test]
fn projects_without_symbols_keep_old_bytes_and_unplaced_bodies_are_not_electrical_subsystem_content()
 {
    let original = project();
    let text = encode_project(&original).unwrap();
    assert!(!text.contains("\"symbols\""));
    assert_ne!(
        serde_json::from_str::<Value>(&text).unwrap()["schema_version"],
        17
    );
    assert_eq!(
        encode_project(&decode_project(&text).unwrap()).unwrap(),
        text
    );
    let mut p = Project::new(ProjectId::new(1).unwrap());
    let root = SubsystemId::new(1).unwrap();
    p.insert_subsystem(Subsystem::new(root, "Block", None).unwrap())
        .unwrap();
    p.insert_symbol_revision(body()).unwrap();
    let reference = DefinitionRef::new(
        DefinitionId::new(1).unwrap(),
        DefinitionRevisionId::new(1).unwrap(),
    );
    assert!(SubsystemRevision::new(reference, root, p).is_err());
    for file in ["routed-conveyor-v6.json", "routed-conveyor-v11.json"] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(file);
        let p = decode_project(&std::fs::read_to_string(path).unwrap()).unwrap();
        let encoded = encode_project(&p).unwrap();
        let loaded = decode_project(&encoded).unwrap();
        assert_eq!(loaded, p);
        assert_eq!(encode_project(&loaded).unwrap(), encoded);
        assert_eq!(loaded.symbol_revisions().len(), 0);
        assert_eq!(loaded.symbol_representations().len(), 0);
    }
}
