//! Retained electrical revision reviews; only captured closed proposals can commit.
use crate::{BridgeError, DesktopBridge, Request, Response, subsystem_adoption_rows::*};
use ecad_adapters::RandomIds;
use ecad_app::*;
use ecad_domain::*;
fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("subsystem_adoption", e)
}
impl DesktopBridge {
    pub(crate) fn guard_subsystem_adoption_request(&self, r: &Request) -> Result<(), BridgeError> {
        if self.subsystem_adoption_review.is_some()
            && !matches!(
                r,
                Request::SubsystemAdoption { .. }
                    | Request::Snapshot {}
                    | Request::Action { .. }
                    | Request::Key { .. }
                    | Request::DrawingActions { .. }
                    | Request::Inspect { .. }
            )
        {
            return Err(error(
                "Finish or cancel the subsystem revision review first",
            ));
        }
        Ok(())
    }
    pub(crate) fn begin_subsystem_adoption(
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
                &ActionId::new("project.subsystems.update").expect("registered"),
                &context,
                Some(self.document.session()),
            )
            .enabled()
        {
            return Err(error("Subsystem revision review is unavailable here"));
        }
        let p = self.document.session().project();
        let sources = p
            .definitions()
            .map(|r| SourceRow {
                key: r.source().to_string(),
                label: format!(
                    "{} · {}",
                    r.content().subsystem(r.root()).expect("root").name(),
                    r.source()
                ),
            })
            .collect();
        let occurrences = p
            .instances()
            .map(|b| (b, false))
            .chain(p.local_origins().map(|b| (b, true)))
            .map(|(b, local)| OccurrenceRow {
                id: b.root().to_string(),
                label: format!(
                    "{} · {}{}",
                    p.subsystem(b.root()).expect("root").name(),
                    b.root(),
                    if local { " · local variant" } else { "" }
                ),
                current: b.source().to_string(),
                local,
                choices: if local {
                    vec![]
                } else {
                    p.definitions()
                        .filter(|r| r.source().definition() == b.source().definition())
                        .map(|r| r.source().to_string())
                        .collect()
                },
            })
            .collect();
        let selected_root = context.selection.iter().find_map(|o| match o {
            ObjectRef::Subsystem(id) => Some(id.to_string()),
            _ => None,
        });
        self.subsystem_adoption_review = Some(Review {
            context,
            serial: 0,
            proposal: None,
            row: ReviewRow {
                review: RandomIds::sheet().map_err(error)?.to_string(),
                token: None,
                selected_root,
                occurrences,
                sources,
                draft: None,
                changes: vec![],
                observations: vec![],
                summary: None,
                error: None,
            },
        });
        let mut r = self.subsystem_adoption_response();
        r.request = Some("subsystem_revision_review".into());
        Ok(r)
    }
    fn subsystem_adoption_response(&self) -> Response {
        Response {
            subsystem_adoption: self
                .subsystem_adoption_review
                .as_ref()
                .map(|s| s.row.clone()),
            ..Default::default()
        }
    }
    pub(crate) fn subsystem_adoption_request(
        &mut self,
        r: crate::SubsystemAdoptionRequest,
    ) -> Result<Response, BridgeError> {
        use crate::SubsystemAdoptionRequest::*;
        match r {
            Begin { context } => {
                let context = self.context(context)?;
                self.begin_subsystem_adoption(context)
            }
            Draft { review, edit } => self.update_subsystem_adoption_review(&review, edit, false),
            Preview { review, edit } => self.update_subsystem_adoption_review(&review, edit, true),
            Commit { token, input } => {
                let s = self
                    .subsystem_adoption_review
                    .as_mut()
                    .ok_or_else(|| error("No subsystem revision review"))?;
                if s.row.token.as_deref() != Some(&token) {
                    return Err(error("Preview the current revision first"));
                }
                let preview = s
                    .proposal
                    .take()
                    .ok_or_else(|| error("No accepted proposal"))?;
                s.row.token = None;
                let s = self
                    .subsystem_adoption_review
                    .take()
                    .expect("checked review");
                match self.invoke(ActionInvocation {
                    input_id: crate::controller::input_id(&input)?,
                    action: ActionId::new("project.subsystems.update").expect("registered"),
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context: s.context.clone(),
                    parameters: ActionParameters::SubsystemAdoption(Box::new(preview)),
                }) {
                    Ok(mut r) => {
                        r.message = Some("Subsystem revision review completed".into());
                        Ok(r)
                    }
                    Err(e) => {
                        self.subsystem_adoption_review = Some(s);
                        Err(e)
                    }
                }
            }
            Cancel { review, .. } => {
                if self
                    .subsystem_adoption_review
                    .as_ref()
                    .is_none_or(|s| s.row.review != review)
                {
                    return Err(error("Subsystem revision review was replaced"));
                }
                self.subsystem_adoption_review = None;
                Ok(self.snapshot())
            }
        }
    }
    fn update_subsystem_adoption_review(
        &mut self,
        review: &str,
        edit: serde_json::Value,
        preview: bool,
    ) -> Result<Response, BridgeError> {
        let s = self
            .subsystem_adoption_review
            .as_mut()
            .ok_or_else(|| error("No subsystem revision review"))?;
        if s.row.review != review {
            return Err(error("Subsystem revision review was replaced"));
        }
        s.proposal = None;
        s.row.token = None;
        s.row.summary = None;
        s.row.error = None;
        s.row.changes.clear();
        s.row.observations.clear();
        s.serial = s
            .serial
            .checked_add(1)
            .ok_or_else(|| error("Preview identity exhausted"))?;
        if edit.to_string().len() > 1_000_000 {
            return Err(error("Subsystem revision draft exceeds its size limit"));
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
        Ok(self.subsystem_adoption_response())
    }
}
fn prepare(
    session: &Session,
    s: &mut Review,
    edit: serde_json::Value,
) -> Result<SubsystemAdoptionPreview, BridgeError> {
    if s.context.revision != Some(session.revision()) {
        return Err(error(
            "Project changed; cancel and reopen the revision review",
        ));
    }
    let edit: Edit = serde_json::from_value(edit).map_err(error)?;
    let occurrence = s
        .row
        .occurrences
        .iter()
        .find(|r| r.id == edit.root)
        .ok_or_else(|| error("Choose a captured occurrence"))?;
    if occurrence.local {
        return Err(error(
            "Local variants require an explicit merge; this review cannot overwrite them",
        ));
    }
    if !occurrence.choices.contains(&edit.target) {
        return Err(error(
            "Choose a captured revision from this occurrence's lineage",
        ));
    }
    let p = session.project();
    let root = edit.root.parse().map_err(error)?;
    let target = p
        .definitions()
        .find(|r| r.source().to_string() == edit.target)
        .ok_or_else(|| error("Captured source is unavailable"))?;
    let current = p
        .definition(
            p.instance(root)
                .ok_or_else(|| error("The occurrence is no longer pinned"))?
                .source(),
        )
        .expect("pin source");
    s.row.changes = crate::subsystem_adoption_values::changes(current, target);
    s.row.summary = Some(format!(
        "{}: {} → {} · {} source changes. The occurrence name and parent stay unchanged.",
        occurrence.label,
        occurrence.current,
        edit.target,
        s.row.changes.len()
    ));
    let ids = RandomIds::instance_ids(target, InstanceLimits::default()).map_err(error)?;
    let proposal = preview_subsystem_adoption(
        session,
        root,
        target.source(),
        ids,
        InstanceLimits::default(),
    )
    .map_err(error)?;
    s.row.observations =
        crate::subsystem_adoption_observations::observations(p, proposal.candidate(), root)?;
    Ok(proposal)
}
