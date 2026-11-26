//! Captured numbering lifecycle, closed previews and the shared registry/dispatcher boundary.
use crate::{
    controller::{DesktopBridge, input_id},
    dto::*,
    wire_numbering_rows::*,
};
use ecad_app::*;
use std::num::NonZeroU64;

fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("numbering", e)
}
fn integer(value: &str) -> Result<u64, BridgeError> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(error(
            "Use positive whole numbers for start and step, and 1–20 for minimum digits",
        ));
    }
    value.parse().map_err(error)
}
impl DesktopBridge {
    pub(crate) fn guard_numbering_request(&self, request: &Request) -> Result<(), BridgeError> {
        if self.numbering_review.is_some()
            && !matches!(
                request,
                Request::WireNumbering { .. }
                    | Request::Snapshot {}
                    | Request::Action { .. }
                    | Request::Key { .. }
                    | Request::DrawingActions { .. }
                    | Request::Inspect { .. }
            )
        {
            return Err(error("Finish or cancel wire numbering first"));
        }
        Ok(())
    }
    pub(crate) fn begin_wire_numbering(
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
                &ActionId::new("project.wires.number").expect("registered"),
                &context,
                Some(self.document.session()),
            )
            .enabled()
        {
            return Err(error(
                "Select real conductors in the Electrical explorer before numbering",
            ));
        }
        let project = self.document.session().project();
        let selection =
            numbering_selection(project, context.selection.iter().copied()).map_err(error)?;
        let rows = selection
            .into_iter()
            .map(|id| NumberingChangeRow {
                conductor: id.to_string(),
                before: project.wire_number(id).map(str::to_owned),
                after: None,
                preserved: false,
                changed: false,
            })
            .collect();
        self.numbering_review = Some(NumberingReview {
            context,
            serial: 0,
            proposal: None,
            row: WireNumberingRow {
                review: ecad_adapters::RandomIds::sheet()
                    .map_err(error)?
                    .to_string(),
                token: None,
                rows,
                changed: "0".into(),
            },
        });
        let mut response = self.numbering_response();
        response.request = Some("wire_numbering_review".into());
        Ok(response)
    }
    fn numbering_response(&self) -> Response {
        Response {
            wire_numbering: Some(self.numbering_review.as_ref().expect("review").row.clone()),
            ..Default::default()
        }
    }
    pub(crate) fn wire_numbering_request(
        &mut self,
        request: WireNumberingRequest,
    ) -> Result<Response, BridgeError> {
        match request {
            WireNumberingRequest::Begin { context } => {
                let context = self.context(context)?;
                self.begin_wire_numbering(context)
            }
            WireNumberingRequest::Preview { review, options } => {
                let state = self
                    .numbering_review
                    .as_mut()
                    .ok_or_else(|| error("No numbering review"))?;
                if state.row.review != review {
                    return Err(error("Numbering review was replaced"));
                }
                state.proposal = None;
                state.row.token = None;
                state.row.changed = "0".into();
                for row in &mut state.row.rows {
                    row.after = None;
                    row.preserved = false;
                    row.changed = false;
                }
                state.serial = state
                    .serial
                    .checked_add(1)
                    .ok_or_else(|| error("Preview identity exhausted"))?;
                if state.context.revision != Some(self.document.session().revision()) {
                    return Err(error(
                        "The project changed; cancel and start a fresh numbering review",
                    ));
                }
                let options: NumberingOptions = serde_json::from_value(options).map_err(error)?;
                let options = WireNumberingOptions {
                    mode: if options.replace_existing {
                        WireNumberingMode::Replace
                    } else {
                        WireNumberingMode::FillUnnumbered
                    },
                    prefix: options.prefix,
                    suffix: options.suffix,
                    start: NonZeroU64::new(integer(&options.start)?)
                        .ok_or_else(|| error("Start must be positive"))?,
                    step: NonZeroU64::new(integer(&options.step)?)
                        .ok_or_else(|| error("Step must be positive"))?,
                    min_digits: u8::try_from(integer(&options.min_digits)?).map_err(error)?,
                };
                let proposal = preview_wire_numbering(
                    self.document.session(),
                    state.context.selection.iter().copied(),
                    &options,
                )
                .map_err(error)?;
                state.row.rows = proposal
                    .rows()
                    .iter()
                    .map(|row| NumberingChangeRow {
                        conductor: row.conductor.to_string(),
                        before: row.before.clone(),
                        after: Some(row.after.clone()),
                        preserved: row.preserved,
                        changed: row.before.as_ref() != Some(&row.after),
                    })
                    .collect();
                state.row.changed = proposal.changed().to_string();
                state.row.token = Some(state.key());
                state.proposal = Some(proposal);
                Ok(self.numbering_response())
            }
            WireNumberingRequest::Commit { token, input } => {
                let input = input_id(&input)?;
                let state = self
                    .numbering_review
                    .as_mut()
                    .ok_or_else(|| error("No numbering review"))?;
                if state.row.token.as_deref() != Some(&token) {
                    return Err(error("Numbering proposal changed; preview again"));
                }
                let proposal = state
                    .proposal
                    .take()
                    .ok_or_else(|| error("Preview numbers first"))?;
                state.row.token = None;
                let state = self.numbering_review.take().expect("review");
                let before = self.document.session().revision();
                let result = self.invoke(ActionInvocation {
                    input_id: input,
                    action: ActionId::new("project.wires.number").expect("registered"),
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context: state.context.clone(),
                    parameters: ActionParameters::WireNumbering(Box::new(proposal)),
                });
                match result {
                    Ok(mut response) => {
                        response.message = Some(
                            if self.document.session().revision() == before {
                                "Wire numbers already match · no document changes"
                            } else {
                                "Wire numbers applied · one undo operation"
                            }
                            .into(),
                        );
                        Ok(response)
                    }
                    Err(e) => {
                        self.numbering_review = Some(state);
                        Err(e)
                    }
                }
            }
            WireNumberingRequest::Cancel { review, .. } => {
                if self
                    .numbering_review
                    .as_ref()
                    .is_none_or(|s| s.row.review != review)
                {
                    return Err(error("Numbering review was replaced"));
                }
                self.numbering_review = None;
                Ok(Response {
                    message: Some("Wire numbering cancelled".into()),
                    ..Default::default()
                })
            }
        }
    }
}
