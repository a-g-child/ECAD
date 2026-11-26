//! Retained all-view electrical review, with guarded lifecycle and closed atomic dispatch.
use crate::{
    controller::{DesktopBridge, input_id},
    dto::*,
    termination_rows::*,
};
use ecad_app::*;
use ecad_domain::*;
use std::collections::BTreeMap;
fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("termination", e)
}
impl DesktopBridge {
    pub(crate) fn guard_termination_request(&self, request: &Request) -> Result<(), BridgeError> {
        if self.termination_review.is_some()
            && !matches!(
                request,
                Request::Termination { .. }
                    | Request::Snapshot {}
                    | Request::Action { .. }
                    | Request::Key { .. }
                    | Request::DrawingActions { .. }
                    | Request::Inspect { .. }
            )
        {
            return Err(error("Finish or cancel the wire endpoint review first"));
        }
        Ok(())
    }
    pub(crate) fn begin_termination_review(
        &mut self,
        context: ActionContext,
    ) -> Result<Response, BridgeError> {
        self.require_no_inspector()?;
        if self.has_active_tools()
            || self.templates.active
            || self.symbols.active
            || self.symbol_library.pending
            || self.sheet_tool.preview.is_some()
            || self.templates.pending
        {
            return Err(error("Finish or cancel the active editor operation first"));
        }
        let id = ActionId::new("drawing.conductor.termination").expect("registered");
        if !self
            .registry
            .state(&id, &context, Some(self.document.session()))
            .enabled()
        {
            return Err(error("Select one conductor or its route"));
        }
        let project = self.document.session().project();
        let conductor = termination_selection(project, &context.selection).map_err(error)?;
        let wire = project.conductor(conductor).expect("selection");
        let terminals = project
            .devices()
            .flat_map(|d| d.terminals())
            .map(|t| TerminalRow {
                id: t.id().to_string(),
                label: crate::object_caption::caption(project, ObjectRef::Terminal(t.id())),
            })
            .collect();
        let routes = project
            .drawing()
            .conductor_routes(conductor)
            .map(|r| {
                let view = project
                    .drawing()
                    .views()
                    .find(|v| v.id == r.view)
                    .expect("valid view");
                RouteRow {
                    id: r.id.to_string(),
                    view: r.view.to_string(),
                    label: view.name.clone(),
                    sheets: project
                        .sheets()
                        .iter()
                        .filter(|s| s.placement.as_ref().is_some_and(|p| p.view == r.view))
                        .map(|s| format!("{} · {}", s.number, s.title))
                        .collect(),
                    anchors: r.anchors.map(|a| a.map(|id| id.to_string())),
                    choices: project
                        .drawing()
                        .terminal_anchors()
                        .filter(|a| a.view == r.view)
                        .map(|a| AnchorRow {
                            id: a.id.to_string(),
                            terminal: a.terminal.to_string(),
                            label: format!(
                                "{} · ({}, {}) mm",
                                crate::object_caption::caption(
                                    project,
                                    ObjectRef::Terminal(a.terminal)
                                ),
                                a.position.x as f64 / 1000.0,
                                a.position.y as f64 / 1000.0,
                            ),
                        })
                        .collect(),
                    before: crate::projection::route(project, r),
                    after: None,
                    removed: false,
                }
            })
            .collect();
        let review = ecad_adapters::RandomIds::sheet()
            .map_err(error)?
            .to_string();
        self.termination_review = Some(TerminationReview {
            context,
            row: TerminationRow {
                review,
                token: None,
                conductor: conductor.to_string(),
                endpoints: [
                    wire.endpoint(End::A).map(|t| t.to_string()),
                    wire.endpoint(End::B).map(|t| t.to_string()),
                ],
                terminals,
                routes,
                proposed_end: None,
                proposed_terminal: None,
            },
            serial: 0,
            proposal: None,
        });
        let mut response = self.termination_response();
        response.request = Some("termination_review".into());
        Ok(response)
    }
    fn termination_response(&self) -> Response {
        Response {
            termination: Some(
                self.termination_review
                    .as_ref()
                    .expect("review")
                    .row
                    .clone(),
            ),
            ..Default::default()
        }
    }
    pub(crate) fn termination_request(
        &mut self,
        request: TerminationRequest,
    ) -> Result<Response, BridgeError> {
        match request {
            TerminationRequest::Begin { context } => {
                let context = self.context(context)?;
                self.begin_termination_review(context)
            }
            TerminationRequest::Preview {
                review,
                end,
                terminal,
                routes,
            } => {
                let state = self
                    .termination_review
                    .as_mut()
                    .ok_or_else(|| error("No endpoint review"))?;
                if review != state.row.review {
                    return Err(error("Endpoint review was replaced"));
                }
                state.proposal = None;
                state.row.token = None;
                state.serial = state
                    .serial
                    .checked_add(1)
                    .ok_or_else(|| error("Preview identity exhausted"))?;
                if state.context.revision != Some(self.document.session().revision()) {
                    return Err(error("Project changed during review"));
                }
                let end = match end.as_str() {
                    "A" => End::A,
                    "B" => End::B,
                    _ => return Err(error("Choose end A or B")),
                };
                let terminal = terminal
                    .map(|t| t.parse::<TerminalId>())
                    .transpose()
                    .map_err(error)?;
                let mut choices = BTreeMap::new();
                for r in routes {
                    let route = r.route.parse::<RouteId>().map_err(error)?;
                    let choice = match (r.disposition.as_str(), r.anchor) {
                        ("free", None) => TerminationRouteChoice::Free,
                        ("remove", None) => TerminationRouteChoice::Remove,
                        ("anchor", Some(id)) => {
                            TerminationRouteChoice::Anchor(id.parse().map_err(error)?)
                        }
                        _ => return Err(error("Choose a complete disposition for every route")),
                    };
                    if choices.insert(route, choice).is_some() {
                        return Err(error("Route disposition is duplicated"));
                    }
                }
                let conductor = state.row.conductor.parse().map_err(error)?;
                let preview =
                    preview_termination(self.document.session(), conductor, end, terminal, choices)
                        .map_err(error)?;
                for r in &mut state.row.routes {
                    let route = preview
                        .candidate()
                        .drawing()
                        .route(r.id.parse().map_err(error)?);
                    r.after = route.map(|r| crate::projection::route(preview.candidate(), r));
                    r.removed = route.is_none();
                }
                state.row.proposed_end = Some(if end == End::A { "A" } else { "B" }.into());
                state.row.proposed_terminal = terminal.map(|t| t.to_string());
                state.row.token = Some(state.key());
                state.proposal = Some(preview);
                Ok(self.termination_response())
            }
            TerminationRequest::Commit { token, input } => {
                let input = input_id(&input)?;
                let state = self
                    .termination_review
                    .as_mut()
                    .ok_or_else(|| error("No endpoint review"))?;
                if state.row.token.as_deref() != Some(&token) {
                    return Err(error("Endpoint proposal changed"));
                }
                let proposal = state
                    .proposal
                    .take()
                    .ok_or_else(|| error("Preview all route dispositions first"))?;
                state.row.token = None;
                let state = self.termination_review.take().expect("review");
                let result = self.invoke(ActionInvocation {
                    input_id: input,
                    action: ActionId::new("drawing.conductor.termination").expect("registered"),
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context: state.context.clone(),
                    parameters: ActionParameters::Termination(Box::new(proposal)),
                });
                if result.is_err() {
                    self.termination_review = Some(state);
                }
                result
            }
            TerminationRequest::Cancel { review, .. } => {
                if self
                    .termination_review
                    .as_ref()
                    .is_none_or(|s| s.row.review != review)
                {
                    return Err(error("Endpoint review was replaced"));
                }
                self.termination_review = None;
                Ok(Response {
                    message: Some("Wire endpoint review cancelled".into()),
                    ..Default::default()
                })
            }
        }
    }
}
