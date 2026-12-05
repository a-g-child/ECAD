//! Construct a validated empty electrical project without IO, session history or demo equipment.
use ecad_domain::*;

/// Build one initial schematic sheet/view as the baseline of a new project.
/// The caller supplies fresh identities. Built-in layouts retain the domain's legacy references;
/// hosts using saved-template authoring must apply their existing preservation/bundling policy
/// before exposing the candidate. This performs no publication, file IO or edits to another session.
/// # Errors
/// Rejects invalid drawing, sheet or project construction without exposing a partial candidate.
pub fn new_project(
    project: ProjectId,
    sheet: SheetId,
    view: ViewId,
) -> Result<Project, ModelError> {
    let mut project = Project::new(project);
    let mut drawing = project.drawing().clone();
    drawing.insert_view(DrawingView {
        id: view,
        name: "Schematic 1".into(),
        overrides: StylePatch::default(),
    })?;
    project.replace_drawing(drawing)?;
    project.insert_sheet(
        DrawingSheet {
            entries: Default::default(),
            id: sheet,
            kind: SheetKind::Schematic,
            number: "1".into(),
            title: "Schematic 1".into(),
            template: Some(SheetTemplate::StandardV1),
            folder: String::new(),
            inherited_variant: None,
            paper: SheetPaper::default(),
            placement: Some(SheetViewPlacement {
                view,
                paper_origin: DrawingPoint {
                    x: 20_000,
                    y: 60_000,
                },
                view_origin: DrawingPoint::default(),
                numerator: 1,
                denominator: 1,
            }),
        },
        0,
    )?;
    project.validate()?;
    Ok(project)
}
