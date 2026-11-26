//! Captured template adoption guards lifecycle, proposals and offline imports independently of drafts.
use ecad_adapters::*;
use ecad_app::*;
use ecad_bridge::{DesktopBridge, Request};
use ecad_domain::*;
use serde_json::{Value, json};
use std::sync::Arc;
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn ctx(b: &DesktopBridge) -> Value {
    json!({"revision":snap(b)["revision"],"view":null,"sheet":null,"selection":[],"focus":"workspace"})
}
fn call(b: &mut DesktopBridge, value: Value) -> Result<Value, ecad_bridge::BridgeError> {
    b.handle(serde_json::from_value::<Request>(value).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(b: &mut DesktopBridge, name: &str) -> Result<Value, ecad_bridge::BridgeError> {
    let request =
        json!({"type":"action","action":name,"context":ctx(b),"input":snap(b)["next_input"]});
    call(b, request)
}
fn operation(b: &mut DesktopBridge, mut request: Value) -> Result<Value, ecad_bridge::BridgeError> {
    if matches!(request["operation"].as_str(), Some("commit" | "cancel")) {
        request["input"] = snap(b)["next_input"].clone();
    }
    call(b, json!({"type":"template_adoption","request":request}))
}
fn setup() -> (tempfile::TempDir, DesktopBridge, TemplateVariantRef) {
    let dir = tempfile::tempdir().unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_template_store(dir.path().join("templates.json"))
        .unwrap();
    b.save_as(&dir.path().join("project.json")).unwrap();
    let project = JsonFile::new(dir.path().join("project.json"))
        .load()
        .unwrap();
    let sheet = &project.sheets()[0];
    let owner = project
        .drawing_document(project.sheet_document(sheet.id).unwrap())
        .unwrap();
    let pin = project
        .sheet_template_pin(sheet, owner.default_template)
        .unwrap();
    let source = project.template_revision(pin.revision_ref()).unwrap();
    let target = TemplateRevisionRef {
        definition: pin.definition,
        revision: TemplateRevisionId::new(987654).unwrap(),
    };
    let variants = source
        .variants()
        .map(|v| {
            let reference = TemplateVariantRef {
                definition: target.definition,
                revision: target.revision,
                variant: v.reference().variant,
            };
            let build = if v.allows_new_assignments() {
                SavedTemplateVariant::new
            } else {
                SavedTemplateVariant::preserve_legacy
            };
            build(
                reference,
                format!("Updated {}", v.name()),
                v.layout().clone(),
            )
            .unwrap()
        })
        .collect();
    TemplatePublisher::new(TemplateLibraryFile::new(dir.path().join("templates.json")))
        .publish(
            Arc::new(TemplateRevision::new(target, variants).unwrap()),
            Recommendation::KeepCurrent,
        )
        .unwrap();
    (
        dir,
        b,
        TemplateVariantRef {
            definition: target.definition,
            revision: target.revision,
            variant: pin.variant,
        },
    )
}
fn preview(b: &mut DesktopBridge, row: &Value, pin: TemplateVariantRef) -> Value {
    let id = row["members"][0]["before"]["sheet"]["id"].clone();
    operation(b, json!({"operation":"preview","review":row["review"],"target":SheetTemplate::Saved(pin).key(),"mappings":[{"sheet":id,"variant":pin.variant.to_string()}]})).unwrap()["template_adoption"].clone()
}
#[test]
fn review_cancellation_closed_import_exact_undo_and_offline_reopening_preserve_sibling_pins() {
    let (dir, mut b, pin) = setup();
    let before = snap(&b);
    let lifecycle = b.revision_key();
    let row = action(&mut b, "drawing.templates.update").unwrap()["template_adoption"].clone();
    assert!(b.is_dirty());
    assert_ne!(b.revision_key(), lifecycle);
    assert!(b.save_as(&dir.path().join("other.json")).is_err());
    assert!(b.open(&dir.path().join("project.json")).is_err());
    assert!(action(&mut b, "document.new").is_err());
    assert!(action(&mut b, "document.undo").is_err());
    let context = ctx(&b);
    assert!(
        call(
            &mut b,
            json!({"type":"begin_move","context":context,"reference":{}})
        )
        .is_err()
    );
    let context = ctx(&b);
    assert!(
        call(
            &mut b,
            json!({"type":"preview_sheet","context":context,"sheet":{},"create":false})
        )
        .is_err()
    );
    assert_eq!(snap(&b)["revision"], before["revision"]);
    assert!(snap(&b)["template_tab"].is_null());
    assert!(b.is_dirty()); // Retained review protects native close and choosers.
    assert!(b.open(&dir.path().join("project.json")).is_err());
    assert!(b.save_as(&dir.path().join("other.json")).is_err());
    assert!(action(&mut b, "document.undo").is_err());
    let old = preview(&mut b, &row, pin);
    operation(&mut b, json!({"operation":"cancel","review":row["review"]})).unwrap();
    assert!(!b.is_dirty());
    assert_eq!(b.revision_key(), lifecycle);
    assert!(operation(&mut b, json!({"operation":"commit","token":old["token"]})).is_err());
    assert_eq!(snap(&b)["sheets"], before["sheets"]);
    let row = action(&mut b, "drawing.templates.update").unwrap()["template_adoption"].clone();
    let proposal = preview(&mut b, &row, pin);
    assert_eq!(proposal["updates"].as_array().unwrap().len(), 1);
    assert!(proposal["updates"][0]["frame"]["cells"].is_array());
    std::fs::remove_file(dir.path().join("templates.json")).unwrap();
    operation(
        &mut b,
        json!({"operation":"commit","token":proposal["token"]}),
    )
    .unwrap();
    let after = snap(&b);
    assert_eq!(after["scene"], before["scene"]);
    assert_eq!(after["drawing_documents"], before["drawing_documents"]);
    assert_eq!(
        after["sheets"][0]["template"],
        SheetTemplate::Saved(pin).key()
    );
    for n in 1..before["sheets"].as_array().unwrap().len() {
        assert_eq!(after["sheets"][n], before["sheets"][n]);
    }
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["sheets"], before["sheets"]);
    assert_eq!(snap(&b)["template_choices"], before["template_choices"]);
    action(&mut b, "document.redo").unwrap();
    action(&mut b, "document.save").unwrap();
    let reopened = DesktopBridge::from_path(&dir.path().join("project.json")).unwrap();
    assert_eq!(snap(&reopened)["sheets"], after["sheets"]);
    assert_eq!(snap(&reopened)["scene"], before["scene"]);
}
#[test]
fn replaced_failed_and_duplicate_previews_never_release_an_old_commit_token() {
    let (_dir, mut b, pin) = setup();
    let before = snap(&b);
    let row = action(&mut b, "drawing.templates.update").unwrap()["template_adoption"].clone();
    let old = preview(&mut b, &row, pin);
    assert!(operation(&mut b, json!({"operation":"preview","review":row["review"],"target":SheetTemplate::Saved(pin).key(),"mappings":[]})).is_err());
    assert!(operation(&mut b, json!({"operation":"commit","token":old["token"]})).is_err());
    let id = row["members"][0]["before"]["sheet"]["id"].clone();
    let map = json!({"sheet":id,"variant":pin.variant.to_string()});
    assert!(operation(&mut b, json!({"operation":"preview","review":row["review"],"target":SheetTemplate::Saved(pin).key(),"mappings":[map,map]})).is_err());
    let first = preview(&mut b, &row, pin);
    let second = preview(&mut b, &row, pin);
    assert_ne!(first["token"], second["token"]);
    assert!(operation(&mut b, json!({"operation":"commit","token":first["token"]})).is_err());
    assert_eq!(snap(&b)["revision"], before["revision"]);
    assert_eq!(snap(&b)["sheets"], before["sheets"]);
    operation(&mut b, json!({"operation":"cancel","review":row["review"]})).unwrap();
    let new = action(&mut b, "drawing.templates.update").unwrap()["template_adoption"].clone();
    assert!(operation(&mut b, json!({"operation":"preview","review":row["review"],"target":SheetTemplate::Saved(pin).key(),"mappings":[]})).is_err());
    operation(&mut b, json!({"operation":"cancel","review":new["review"]})).unwrap();
}

#[test]
fn document_defaults_reject_partial_inheritors_and_invalidate_the_previous_proposal() {
    let (dir, mut b, pin) = setup();
    let store = JsonFile::new(dir.path().join("project.json"));
    let mut project = store.load().unwrap();
    let first = project.sheets()[0].id;
    let owner = project.sheet_document(first).unwrap();
    let mut assignments = project.template_assignments();
    for row in &mut assignments.sheets {
        let sheet = project.sheet(row.sheet).unwrap();
        let doc = project
            .drawing_document(project.sheet_document(sheet.id).unwrap())
            .unwrap();
        row.template = project
            .sheet_template_pin(sheet, doc.default_template)
            .map(SheetTemplate::Saved);
        row.inherited_variant = None;
    }
    assignments
        .documents
        .iter_mut()
        .find(|(id, _)| *id == owner)
        .unwrap()
        .1 = SheetTemplate::Saved(
        project
            .sheet_template_pin(
                &project.sheets()[0],
                project.drawing_document(owner).unwrap().default_template,
            )
            .unwrap(),
    );
    assignments
        .sheets
        .iter_mut()
        .find(|s| s.sheet == first)
        .unwrap()
        .template = None;
    project.replace_template_assignments(assignments).unwrap();
    let mut sibling = project.sheet(first).unwrap().clone();
    sibling.id = SheetId::new(987655).unwrap();
    sibling.number = "Scope sibling".into();
    project
        .insert_sheet_in_document(
            sibling.clone(),
            owner,
            project.sheets_in_document(owner).unwrap().len(),
        )
        .unwrap();
    store.save(&project).unwrap();
    b.open(&dir.path().join("project.json")).unwrap();
    let before = snap(&b);
    let row = action(&mut b, "drawing.templates.update").unwrap()["template_adoption"].clone();
    let mappings = json!([{"sheet":first.to_string(),"variant":pin.variant.to_string()},{"sheet":sibling.id.to_string(),"variant":pin.variant.to_string()}]);
    let docs = json!([{"document":owner.to_string(),"variant":pin.variant.to_string()}]);
    let valid=operation(&mut b,json!({"operation":"preview","review":row["review"],"target":SheetTemplate::Saved(pin).key(),"documents":docs,"mappings":mappings})).unwrap()["template_adoption"].clone();
    assert_eq!(valid["document_updates"].as_array().unwrap().len(), 1);
    assert!(
        valid["updates"]
            .as_array()
            .unwrap()
            .iter()
            .all(|s| s["sheet"]["template"].is_null())
    );
    assert!(operation(&mut b,json!({"operation":"preview","review":row["review"],"target":SheetTemplate::Saved(pin).key(),"documents":docs,"mappings":[mappings[0]]})).is_err());
    assert!(operation(&mut b, json!({"operation":"commit","token":valid["token"]})).is_err());
    operation(&mut b, json!({"operation":"cancel","review":row["review"]})).unwrap();
    assert_eq!(snap(&b)["sheets"], before["sheets"]);
    assert_eq!(snap(&b)["drawing_documents"], before["drawing_documents"]);
    assert_eq!(snap(&b)["revision"], before["revision"]);
}

#[test]
fn sheet_requests_omitting_new_entry_fields_preserve_exact_retained_values() {
    let (dir, mut b, _pin) = setup();
    let store = JsonFile::new(dir.path().join("project.json"));
    let mut project = store.load().unwrap();
    let mut sheet = project.sheets()[0].clone();
    sheet.entries.insert(
        SheetFieldRef {
            definition: TemplateDefinitionId::new(777).unwrap(),
            field: TemplateFieldId::new(888).unwrap(),
        },
        "Retained\nValue".into(),
    );
    project.replace_sheet(sheet).unwrap();
    store.save(&project).unwrap();
    b.open(&dir.path().join("project.json")).unwrap();
    let before = snap(&b);
    let mut row = before["sheets"][0].clone();
    row.as_object_mut().unwrap().remove("entries");
    row["title"] = "Old client title edit".into();
    let context = ctx(&b);
    let preview = call(
        &mut b,
        json!({"type":"preview_sheet","context":context,"sheet":row,"create":false}),
    )
    .unwrap()["sheet_preview"]
        .clone();
    let input = snap(&b)["next_input"].clone();
    call(
        &mut b,
        json!({"type":"commit_sheet","token":preview["token"],"input":input}),
    )
    .unwrap();
    assert_eq!(
        snap(&b)["sheets"][0]["entries"],
        before["sheets"][0]["entries"]
    );
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["sheets"], before["sheets"]);
}

#[test]
fn pending_entry_text_protects_native_lifecycle_and_invalidates_old_sheet_proposals() {
    let (dir, mut b, _) = setup();
    let before = snap(&b);
    let lifecycle = b.revision_key();
    let mark = |b: &mut DesktopBridge| {
        let request = json!({"type":"sheet_entry_pending","context":ctx(b),"sheet":before["sheets"][0]["id"],"input":snap(b)["next_input"]});
        call(b, request).unwrap()["sheet_entry_pending"].clone()
    };
    let first = mark(&mut b);
    assert!(b.is_dirty());
    assert_ne!(b.revision_key(), lifecycle);
    assert_eq!(snap(&b)["revision"], before["revision"]);
    assert!(b.save_as(&dir.path().join("other.json")).is_err());
    assert!(b.open(&dir.path().join("project.json")).is_err());
    for name in ["document.new", "document.save", "document.undo"] {
        assert!(action(&mut b, name).is_err());
    }
    let context = ctx(&b);
    let proposal = call(&mut b, json!({"type":"preview_sheet","context":context,"sheet":before["sheets"][0],"create":false})).unwrap()["sheet_preview"].clone();
    let second = mark(&mut b);
    assert_ne!(first, second);
    let input = snap(&b)["next_input"].clone();
    assert!(
        call(
            &mut b,
            json!({"type":"commit_sheet","token":proposal["token"],"input":input})
        )
        .is_err()
    );
    assert!(call(&mut b, json!({"type":"cancel_sheet"})).is_err());
    assert!(call(&mut b, json!({"type":"cancel_sheet","entries":first})).is_err());
    assert!(b.is_dirty());
    call(&mut b, json!({"type":"cancel_sheet","entries":second})).unwrap();
    assert!(!b.is_dirty());
    assert_eq!(b.revision_key(), lifecycle);
    assert_eq!(snap(&b)["sheets"], before["sheets"]);
    assert_eq!(snap(&b)["revision"], before["revision"]);
}
