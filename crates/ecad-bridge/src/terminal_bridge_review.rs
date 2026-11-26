//! Captured installed-bridge edits with project-wide membership and source access validation.
use crate::{
    controller::{DesktopBridge, input_id},
    dto::*,
    terminal_bridge_rows::*,
};
use ecad_app::*;
use ecad_domain::*;
fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("terminal_bridge", e)
}
fn row(p: &Project, b: &TerminalBridge) -> BridgeBodyRow {
    BridgeBodyRow {
        id: b.id().to_string(),
        subsystem: b.subsystem().map(|s| s.to_string()),
        terminals: b.terminals().map(|t| t.to_string()).collect(),
        pinned: p.terminal_bridge_is_pinned(b.id()).unwrap_or(false),
    }
}
impl DesktopBridge {
    pub(crate) fn guard_terminal_bridge_request(
        &self,
        request: &Request,
    ) -> Result<(), BridgeError> {
        if self.bridge_review.is_some()
            && !matches!(
                request,
                Request::TerminalBridges { .. }
                    | Request::Snapshot {}
                    | Request::Action { .. }
                    | Request::Key { .. }
                    | Request::DrawingActions { .. }
                    | Request::Inspect { .. }
            )
        {
            return Err(error("Finish or cancel terminal bridge review first"));
        }
        Ok(())
    }
    pub(crate) fn begin_terminal_bridges(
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
                &ActionId::new("project.terminal_bridges.edit").expect("registered"),
                &context,
                Some(self.document.session()),
            )
            .enabled()
        {
            return Err(error("Terminal bridge review is unavailable here"));
        }
        let p = self.document.session().project();
        let new_id = ecad_adapters::RandomIds::terminal_bridge().map_err(error)?;
        if p.terminal_bridge(new_id).is_some() {
            return Err(error("Bridge identity collided; start a fresh review"));
        }
        let mut terminals = Vec::new();
        for d in p.devices() {
            for t in d.terminals() {
                terminals.push(BridgeTerminalRow {
                    id: t.id().to_string(),
                    label: format!("{} : {} · {}", d.designation(), t.number(), t.id()),
                    subsystem: d.subsystem().map(|s| s.to_string()),
                    allowed: p.terminal_bridge_terminal_allowed(t.id()).map_err(error)?,
                });
            }
        }
        self.bridge_review = Some(BridgeReview {
            context,
            serial: 0,
            proposal: None,
            row: TerminalBridgeRow {
                review: ecad_adapters::RandomIds::sheet()
                    .map_err(error)?
                    .to_string(),
                token: None,
                new_id: new_id.to_string(),
                bridges: p.terminal_bridges().map(|b| row(p, b)).collect(),
                terminals,
                scopes: p
                    .subsystems()
                    .map(|s| BridgeScopeRow {
                        id: s.id().to_string(),
                        label: format!("{} · {}", s.name(), s.id()),
                    })
                    .collect(),
                change: None,
            },
        });
        let mut response = self.terminal_bridge_response();
        response.request = Some("terminal_bridge_review".into());
        Ok(response)
    }
    fn terminal_bridge_response(&self) -> Response {
        Response {
            terminal_bridges: Some(self.bridge_review.as_ref().expect("review").row.clone()),
            ..Default::default()
        }
    }
    pub(crate) fn terminal_bridge_request(
        &mut self,
        request: TerminalBridgeRequest,
    ) -> Result<Response, BridgeError> {
        match request {
            TerminalBridgeRequest::Begin { context } => {
                let context = self.context(context)?;
                self.begin_terminal_bridges(context)
            }
            TerminalBridgeRequest::Preview { review, edit } => {
                let state = self
                    .bridge_review
                    .as_mut()
                    .ok_or_else(|| error("No terminal bridge review"))?;
                if state.row.review != review {
                    return Err(error("Terminal bridge review was replaced"));
                }
                state.proposal = None;
                state.row.token = None;
                state.row.change = None;
                state.serial = state
                    .serial
                    .checked_add(1)
                    .ok_or_else(|| error("Preview identity exhausted"))?;
                if state.context.revision != Some(self.document.session().revision()) {
                    return Err(error(
                        "The project changed; cancel and start a fresh review",
                    ));
                }
                let edit: BridgeEdit = serde_json::from_value(edit).map_err(error)?;
                let edit = match edit {
                    BridgeEdit::Upsert {
                        id,
                        subsystem,
                        terminals,
                    } => {
                        if id != state.row.new_id && !state.row.bridges.iter().any(|b| b.id == id) {
                            return Err(error("Choose a captured installed bridge or New bridge"));
                        }
                        let body = TerminalBridge::new(
                            id.parse().map_err(error)?,
                            subsystem.map(|s| s.parse()).transpose().map_err(error)?,
                            terminals
                                .into_iter()
                                .map(|t| t.parse())
                                .collect::<Result<Vec<_>, _>>()
                                .map_err(error)?,
                        )
                        .map_err(error)?;
                        if id == state.row.new_id {
                            TerminalBridgeEdit::Insert(body)
                        } else {
                            TerminalBridgeEdit::Replace(body)
                        }
                    }
                    BridgeEdit::Remove { id } => {
                        if !state.row.bridges.iter().any(|b| b.id == id) {
                            return Err(error("Choose a captured installed bridge"));
                        }
                        TerminalBridgeEdit::Remove(id.parse().map_err(error)?)
                    }
                };
                let p = self.document.session().project();
                let proposal =
                    preview_terminal_bridge(self.document.session(), edit).map_err(error)?;
                state.row.change = Some(BridgeChangeRow {
                    before: proposal.before().map(|b| row(p, b)),
                    after: proposal.after().map(|b| row(p, b)),
                });
                state.row.token = Some(state.key());
                state.proposal = Some(proposal);
                Ok(self.terminal_bridge_response())
            }
            TerminalBridgeRequest::Commit { token, input } => {
                let input = input_id(&input)?;
                let state = self
                    .bridge_review
                    .as_mut()
                    .ok_or_else(|| error("No terminal bridge review"))?;
                if state.row.token.as_deref() != Some(&token) {
                    return Err(error("Bridge proposal changed; preview again"));
                }
                let proposal = state
                    .proposal
                    .take()
                    .ok_or_else(|| error("Preview the bridge change first"))?;
                state.row.token = None;
                let state = self.bridge_review.take().expect("review");
                let before = self.document.session().revision();
                let result = self.invoke(ActionInvocation {
                    input_id: input,
                    action: ActionId::new("project.terminal_bridges.edit").expect("registered"),
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context: state.context.clone(),
                    parameters: ActionParameters::TerminalBridge(Box::new(proposal)),
                });
                match result {
                    Ok(mut response) => {
                        response.message = Some(
                            if self.document.session().revision() == before {
                                "Terminal bridge already matches · no document changes"
                            } else {
                                "Terminal bridge change applied · one undo operation"
                            }
                            .into(),
                        );
                        Ok(response)
                    }
                    Err(e) => {
                        self.bridge_review = Some(state);
                        Err(e)
                    }
                }
            }
            TerminalBridgeRequest::Cancel { review, .. } => {
                if self
                    .bridge_review
                    .as_ref()
                    .is_none_or(|s| s.row.review != review)
                {
                    return Err(error("Terminal bridge review was replaced"));
                }
                self.bridge_review = None;
                Ok(Response {
                    message: Some("Terminal bridge review cancelled".into()),
                    ..Default::default()
                })
            }
        }
    }
}
