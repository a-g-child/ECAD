//! Identity-checked hierarchy links and transient return history, separate from project undo.
use crate::{BridgeError, DesktopBridge, Response};
use ecad_app::*;
use ecad_domain::*;
fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("hierarchy_navigation", e)
}
impl DesktopBridge {
    fn hierarchy_navigation_guard(&self) -> Result<(), BridgeError> {
        self.require_no_inspector()?;
        if self.has_active_tools()
            || self.templates.active
            || self.symbols.active
            || self.templates.pending
            || self.sheet_tool.preview.is_some()
            || self.sheet_tool.entry_pending.is_some()
        {
            return Err(error(
                "Finish or cancel the active editor operation before navigating",
            ));
        }
        Ok(())
    }
    pub(crate) fn follow_hierarchy(
        &mut self,
        captured: serde_json::Value,
        kind: &str,
        id: &str,
        sheet: Option<String>,
        route: Option<String>,
        input: String,
    ) -> Result<Response, BridgeError> {
        self.hierarchy_navigation_guard()?;
        let context = self.context(captured)?;
        let source = context
            .sheet
            .ok_or_else(|| error("Open the hierarchy source sheet first"))?;
        let p = self.document.session().project();
        let layout = p
            .hierarchy_drawings()
            .get(&source)
            .ok_or_else(|| error("The source has no hierarchy layout"))?;
        let mut selection = None;
        let target = match kind {
            "detail" => *layout
                .details
                .get(&id.parse().map_err(error)?)
                .ok_or_else(|| error("The detail link is no longer present"))?,
            "continuation" => {
                layout
                    .continuations
                    .get(&id.parse().map_err(error)?)
                    .ok_or_else(|| error("The continuation is no longer present"))?
                    .sheet
            }
            "core" => {
                let conductor: ConductorId = id.parse().map_err(error)?;
                if !layout.cables.keys().any(|c| {
                    p.cable(*c)
                        .is_some_and(|c| c.conductors().any(|c| c == conductor))
                }) {
                    return Err(error("This conductor is not a core of a represented cable"));
                }
                let target: SheetId = sheet
                    .ok_or_else(|| error("Choose an explicit core placement"))?
                    .parse()
                    .map_err(error)?;
                let route: RouteId = route
                    .ok_or_else(|| error("Choose an explicit route placement"))?
                    .parse()
                    .map_err(error)?;
                let view = p
                    .sheet(target)
                    .and_then(|s| s.placement.as_ref())
                    .ok_or_else(|| error("The destination sheet is not placed"))?
                    .view;
                if p.drawing()
                    .route(route)
                    .is_none_or(|r| r.conductor != conductor || r.view != view)
                {
                    return Err(error("The chosen core placement changed"));
                }
                selection = Some(vec![crate::dto::Target::from(ObjectRef::Route(route))]);
                target
            }
            _ => {
                return Err(error(
                    "Choose a detail, continuation or actual core placement",
                ));
            }
        };
        if target == source || p.sheet(target).is_none() {
            return Err(error(
                "The hierarchy destination is missing or is this same sheet",
            ));
        }
        let mut response = self.invoke(ActionInvocation {
            input_id: super::controller::input_id(&input)?,
            action: ActionId::new("workspace.editor.activate").expect("registered"),
            source: InvocationSource::Toolbar,
            repeat: false,
            context,
            parameters: ActionParameters::None,
        })?;
        if self.hierarchy_history.len() == 64 {
            self.hierarchy_history.remove(0);
        }
        self.hierarchy_history.push((source, target));
        // The action snapshot predates this workspace-only history change.
        // Return its updated projection immediately, not on a later resynchronization.
        if let Some(snapshot) = response.snapshot.as_mut() {
            snapshot.hierarchy_trail = self.hierarchy_trail();
        }
        response.request = None;
        response.activate_sheet = Some(target.to_string());
        response.select = selection;
        Ok(response)
    }
    pub(crate) fn return_hierarchy(
        &mut self,
        context: ActionContext,
    ) -> Result<Response, BridgeError> {
        self.hierarchy_navigation_guard()?;
        let (source, target) = *self
            .hierarchy_history
            .last()
            .ok_or_else(|| error("No hierarchy return destination"))?;
        if context.sheet != Some(target)
            || self.document.session().project().sheet(source).is_none()
        {
            return Err(error("The current sheet or return destination changed"));
        }
        self.hierarchy_history.pop();
        let mut r = self.snapshot();
        r.activate_sheet = Some(source.to_string());
        Ok(r)
    }
}

#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct SheetChoice {
    id: String,
    label: String,
}
#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct TrailStep {
    source: Option<SheetChoice>,
    destination: Option<SheetChoice>,
}
impl DesktopBridge {
    pub(crate) fn hierarchy_trail(&self) -> Vec<TrailStep> {
        let choice = |id| {
            self.document
                .session()
                .project()
                .sheet(id)
                .map(|s| SheetChoice {
                    id: s.id.to_string(),
                    label: format!("{} · {}", s.number, s.title),
                })
        };
        self.hierarchy_history
            .iter()
            .map(|(source, target)| TrailStep {
                source: choice(*source),
                destination: choice(*target),
            })
            .collect()
    }
}
