//! Exact review transport and live sheet previews, independent of persistence and authoring drafts.
use crate::{dto::*, project_templates::SavedTemplateRow, sheets::*};
use ecad_app::*;
use ecad_domain::*;
use serde::{Deserialize, Serialize};

/// Operations on one captured project-wide template revision review.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum TemplateAdoptionRequest {
    /// Validate explicit selected-sheet variants against an observed saved revision.
    Preview {
        /// Captured review identity.
        review: String,
        /// Exact saved target key; identifies the complete revision.
        target: String,
        /// Selected sheets and their explicit target variants.
        mappings: Vec<TemplateSheetMapping>,
        /// Explicit document defaults and their chosen default variants.
        #[serde(default)]
        documents: Vec<TemplateDocumentMapping>,
    },
    /// Commit the exact current closed proposal.
    Commit {
        /// Current proposal token.
        token: String,
        /// Shared monotonic input identity.
        input: String,
    },
    /// Cancel only this review, leaving project/history intact.
    Cancel {
        /// Captured review identity.
        review: String,
        /// Shared monotonic input identity.
        input: String,
    },
}
/// One explicitly selected sheet and its target definition-local variant.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TemplateSheetMapping {
    /// Explicit target field values or semantic source copies.
    #[serde(default)]
    pub values: Vec<TemplateFieldMapping>,
    /// Existing project sheet identity.
    pub sheet: String,
    /// Explicit target variant identity; missing variants must be resolved before preview.
    pub variant: String,
}
/// One reviewed document default; every inheriting sheet must also be mapped.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TemplateDocumentMapping {
    /// Existing owning document.
    pub document: String,
    /// Target default variant.
    pub variant: String,
}
/// One explicit semantic copy or literal target value.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TemplateFieldMapping {
    /// Target field identity, never a cell ID.
    pub field: String,
    /// Optional source field in this template definition.
    pub source: Option<String>,
    /// Exact target literal; mutually exclusive with source.
    pub value: Option<String>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct TemplateDocumentRow {
    pub id: String,
    pub label: String,
    pub current: SavedTemplateRow,
    pub inheritors: Vec<String>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct TemplateMemberRow {
    pub document_id: String,
    pub document: String,
    pub inherited: bool,
    pub current: SavedTemplateRow,
    pub before: SheetPreviewRow,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ListCoverageRow {
    pub sheet: String,
    pub number: String,
    pub before_capacity: String,
    pub after_capacity: String,
    pub remaining: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct TemplateAdoptionRow {
    pub documents: Vec<TemplateDocumentRow>,
    pub document_updates: Vec<(String, String)>,
    pub review: String,
    pub token: Option<String>,
    pub choices: Vec<SavedTemplateRow>,
    pub members: Vec<TemplateMemberRow>,
    pub updates: Vec<SheetPreviewRow>,
    pub drawing_lists: Vec<ListCoverageRow>,
    pub library_error: Option<String>,
}
pub(crate) struct TemplateAdoptionReview {
    pub context: ActionContext,
    pub catalog: String,
    pub row: TemplateAdoptionRow,
    pub proposal: Option<TemplateAdoptionPreview>,
    pub scene: Vec<SceneRow>,
}
impl TemplateAdoptionReview {
    pub(crate) fn key(&self) -> String {
        format!("{}:{:?}", self.row.review, self.row.token)
    }
    pub(crate) fn response(&self) -> Response {
        Response {
            template_adoption: Some(self.row.clone()),
            ..Default::default()
        }
    }
}
pub(crate) fn sheet_preview(
    project: &Project,
    sheet: &DrawingSheet,
    scene: &[SceneRow],
) -> Result<SheetPreviewRow, BridgeError> {
    let frame = project.sheet_frame(sheet.id).map_err(error)?;
    let list = project.drawing_list(sheet.id).map_err(error)?;
    let view = sheet.placement.as_ref().map(|p| p.view.to_string());
    Ok(SheetPreviewRow {
        token: String::new(),
        sheet: SheetRow::project(project, sheet),
        frame: crate::frame_rows::FrameRow::new(sheet.id, &frame),
        list: list.as_ref().map(Into::into),
        scene: scene
            .iter()
            .filter(|r| Some(&r.view) == view.as_ref())
            .cloned()
            .collect(),
    })
}
pub(crate) fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("template_update", e)
}
