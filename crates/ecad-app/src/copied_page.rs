//! Session-local paper sheet snapshot, independent of the drawing-object clipboard.
use ecad_domain::*;

/// Captured sheet-owned content; electrical objects and the placed view retain their identities.
#[derive(Clone)]
pub struct CopiedPage {
    /// Paper, entries and placement as they were when copied.
    pub sheet: DrawingSheet,
    /// Effective template for preserving the layout when the destination has another default.
    pub template: SheetTemplate,
    /// Sheet-local hierarchy layout and its links.
    pub hierarchy: Option<HierarchyDrawing>,
    /// Sheet-local representations to instantiate with fresh identities.
    pub labels: Vec<ConnectionLabel>,
}
impl CopiedPage {
    /// Capture an existing sheet and its owned records without changing project history.
    pub fn capture(project: &Project, id: SheetId) -> Option<Self> {
        let sheet = project.sheet(id)?;
        let owner = project.drawing_document(project.sheet_document(id)?)?;
        let template = project
            .sheet_template_pin(sheet, owner.default_template)
            .map(SheetTemplate::Saved)
            .unwrap_or(sheet.template.unwrap_or(owner.default_template));
        Some(Self {
            sheet: sheet.clone(),
            template,
            hierarchy: project.hierarchy_drawings().get(&id).cloned(),
            labels: project
                .connection_labels()
                .filter(|label| label.sheet == id)
                .cloned()
                .collect(),
        })
    }
}
