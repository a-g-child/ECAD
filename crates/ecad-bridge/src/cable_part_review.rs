//! Captured cable-part declarations and actual-core bijections; wiring and physical intent stay separate.
use crate::{
    BridgeError, DesktopBridge, Request, Response,
    cable_part_rows::*,
    cable_part_values::*,
    manufacturer_part_values::{error, key},
};
use ecad_adapters::RandomIds;
use ecad_app::*;
use ecad_domain::*;
use std::sync::Arc;
impl DesktopBridge {
    pub(crate) fn guard_cable_part_request(&self, r: &Request) -> Result<(), BridgeError> {
        if self.cable_part_review.is_some()
            && !matches!(
                r,
                Request::CableParts { .. }
                    | Request::Snapshot {}
                    | Request::Action { .. }
                    | Request::Key { .. }
                    | Request::DrawingActions { .. }
                    | Request::Inspect { .. }
            )
        {
            return Err(error("Finish or cancel cable part review first"));
        }
        Ok(())
    }
    pub(crate) fn begin_cable_parts(
        &mut self,
        context: ActionContext,
    ) -> Result<Response, BridgeError> {
        self.require_no_inspector()?;
        if self.has_active_tools()
            || self.templates.active
            || self.symbols.active
            || self.sheet_tool.preview.is_some()
            || self.templates.pending
            || self.symbol_library.pending
        {
            return Err(error("Finish the active editor operation first"));
        }
        if !self
            .registry
            .state(
                &ActionId::new("project.cable_parts.edit").expect("registered"),
                &context,
                Some(self.document.session()),
            )
            .enabled()
        {
            return Err(error("Cable part mapping is unavailable here"));
        }
        let p = self.document.session().project();
        let cables = capture_cables(self.document.session())?;
        let selected_cable = context
            .selection
            .iter()
            .find_map(|o| match o {
                ObjectRef::Cable(id) => Some(*id),
                ObjectRef::Conductor(id) => p.conductor_cable(*id),
                _ => None,
            })
            .map(|id| id.to_string());
        self.cable_part_review = Some(Review {
            context,
            serial: 0,
            proposal: None,
            row: ReviewRow {
                review: RandomIds::sheet().map_err(error)?.to_string(),
                token: None,
                new_part: key(ManufacturerPartRef {
                    definition: RandomIds::manufacturer_part().map_err(error)?,
                    revision: RandomIds::manufacturer_part_revision().map_err(error)?,
                }),
                new_cores: (0..256)
                    .map(|_| RandomIds::part_core().map(|t| t.to_string()).map_err(error))
                    .collect::<Result<_, _>>()?,
                selected_cable,
                cables,
                parts: p.cable_parts().map(|p| PartRow::from(p.as_ref())).collect(),
                draft: None,
                findings: vec![],
                summary: None,
                error: None,
            },
        });
        let mut r = self.cable_part_response();
        r.request = Some("cable_part_review".into());
        Ok(r)
    }
    fn cable_part_response(&self) -> Response {
        Response {
            cable_parts: self.cable_part_review.as_ref().map(|s| s.row.clone()),
            ..Default::default()
        }
    }
    pub(crate) fn cable_part_request(
        &mut self,
        r: crate::CablePartRequest,
    ) -> Result<Response, BridgeError> {
        use crate::CablePartRequest::*;
        match r {
            Begin { context } => {
                let context = self.context(context)?;
                self.begin_cable_parts(context)
            }
            Draft { review, edit } => self.update_cable_part_review(&review, edit, false),
            Preview { review, edit } => self.update_cable_part_review(&review, edit, true),
            Commit { token, input } => {
                let s = self
                    .cable_part_review
                    .as_mut()
                    .ok_or_else(|| error("No cable part review"))?;
                if s.row.token.as_deref() != Some(&token) {
                    return Err(error("Preview the current mapping first"));
                }
                let preview = s
                    .proposal
                    .take()
                    .ok_or_else(|| error("No accepted proposal"))?;
                s.row.token = None;
                let s = self.cable_part_review.take().expect("checked review");
                match self.invoke(ActionInvocation {
                    input_id: crate::controller::input_id(&input)?,
                    action: ActionId::new("project.cable_parts.edit").expect("registered"),
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context: s.context.clone(),
                    parameters: ActionParameters::CablePart(Box::new(preview)),
                }) {
                    Ok(mut r) => {
                        r.message = Some("Cable part mapping review completed".into());
                        Ok(r)
                    }
                    Err(e) => {
                        self.cable_part_review = Some(s);
                        Err(e)
                    }
                }
            }
            Cancel { review, .. } => {
                if self
                    .cable_part_review
                    .as_ref()
                    .is_none_or(|s| s.row.review != review)
                {
                    return Err(error("Cable part review was replaced"));
                }
                self.cable_part_review = None;
                Ok(self.snapshot())
            }
        }
    }
    fn update_cable_part_review(
        &mut self,
        review: &str,
        edit: serde_json::Value,
        preview: bool,
    ) -> Result<Response, BridgeError> {
        let s = self
            .cable_part_review
            .as_mut()
            .ok_or_else(|| error("No cable part review"))?;
        if s.row.review != review {
            return Err(error("Cable part review was replaced"));
        }
        s.proposal = None;
        s.row.token = None;
        s.row.summary = None;
        s.row.error = None;
        s.row.findings.clear();
        s.serial = s
            .serial
            .checked_add(1)
            .ok_or_else(|| error("Preview identity exhausted"))?;
        if edit.to_string().len() > 1_000_000 {
            return Err(error("Cable part draft exceeds its size limit"));
        }
        s.row.draft = Some(edit.clone());
        if !preview {
            return Ok(Response::default());
        }
        let result = prepare(self.document.session(), s, edit);
        match result {
            Ok(proposal) => {
                s.row.token = Some(s.key());
                s.proposal = Some(proposal);
            }
            Err(e) => s.row.error = Some(e.message),
        }
        Ok(self.cable_part_response())
    }
}
fn prepare(
    session: &Session,
    s: &mut Review,
    edit: serde_json::Value,
) -> Result<CablePartPreview, BridgeError> {
    if s.context.revision != Some(session.revision()) {
        return Err(error(
            "Project changed; cancel and reopen cable part review",
        ));
    }
    let edit: Edit = serde_json::from_value(edit).map_err(error)?;
    let d = s
        .row
        .cables
        .iter()
        .find(|d| d.id == edit.cable)
        .ok_or_else(|| error("Choose a captured real cable"))?;
    let cable = edit.cable.parse().map_err(error)?;
    let source = edit
        .source
        .map(|part| {
            if part.key != s.row.new_part
                || part.cores.iter().any(|t| !s.row.new_cores.contains(&t.id))
            {
                return Err(error("New source identities must belong to this review"));
            }
            part.parse().map(Arc::new)
        })
        .transpose()?;
    let state = edit.state.parse()?;
    if let Some(source) = &source
        && state.assignment.as_ref().map(|a| a.part) != Some(source.reference())
    {
        return Err(error(
            "Select the new declaration explicitly before bundling it",
        ));
    }
    let mut candidate = session.project().clone();
    if let Some(p) = &source {
        candidate.insert_cable_part(p.clone()).map_err(error)?;
    }
    let findings = candidate
        .cable_part_findings(cable, &state)
        .map_err(error)?;
    s.row.findings = findings.into_iter().map(finding).collect();
    let before = d
        .state
        .assignment
        .as_ref()
        .and_then(|a| s.row.parts.iter().find(|p| p.key == a.part))
        .map(|p| p.order_code.as_str())
        .unwrap_or("Unassigned");
    let after = state
        .assignment
        .as_ref()
        .and_then(|a| candidate.cable_part(a.part))
        .map(|p| p.content().order_code.as_str())
        .unwrap_or("Unassigned");
    s.row.summary = Some(format!(
        "{}: {before} → {after}. {} · {} compatibility findings",
        d.label,
        if state.assignment.is_none() {
            "Unassigned"
        } else if s.row.findings.is_empty() {
            "Checked declarations"
        } else {
            "Unverified / incompatible declarations"
        },
        s.row.findings.len()
    ));
    if !d.editable {
        return Err(error(
            "Use Make local before changing this source-owned cable",
        ));
    }
    if s.row.findings.iter().any(|f| f.incompatible) {
        return Err(error(
            "Resolve incompatible declarations before applying this mapping",
        ));
    }
    if !s.row.findings.is_empty()
        && !state
            .assignment
            .as_ref()
            .is_some_and(|a| a.allow_unverified)
    {
        return Err(error(
            "Accept the unverified declarations explicitly, or complete the missing requirements and capacities",
        ));
    }
    preview_cable_part(session, source, cable, state).map_err(error)
}
