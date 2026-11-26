//! Retained classified-device authoring, explicit free ends and all-view route approvals.
use crate::{
    controller::{DesktopBridge, input_id},
    dto::*,
    junction_rows::*,
};
use ecad_app::*;
use ecad_domain::*;
use std::collections::BTreeSet;
fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("junction", e)
}
impl DesktopBridge {
    pub(crate) fn guard_junction_request(&self, request: &Request) -> Result<(), BridgeError> {
        if self.junction_review.is_some()
            && !matches!(
                request,
                Request::Junction { .. }
                    | Request::Snapshot {}
                    | Request::Action { .. }
                    | Request::Key { .. }
                    | Request::DrawingActions { .. }
                    | Request::Inspect { .. }
            )
        {
            return Err(error("Finish or cancel junction/splice creation first"));
        }
        Ok(())
    }
    pub(crate) fn begin_junction(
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
        if !self
            .registry
            .state(
                &ActionId::new("project.junctions.create").expect("registered"),
                &context,
                Some(self.document.session()),
            )
            .enabled()
        {
            return Err(error(
                "Junction/splice creation is unavailable in this context",
            ));
        }
        let project = self.document.session().project();
        let mut ends = Vec::new();
        for wire in project.conductors() {
            let pinned = matches!(
                project
                    .property(ObjectRef::Conductor(wire.id()), PropertyId::CoreMark)
                    .map_err(error)?
                    .access,
                PropertyAccess::ReadOnly(_)
            );
            let blocked = if pinned {
                Some("Make this wire local before changing its endpoints".into())
            } else if project.conductor_cable(wire.id()).is_some() {
                Some("Cable cores need a separate cable-end/boundary review".into())
            } else {
                None
            };
            for (end, name) in [(End::A, "a"), (End::B, "b")] {
                if wire.endpoint(end).is_none() {
                    ends.push(JunctionEndRow {
                        conductor: wire.id().to_string(),
                        end: name.into(),
                        label: format!(
                            "{} · end {}",
                            project.wire_number(wire.id()).unwrap_or("Unnumbered wire"),
                            name.to_uppercase()
                        ),
                        blocked: blocked.clone(),
                    });
                }
            }
        }
        let routes = project
            .drawing()
            .routes()
            .map(|r| JunctionRouteRow {
                id: r.id.to_string(),
                conductor: r.conductor.to_string(),
                view: r.view.to_string(),
                view_label: project
                    .drawing()
                    .view(r.view)
                    .map(|v| v.name.clone())
                    .unwrap_or_else(|| r.view.to_string()),
            })
            .collect();
        let subsystems = project
            .subsystems()
            .map(|s| JunctionScopeRow {
                id: s.id().to_string(),
                label: format!("{} · {}", s.name(), s.id()),
            })
            .collect();
        self.junction_review = Some(JunctionReview {
            context,
            serial: 0,
            proposal: None,
            row: JunctionRow {
                review: ecad_adapters::RandomIds::sheet()
                    .map_err(error)?
                    .to_string(),
                token: None,
                device: ecad_adapters::RandomIds::device()
                    .map_err(error)?
                    .to_string(),
                terminal: ecad_adapters::RandomIds::terminal()
                    .map_err(error)?
                    .to_string(),
                ends,
                routes,
                subsystems,
            },
        });
        let mut response = self.junction_response();
        response.request = Some("junction_review".into());
        Ok(response)
    }
    fn junction_response(&self) -> Response {
        Response {
            junction: Some(self.junction_review.as_ref().expect("review").row.clone()),
            ..Default::default()
        }
    }
    pub(crate) fn junction_request(
        &mut self,
        request: JunctionRequest,
    ) -> Result<Response, BridgeError> {
        match request {
            JunctionRequest::Begin { context } => {
                let context = self.context(context)?;
                self.begin_junction(context)
            }
            JunctionRequest::Preview { review, options } => {
                let state = self
                    .junction_review
                    .as_mut()
                    .ok_or_else(|| error("No junction/splice review"))?;
                if state.row.review != review {
                    return Err(error("Junction/splice review was replaced"));
                }
                state.proposal = None;
                state.row.token = None;
                state.serial = state
                    .serial
                    .checked_add(1)
                    .ok_or_else(|| error("Preview identity exhausted"))?;
                if state.context.revision != Some(self.document.session().revision()) {
                    return Err(error(
                        "The project changed; cancel and start a fresh review",
                    ));
                }
                let options: JunctionOptions = serde_json::from_value(options).map_err(error)?;
                let kind = match options.kind {
                    JunctionKind::Junction => DeviceKind::Junction,
                    JunctionKind::Splice => DeviceKind::Splice,
                };
                let mut device = Device::new(
                    state.row.device.parse().map_err(error)?,
                    options.designation,
                    [Terminal::new(
                        state.row.terminal.parse().map_err(error)?,
                        options.terminal_number,
                    )
                    .map_err(error)?],
                )
                .map_err(error)?
                .with_kind(kind);
                if let Some(scope) = options.subsystem {
                    device = device.in_subsystem(scope.parse().map_err(error)?);
                }
                let mut ends = Vec::new();
                for end in options.ends {
                    let captured = state
                        .row
                        .ends
                        .iter()
                        .find(|r| r.conductor == end.conductor && r.end == end.end)
                        .ok_or_else(|| error("Choose a captured free wire end"))?;
                    if let Some(reason) = &captured.blocked {
                        return Err(error(reason));
                    }
                    ends.push(ConductorEnd {
                        conductor: end.conductor.parse().map_err(error)?,
                        end: match end.end.as_str() {
                            "a" => End::A,
                            "b" => End::B,
                            _ => return Err(error("Choose end A or B")),
                        },
                    });
                }
                let mut routes = BTreeSet::new();
                for id in options.remove_routes {
                    if !routes.insert(id.parse().map_err(error)?) {
                        return Err(error("A drawing route was approved twice"));
                    }
                }
                let proposal = preview_junction(self.document.session(), device, ends, routes)
                    .map_err(error)?;
                state.row.token = Some(state.key());
                state.proposal = Some(proposal);
                Ok(self.junction_response())
            }
            JunctionRequest::Commit { token, input } => {
                let input = input_id(&input)?;
                let state = self
                    .junction_review
                    .as_mut()
                    .ok_or_else(|| error("No junction/splice review"))?;
                if state.row.token.as_deref() != Some(&token) {
                    return Err(error("Creation proposal changed; preview again"));
                }
                let proposal = state
                    .proposal
                    .take()
                    .ok_or_else(|| error("Preview creation first"))?;
                state.row.token = None;
                let state = self.junction_review.take().expect("review");
                let result = self.invoke(ActionInvocation {
                    input_id: input,
                    action: ActionId::new("project.junctions.create").expect("registered"),
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context: state.context.clone(),
                    parameters: ActionParameters::Junction(Box::new(proposal)),
                });
                match result {
                    Ok(mut response) => {
                        response.message =
                            Some("Junction/splice created · one undo operation".into());
                        Ok(response)
                    }
                    Err(e) => {
                        self.junction_review = Some(state);
                        Err(e)
                    }
                }
            }
            JunctionRequest::Cancel { review, .. } => {
                if self
                    .junction_review
                    .as_ref()
                    .is_none_or(|s| s.row.review != review)
                {
                    return Err(error("Junction/splice review was replaced"));
                }
                self.junction_review = None;
                Ok(Response {
                    message: Some("Junction/splice creation cancelled".into()),
                    ..Default::default()
                })
            }
        }
    }
}
