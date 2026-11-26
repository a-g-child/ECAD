//! Closed sheet-template revision updates preserve unselected pins and exact assignment intent.
use crate::*;
use ecad_domain::*;
use std::{collections::BTreeMap, error::Error, fmt, sync::Arc};

/// Exact chosen target variant for each selected sheet; missing variants are never guessed.
pub type TemplateAdoptionMappings = BTreeMap<SheetId, TemplateVariantId>;

/// Validated import and selected-sheet replacements at their original project revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplateAdoptionPreview {
    revision: Revision,
    candidate: Project,
    sheets: Vec<SheetId>,
    documents: Vec<DrawingDocumentId>,
    commands: Vec<Command>,
}
impl TemplateAdoptionPreview {
    /// Captured session/revision required at commit.
    pub fn revision(&self) -> Revision {
        self.revision
    }
    /// Complete candidate for live frame and generated-list review, never a second authority.
    pub fn candidate(&self) -> &Project {
        &self.candidate
    }
    /// Explicitly selected sheets, in stable identity order.
    pub fn sheets(&self) -> &[SheetId] {
        &self.sheets
    }
    /// Documents whose saved defaults are explicitly adopted.
    pub fn documents(&self) -> &[DrawingDocumentId] {
        &self.documents
    }
    pub(crate) fn commands(&self) -> Vec<Command> {
        self.commands.clone()
    }
}

/// Review an exact saved family and complete selected-sheet variant mapping without mutation.
/// Changed inherited assignments become explicit pins; document/default choices and unselected
/// sheets stay unchanged. Equal effective pins preserve inheritance and redo. Paper is resolved
/// from the target, while sheet values, placements, source geometry and electrical state survive.
/// # Errors
/// Rejects empty selections, foreign definitions, absent/retained variants and invalid candidates.
pub fn preview_template_adoption(
    session: &Session,
    body: Arc<TemplateRevision>,
    mappings: TemplateAdoptionMappings,
) -> Result<TemplateAdoptionPreview, TemplateAdoptionError> {
    preview_template_adoption_scope(session, body, mappings, BTreeMap::new())
}

/// Review selected document defaults together with every inheriting sheet's explicit variant.
/// Explicit sheet overrides remain pinned unless separately selected. Assignment snapshots are
/// installed atomically so changing a default cannot expose mismatched intermediate paper.
/// # Errors
/// Rejects omitted inheritors, foreign definitions, missing variants and invalid candidates.
pub fn preview_template_adoption_scope(
    session: &Session,
    body: Arc<TemplateRevision>,
    mappings: TemplateAdoptionMappings,
    documents: BTreeMap<DrawingDocumentId, TemplateVariantId>,
) -> Result<TemplateAdoptionPreview, TemplateAdoptionError> {
    preview_template_adoption_fields(session, body, mappings, documents, BTreeMap::new())
}
/// Review document/sheet adoption and explicit semantic field values in one atomic candidate.
/// Unmatched source values remain on their sheets, including fields removed from the new schema.
/// # Errors
/// Rejects incomplete inheritor/variant maps, invalid typed values, ambiguous copies and missing
/// required values. No state or history changes until the captured proposal is committed.
pub fn preview_template_adoption_fields(
    session: &Session,
    body: Arc<TemplateRevision>,
    mappings: TemplateAdoptionMappings,
    documents: BTreeMap<DrawingDocumentId, TemplateVariantId>,
    values: BTreeMap<SheetId, Vec<crate::TemplateFieldValueMapping>>,
) -> Result<TemplateAdoptionPreview, TemplateAdoptionError> {
    if values.keys().any(|id| !mappings.contains_key(id)) {
        return Err(TemplateAdoptionError::Mapping);
    }
    if mappings.is_empty() && documents.is_empty() {
        return Err(TemplateAdoptionError::Empty);
    }
    let project = session.project();
    let mut candidate = project.clone();
    let import = Command::InsertTemplateRevision(body.clone());
    import.apply(&mut candidate)?;
    let mut assignments = project.template_assignments();
    let reference = |variant| TemplateVariantRef {
        definition: body.reference().definition,
        revision: body.reference().revision,
        variant,
    };
    for (id, variant) in &documents {
        let owner = project
            .drawing_document(*id)
            .ok_or(TemplateAdoptionError::Document(*id))?;
        if !matches!(owner.default_template, SheetTemplate::Saved(p) if p.definition == body.reference().definition)
        {
            return Err(TemplateAdoptionError::Document(*id));
        }
        let target = candidate
            .saved_template(reference(*variant))
            .map_err(ModelError::from)?;
        if !target.allows_new_assignments() {
            return Err(ModelError::from(TemplateAssignmentError::Retained).into());
        }
        for sheet in project.sheets_in_document(*id).map_err(ModelError::from)? {
            if sheet.template.is_none() && !mappings.contains_key(&sheet.id) {
                return Err(TemplateAdoptionError::MissingInheritor(sheet.id));
            }
        }
        assignments
            .documents
            .iter_mut()
            .find(|(doc, _)| doc == id)
            .expect("complete assignments")
            .1 = SheetTemplate::Saved(reference(*variant));
    }
    for (id, variant) in &mappings {
        let old = project.sheet(*id).ok_or(SheetError::Missing(*id))?;
        let owner_id = project.sheet_document(*id).expect("validated owner");
        let owner = project.drawing_document(owner_id).expect("validated owner");
        let current = project.sheet_template_pin(old, owner.default_template);
        if current.is_none_or(|pin| pin.definition != body.reference().definition) {
            return Err(TemplateAdoptionError::Lineage(*id));
        }
        let pin = reference(*variant);
        let target = candidate.saved_template(pin).map_err(ModelError::from)?;
        if current != Some(pin) && !target.allows_new_assignments() {
            return Err(ModelError::from(TemplateAssignmentError::Retained).into());
        }
        let row = assignments
            .sheets
            .iter_mut()
            .find(|row| row.sheet == *id)
            .expect("complete assignments");
        if old.template.is_none()
            && let Some(default_variant) = documents.get(&owner_id)
        {
            row.inherited_variant = if old.inherited_variant.is_some() || variant != default_variant
            {
                Some(*variant)
            } else {
                None
            };
        } else if current != Some(pin) {
            row.template = Some(SheetTemplate::Saved(pin));
            row.inherited_variant = None;
        }
        row.paper = target.layout().paper().clone();
        crate::template_field_mapping::map_values(
            project,
            old,
            current.expect("checked lineage"),
            target,
            values.get(id).map(Vec::as_slice).unwrap_or_default(),
            row,
        )?;
    }
    let assign = Command::TemplateAssignments(assignments);
    assign.apply(&mut candidate)?;
    let commands = vec![import, assign];
    candidate.validate()?;
    Ok(TemplateAdoptionPreview {
        revision: session.revision(),
        candidate,
        sheets: mappings.into_keys().collect(),
        documents: documents.into_keys().collect(),
        commands,
    })
}

/// Template update validation failed without changing project state or history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TemplateAdoptionError {
    /// At least one existing sheet must be explicitly selected.
    Empty,
    /// A field mapping is repeated, unresolved or names an unselected/foreign target.
    Mapping,
    /// A required target value must be supplied explicitly before adopting.
    Required {
        /// Sheet whose target schema requires the entry.
        sheet: SheetId,
        /// Required semantic field.
        field: TemplateFieldId,
    },
    /// A document default is absent or belongs to a different definition.
    Document(DrawingDocumentId),
    /// Changing a document default requires an explicit mapping for every inheriting sheet.
    MissingInheritor(SheetId),
    /// A selected sheet does not use the chosen definition.
    Lineage(SheetId),
    /// Assignment, immutable body or complete candidate validation failed.
    Model(ModelError),
}
impl From<ModelError> for TemplateAdoptionError {
    fn from(value: ModelError) -> Self {
        Self::Model(value)
    }
}
impl From<SheetError> for TemplateAdoptionError {
    fn from(value: SheetError) -> Self {
        Self::Model(value.into())
    }
}
impl fmt::Display for TemplateAdoptionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Mapping => {
                f.write_str("Choose one valid source or value for each mapped target field")
            }
            Self::Required { sheet, field } => write!(
                f,
                "Required field {field} on sheet {sheet} needs a value before adoption"
            ),
            Self::Document(id) => write!(
                f,
                "Document {id} does not use this saved template definition"
            ),
            Self::MissingInheritor(id) => write!(
                f,
                "Include inheriting sheet {id} and choose its target variant"
            ),
            Self::Empty => f.write_str("Select at least one sheet to update"),
            Self::Lineage(id) => write!(
                f,
                "Sheet {id} does not use the selected template definition"
            ),
            Self::Model(e) => e.fmt(f),
        }
    }
}
impl Error for TemplateAdoptionError {}
