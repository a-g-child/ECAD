//! Stable semantic values survive schema adoption, document defaults, serialization and exact undo.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use std::{collections::BTreeMap, sync::Arc};
fn schema(id: u128, kind: SheetFieldType, required: bool) -> SheetFieldDefinition {
    SheetFieldDefinition {
        id: TemplateFieldId::new(id).unwrap(),
        label: format!("Field {id}"),
        kind,
        default: None,
        required,
    }
}
fn body(revision: u128, fields: Vec<SheetFieldDefinition>) -> Arc<TemplateRevision> {
    let reference = TemplateRevisionRef {
        definition: TemplateDefinitionId::new(10).unwrap(),
        revision: TemplateRevisionId::new(revision).unwrap(),
    };
    let base = SheetTemplate::StandardV1
        .layout(&SheetPaper::default())
        .unwrap();
    let variants = (1..=2)
        .map(|id| {
            let mut cells = base.tables()[0].cells().to_vec();
            for c in &mut cells[..2] {
                c.contents = fields
                    .first()
                    .map(|f| vec![TemplateTextRun::Field(FrameField::SheetEntry(f.id))])
                    .unwrap_or_default();
            }
            let table = TemplateTable::new(base.tables()[0].id(), base.tables()[0].bounds(), cells)
                .unwrap();
            let layout = TemplateLayout::new(base.paper().clone(), base.content(), vec![table])
                .unwrap()
                .with_fields(fields.clone())
                .unwrap();
            SavedTemplateVariant::new(
                TemplateVariantRef {
                    definition: reference.definition,
                    revision: reference.revision,
                    variant: TemplateVariantId::new(id).unwrap(),
                },
                format!("Variant {id}"),
                layout,
            )
            .unwrap()
        })
        .collect();
    Arc::new(TemplateRevision::new(reference, variants).unwrap())
}
fn fixture() -> Project {
    let mut p = Project::new(ProjectId::new(10).unwrap());
    let source = body(1, vec![schema(1, SheetFieldType::Text, false)]);
    p.insert_template_revision(source.clone()).unwrap();
    let pin = source.variants().next().unwrap().reference();
    let mut assignments = p.template_assignments();
    assignments.documents[0].1 = SheetTemplate::Saved(pin);
    p.replace_template_assignments(assignments).unwrap();
    for n in 1..=3 {
        p.insert_sheet(
            DrawingSheet {
                entries: [(
                    SheetFieldRef {
                        definition: pin.definition,
                        field: TemplateFieldId::new(1).unwrap(),
                    },
                    "0042\nretained".into(),
                )]
                .into(),
                id: SheetId::new(n).unwrap(),
                kind: SheetKind::Cover,
                template: (n == 3).then_some(SheetTemplate::Saved(pin)),
                folder: String::new(),
                inherited_variant: (n == 2).then_some(TemplateVariantId::new(2).unwrap()),
                number: format!("S{n}"),
                title: format!("Sheet {n}"),
                paper: SheetPaper::default(),
                placement: None,
            },
            p.sheets().len(),
        )
        .unwrap();
    }
    p
}
fn commit(doc: &mut Document<JsonFile>, preview: TemplateAdoptionPreview) {
    ActionDispatcher::default()
        .invoke(
            &ActionRegistry::builtins(),
            ActionInvocation {
                input_id: InputId::new(1).unwrap(),
                action: ActionId::new("drawing.templates.update").unwrap(),
                source: InvocationSource::Toolbar,
                repeat: false,
                context: ActionContext::for_session(doc.session()),
                parameters: ActionParameters::TemplateAdoption(Box::new(preview)),
            },
            Some(doc),
        )
        .unwrap();
}
#[test]
fn document_default_adoption_requires_every_inheritor_and_retains_exact_inheritance() {
    let dir = tempfile::tempdir().unwrap();
    let mut project = fixture();
    let second = DrawingDocumentId::new(999).unwrap();
    project
        .insert_drawing_document(
            ProjectDrawingDocument {
                folders: Default::default(),
                id: second,
                number: "Other".into(),
                title: "Unselected owner".into(),
                revision: String::new(),
                default_template: project.drawing_documents()[0].default_template,
            },
            1,
        )
        .unwrap();
    let mut sibling = project.sheets()[0].clone();
    sibling.id = SheetId::new(4).unwrap();
    sibling.number = "S4".into();
    project
        .insert_sheet_in_document(sibling, second, 0)
        .unwrap();
    let mut doc = Document::new(project, JsonFile::new(dir.path().join("p.json")));
    doc.save().unwrap();
    let before = encode_project(doc.session().project()).unwrap();
    let owner = doc.session().project().drawing_documents()[0].id;
    let target = body(2, vec![schema(1, SheetFieldType::Text, true)]);
    let owners = [(owner, TemplateVariantId::new(1).unwrap())].into();
    assert!(matches!(
        preview_template_adoption_scope(
            doc.session(),
            target.clone(),
            [(SheetId::new(1).unwrap(), TemplateVariantId::new(1).unwrap())].into(),
            owners
        ),
        Err(TemplateAdoptionError::MissingInheritor(_))
    ));
    let mappings = [
        (SheetId::new(1).unwrap(), TemplateVariantId::new(1).unwrap()),
        (SheetId::new(2).unwrap(), TemplateVariantId::new(2).unwrap()),
    ]
    .into();
    let preview = preview_template_adoption_scope(
        doc.session(),
        target,
        mappings,
        [(owner, TemplateVariantId::new(1).unwrap())].into(),
    )
    .unwrap();
    let p = preview.candidate();
    assert_eq!(p.sheets()[0].template, None);
    assert_eq!(p.sheets()[0].inherited_variant, None);
    assert_eq!(
        p.sheets()[1].inherited_variant,
        Some(TemplateVariantId::new(2).unwrap())
    );
    assert_eq!(p.sheets()[2], doc.session().project().sheets()[2]);
    assert_eq!(p.sheets()[3], doc.session().project().sheets()[3]);
    assert_eq!(
        p.drawing_documents()[1],
        doc.session().project().drawing_documents()[1]
    );
    assert_eq!(
        p.template_defaults(),
        doc.session().project().template_defaults()
    );
    commit(&mut doc, preview);
    let after = encode_project(doc.session().project()).unwrap();
    doc.undo(doc.session().revision()).unwrap();
    assert_eq!(encode_project(doc.session().project()).unwrap(), before);
    doc.redo(doc.session().revision()).unwrap();
    assert_eq!(encode_project(doc.session().project()).unwrap(), after);
    doc.save().unwrap();
    assert_eq!(
        encode_project(
            Document::open(JsonFile::new(dir.path().join("p.json")))
                .unwrap()
                .session()
                .project()
        )
        .unwrap(),
        after
    );
}
#[test]
fn explicit_field_mapping_is_typed_and_retains_removed_values_and_shared_cell_bindings() {
    let dir = tempfile::tempdir().unwrap();
    let mut project = fixture();
    let id = SheetId::new(1).unwrap();
    let mut sheet = project.sheet(id).unwrap().clone();
    sheet.entries.values_mut().for_each(|v| *v = "0042".into());
    project.replace_sheet(sheet).unwrap();
    let mut doc = Document::new(project, JsonFile::new(dir.path().join("p.json")));
    let before = encode_project(doc.session().project()).unwrap();
    let target = body(2, vec![schema(2, SheetFieldType::Integer, true)]);
    let map = || [(id, TemplateVariantId::new(1).unwrap())].into();
    assert!(preview_template_adoption(doc.session(), target.clone(), map()).is_err());
    let value = TemplateFieldValueMapping {
        field: TemplateFieldId::new(2).unwrap(),
        source: Some(TemplateFieldId::new(1).unwrap()),
        value: None,
    };
    let preview = preview_template_adoption_fields(
        doc.session(),
        target,
        map(),
        BTreeMap::new(),
        [(id, vec![value])].into(),
    )
    .unwrap();
    let sheet = preview.candidate().sheet(id).unwrap();
    assert_eq!(sheet.entries.len(), 2);
    assert!(sheet.entries.values().all(|v| v == "0042"));
    let frame = preview.candidate().sheet_frame(id).unwrap();
    assert_eq!(frame.cells[0].value.as_deref(), Some("0042"));
    assert_eq!(frame.cells[1].value, frame.cells[0].value);
    commit(&mut doc, preview);
    let after = encode_project(doc.session().project()).unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&after).unwrap()["schema_version"],
        20
    );
    assert_eq!(
        encode_project(&decode_project(&after).unwrap()).unwrap(),
        after
    );
    doc.undo(doc.session().revision()).unwrap();
    assert_eq!(encode_project(doc.session().project()).unwrap(), before);
}
#[test]
fn malformed_schemas_duplicate_entries_and_downgraded_envelopes_reject_without_normalization() {
    let p = fixture();
    let bytes = encode_project(&p).unwrap();
    let mut raw: serde_json::Value = serde_json::from_str(&bytes).unwrap();
    raw["schema_version"] = 19.into();
    assert!(decode_project(&raw.to_string()).is_err());
    raw = serde_json::from_str(&bytes).unwrap();
    let entry = raw["sheets"][0]["entries"][0].clone();
    raw["sheets"][0]["entries"]
        .as_array_mut()
        .unwrap()
        .push(entry);
    assert!(decode_project(&raw.to_string()).is_err());
    let variant = body(1, vec![schema(1, SheetFieldType::Text, false)]);
    let text = encode_template_variant(variant.variants().next().unwrap()).unwrap();
    assert_eq!(
        encode_template_variant(&decode_template_variant(&text).unwrap()).unwrap(),
        text
    );
    let mut raw: serde_json::Value = serde_json::from_str(&text).unwrap();
    raw["schema_version"] = 8.into();
    assert!(decode_template_variant(&raw.to_string()).is_err());
    assert!(
        schema(1, SheetFieldType::Boolean, false)
            .validate_value("yes")
            .is_err()
    );
    assert!(
        schema(1, SheetFieldType::Integer, false)
            .validate_value("1.2")
            .is_err()
    );
}

#[test]
fn equal_valued_overrides_survive_until_explicit_default_reset_and_undo_restores_intent() {
    let dir = tempfile::tempdir().unwrap();
    let mut doc = Document::new(fixture(), JsonFile::new(dir.path().join("p.json")));
    let id = SheetId::new(1).unwrap();
    let mut field = schema(1, SheetFieldType::Text, true);
    field.default = Some("0042\nretained".into());
    let target = body(2, vec![field]);
    let maps = || [(id, TemplateVariantId::new(1).unwrap())].into();
    let automatic = preview_template_adoption(doc.session(), target.clone(), maps()).unwrap();
    assert_eq!(automatic.candidate().sheet(id).unwrap().entries.len(), 1);
    let reset = TemplateFieldValueMapping {
        field: TemplateFieldId::new(1).unwrap(),
        source: None,
        value: None,
    };
    let preview = preview_template_adoption_fields(
        doc.session(),
        target,
        maps(),
        BTreeMap::new(),
        [(id, vec![reset])].into(),
    )
    .unwrap();
    assert!(preview.candidate().sheet(id).unwrap().entries.is_empty());
    assert_eq!(
        preview.candidate().sheet_frame(id).unwrap().cells[0].value,
        doc.session().project().sheet_frame(id).unwrap().cells[0].value
    );
    commit(&mut doc, preview);
    doc.undo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project().sheet(id).unwrap().entries.len(), 1);
    doc.redo(doc.session().revision()).unwrap();
    assert!(
        doc.session()
            .project()
            .sheet(id)
            .unwrap()
            .entries
            .is_empty()
    );
}

#[test]
fn previously_emitted_v8_graphical_text_variants_remain_readable() {
    let base = SheetTemplate::StandardV1
        .layout(&SheetPaper::default())
        .unwrap();
    let graphic = TemplateGraphic {
        corner_radii: [0; 4],
        line_pattern: LinePattern::Solid,
        id: TemplateGraphicId::new(55).unwrap(),
        bounds: FrameRect {
            x: 1000,
            y: 1000,
            width: 10000,
            height: 5000,
        },
        shape: TemplateGraphicShape::Text(vec![TemplateTextRun::Literal(
            "Bold legacy text".into(),
        )]),
        font: "sans-serif".into(),
        text_height: 3000,
        stroke_width: 200,
        colour: [0, 0, 0],
        text_format: TextFormat {
            bold: Some(true),
            ..Default::default()
        },
    };
    let layout = base.with_graphics(vec![graphic]).unwrap();
    let pin = TemplateVariantRef {
        definition: TemplateDefinitionId::new(55).unwrap(),
        revision: TemplateRevisionId::new(55).unwrap(),
        variant: TemplateVariantId::new(55).unwrap(),
    };
    let variant = SavedTemplateVariant::new(pin, "Older text format".into(), layout).unwrap();
    let encoded = encode_template_variant(&variant).unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&encoded).unwrap()["schema_version"],
        8
    );
    assert_eq!(decode_template_variant(&encoded).unwrap(), variant);
}
