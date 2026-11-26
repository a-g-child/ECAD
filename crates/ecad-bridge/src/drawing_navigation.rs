//! Physical-source destination projections and explicit choices through the registered action.
use crate::{
    controller::{DesktopBridge, input_id},
    dto::*,
    snapshot_rows::Snapshot,
};
use ecad_app::*;
use ecad_domain::{Project, SheetId};
use serde::Serialize;
#[derive(Clone, Debug, Serialize)]
pub(crate) struct DrawingLocationRow {
    pub target: Target,
    pub sheet: String,
    pub view: String,
    pub label: String,
    pub sheet_number: String,
    pub sheet_title: String,
    pub view_name: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct NavigationContext {
    pub revision: Token,
    pub selection: Vec<Target>,
    pub view: Option<String>,
    pub sheet: Option<String>,
    pub focus: &'static str,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct DrawingLocationsRow {
    pub context: NavigationContext,
    pub label: String,
    pub candidates: Vec<DrawingLocationRow>,
}
pub(crate) fn locations(
    project: &Project,
    context: &ActionContext,
    snapshot: &Snapshot,
) -> Result<DrawingLocationsRow, BridgeError> {
    let source = *context
        .selection
        .first()
        .ok_or_else(|| BridgeError::new("navigation", "Missing source"))?;
    let target: Target = source.into();
    let label = snapshot
        .objects
        .iter()
        .find(|row| row.target == target)
        .map(|row| row.label.clone())
        .unwrap_or_else(|| target.kind.clone());
    let candidates = drawing_destinations(project, source)
        .into_iter()
        .map(|destination| {
            let sheet = project
                .sheets()
                .iter()
                .find(|sheet| sheet.id == destination.sheet)
                .expect("attached destination");
            let target: Target = destination.target.into();
            DrawingLocationRow {
                label: snapshot
                    .objects
                    .iter()
                    .find(|row| row.target == target)
                    .map(|row| row.label.clone())
                    .unwrap_or_else(|| target.kind.clone()),
                target,
                sheet: sheet.id.to_string(),
                view: destination.view.to_string(),
                sheet_number: sheet.number.clone(),
                sheet_title: sheet.title.clone(),
                view_name: project
                    .drawing()
                    .view(destination.view)
                    .expect("validated view")
                    .name
                    .clone(),
            }
        })
        .collect();
    Ok(DrawingLocationsRow {
        context: NavigationContext {
            revision: context
                .revision
                .ok_or_else(|| BridgeError::new("navigation", "Missing revision"))?
                .into(),
            selection: vec![target],
            view: context.view.map(|id| id.to_string()),
            sheet: context.sheet.map(|id| id.to_string()),
            focus: if context.focus == ActionFocus::ProjectTree {
                "tree"
            } else {
                "workspace"
            },
        },
        label,
        candidates,
    })
}
impl DesktopBridge {
    pub(crate) fn locate_representation(
        &mut self,
        captured: serde_json::Value,
        target: Target,
        sheet: String,
        input: String,
    ) -> Result<Response, BridgeError> {
        let context = self.context(captured)?;
        let source = *context
            .selection
            .first()
            .ok_or_else(|| BridgeError::new("navigation", "Missing source"))?;
        let target = target.object()?;
        let sheet: SheetId = sheet
            .parse()
            .map_err(|e| BridgeError::new("navigation", e))?;
        let destination = drawing_destinations(self.document.session().project(), source)
            .into_iter()
            .find(|row| row.target == target && row.sheet == sheet)
            .ok_or_else(|| {
                BridgeError::new(
                    "navigation",
                    "This drawing destination does not represent the captured source",
                )
            })?;
        self.invoke(ActionInvocation {
            input_id: input_id(&input)?,
            action: ActionId::new("selection.locate_on_drawing").expect("registered navigation"),
            source: InvocationSource::ContextMenu,
            repeat: false,
            context,
            parameters: ActionParameters::DrawingDestination(destination),
        })
    }
}
