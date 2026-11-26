//! Captured template revision reviews retain closed bodies and protect project lifecycle/navigation.
use crate::{
    controller::{DesktopBridge, input_id},
    dto::*,
    template_adoption_rows::*,
};
use ecad_app::*;
use ecad_domain::*;
use std::collections::BTreeMap;

impl DesktopBridge {
    /// Reject delayed direct tool/settings requests before they can replace another retained tool.
    pub(crate) fn guard_template_review_request(
        &self,
        request: &Request,
    ) -> Result<(), BridgeError> {
        if self.template_adoption.is_some()
            && !matches!(
                request,
                Request::TemplateAdoption { .. }
                    | Request::Snapshot {}
                    | Request::Action { .. }
                    | Request::Key { .. }
                    | Request::DrawingActions { .. }
                    | Request::Inspect { .. }
            )
        {
            return Err(error("Finish or cancel the template revision review first"));
        }
        Ok(())
    }
    pub(crate) fn begin_template_adoption(
        &mut self,
        context: ActionContext,
    ) -> Result<Response, BridgeError> {
        self.require_no_inspector()?;
        if self.has_active_tools()
            || self.templates.active
            || self.symbol_library.pending
            || self.templates.pending
            || self.sheet_tool.preview.is_some()
        {
            return Err(error("Finish or cancel the active editor operation first"));
        }
        let catalog = self.saved_template_catalog()?;
        let project = self.document.session().project();
        let scene = self.snapshot().snapshot.expect("snapshot").scene;
        let mut documents = Vec::new();
        for owner in project.drawing_documents() {
            if let SheetTemplate::Saved(pin) = owner.default_template {
                let current = catalog
                    .saved
                    .iter()
                    .find(|r| r.key == SheetTemplate::Saved(pin).key())
                    .ok_or_else(|| error("Current document template is unavailable"))?
                    .clone();
                documents.push(TemplateDocumentRow {
                    id: owner.id.to_string(),
                    label: format!("{} · {}", owner.number, owner.title),
                    current,
                    inheritors: project
                        .sheets_in_document(owner.id)
                        .map_err(error)?
                        .iter()
                        .filter(|s| s.template.is_none())
                        .map(|s| s.id.to_string())
                        .collect(),
                });
            }
        }
        let mut members = Vec::new();
        for sheet in project.sheets() {
            let owner = project
                .drawing_document(project.sheet_document(sheet.id).expect("owner"))
                .expect("owner");
            let Some(pin) = project.sheet_template_pin(sheet, owner.default_template) else {
                continue;
            };
            let current = catalog
                .saved
                .iter()
                .find(|r| r.key == SheetTemplate::Saved(pin).key())
                .ok_or_else(|| error("Current saved template is unavailable"))?
                .clone();
            members.push(TemplateMemberRow {
                document_id: owner.id.to_string(),
                document: format!("{} · {}", owner.number, owner.title),
                inherited: sheet.template.is_none(),
                current,
                before: sheet_preview(project, sheet, &scene)?,
            });
        }
        if members.is_empty() && documents.is_empty() {
            return Err(error("No project sheets use a saved template"));
        }
        let review = ecad_adapters::RandomIds::sheet()
            .map_err(error)?
            .to_string();
        let state = TemplateAdoptionReview {
            context,
            catalog: catalog.token.expect("captured catalogue"),
            scene,
            row: TemplateAdoptionRow {
                documents,
                document_updates: vec![],
                review,
                token: None,
                choices: catalog.saved,
                members,
                updates: vec![],
                drawing_lists: vec![],
                library_error: catalog.library_error,
            },
            proposal: None,
        };
        let mut response = state.response();
        self.template_adoption = Some(state);
        response.snapshot = self.snapshot().snapshot;
        response.request = Some("template_revision_review".into());
        Ok(response)
    }
    pub(crate) fn template_adoption_request(
        &mut self,
        request: TemplateAdoptionRequest,
    ) -> Result<Response, BridgeError> {
        match request {
            TemplateAdoptionRequest::Preview {
                review,
                target,
                mappings,
                documents,
            } => self.preview_template_adoption(&review, &target, mappings, documents),
            TemplateAdoptionRequest::Commit { token, input } => {
                let state = self
                    .template_adoption
                    .as_mut()
                    .ok_or_else(|| error("Open a template revision review first"))?;
                if state.row.token.as_deref() != Some(&token) {
                    return Err(error("Template preview was replaced or invalidated"));
                }
                let preview = state
                    .proposal
                    .take()
                    .ok_or_else(|| error("Preview the template update first"))?;
                state.row.token = None;
                let document_update = !preview.documents().is_empty();
                let state = self.template_adoption.take().expect("checked");
                let result = self.invoke(ActionInvocation {
                    input_id: input_id(&input)?,
                    action: ActionId::new("drawing.templates.update").expect("registered"),
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context: state.context.clone(),
                    parameters: ActionParameters::TemplateAdoption(Box::new(preview)),
                });
                match result {
                    Ok(mut response) => {
                        response.message = Some(if document_update { "Template revision adopted; reviewed document defaults and inheritors updated" } else { "Template revision adopted; other sheets and defaults retain their pins" }.into());
                        Ok(response)
                    }
                    Err(e) => {
                        self.template_adoption = Some(state);
                        Err(e)
                    }
                }
            }
            TemplateAdoptionRequest::Cancel { review, input } => {
                let state = self
                    .template_adoption
                    .as_ref()
                    .filter(|s| s.row.review == review)
                    .ok_or_else(|| error("Template review was replaced or closed"))?;
                let mut context = state.context.clone();
                context.tool_active = true;
                self.invoke(ActionInvocation {
                    input_id: input_id(&input)?,
                    action: ActionId::new("placement.cancel").expect("registered"),
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context,
                    parameters: ActionParameters::None,
                })
            }
        }
    }
    fn preview_template_adoption(
        &mut self,
        review: &str,
        target: &str,
        mappings: Vec<TemplateSheetMapping>,
        documents: Vec<TemplateDocumentMapping>,
    ) -> Result<Response, BridgeError> {
        let state = self
            .template_adoption
            .as_mut()
            .filter(|s| s.row.review == review)
            .ok_or_else(|| error("Template review was replaced or closed"))?;
        state.proposal = None;
        state.row.token = None;
        state.row.updates.clear();
        state.row.document_updates.clear();
        state.row.drawing_lists.clear();
        if state.context.revision != Some(self.document.session().revision()) {
            return Err(error(
                "Project changed; cancel and reopen the revision review",
            ));
        }
        let catalog = state.catalog.clone();
        let Some(SheetTemplate::Saved(pin)) = SheetTemplate::from_key(target) else {
            return Err(error("Select an exact saved revision"));
        };
        let body = self.saved_template_body(Some(&catalog), pin)?;
        let mut values = BTreeMap::new();
        let mut selected = BTreeMap::new();
        for row in mappings {
            if row.variant.trim().is_empty() {
                return Err(error("Choose a target variant for every selected sheet"));
            }
            let id = row.sheet.parse().map_err(error)?;
            let variant = row.variant.parse().map_err(error)?;
            let fields = row
                .values
                .into_iter()
                .map(|f| {
                    Ok(TemplateFieldValueMapping {
                        field: f.field.parse().map_err(error)?,
                        source: f.source.map(|id| id.parse()).transpose().map_err(error)?,
                        value: f.value,
                    })
                })
                .collect::<Result<Vec<_>, BridgeError>>()?;
            values.insert(id, fields);
            if selected.insert(id, variant).is_some() {
                return Err(error("A sheet was selected more than once"));
            }
        }
        let mut owners = BTreeMap::new();
        for row in documents {
            let id = row.document.parse().map_err(error)?;
            let variant = row.variant.parse().map_err(error)?;
            if owners.insert(id, variant).is_some() {
                return Err(error("A document was selected more than once"));
            }
        }
        let proposal = ecad_app::preview_template_adoption_fields(
            self.document.session(),
            body,
            selected,
            owners,
            values,
        )
        .map_err(error)?;
        let candidate = proposal.candidate();
        let project = self.document.session().project();
        let state = self.template_adoption.as_mut().expect("checked");
        state.row.document_updates = proposal
            .documents()
            .iter()
            .map(|id| {
                let owner = candidate.drawing_document(*id).expect("reviewed owner");
                (id.to_string(), owner.default_template.key())
            })
            .collect();
        state.row.updates = proposal
            .sheets()
            .iter()
            .map(|id| {
                sheet_preview(
                    candidate,
                    candidate.sheet(*id).expect("validated"),
                    &state.scene,
                )
            })
            .collect::<Result<_, _>>()?;
        for sheet in candidate.sheets() {
            if let Some(after) = candidate.drawing_list(sheet.id).map_err(error)? {
                let before = project
                    .drawing_list(sheet.id)
                    .map_err(error)?
                    .expect("same role");
                state.row.drawing_lists.push(ListCoverageRow {
                    sheet: sheet.id.to_string(),
                    number: sheet.number.clone(),
                    before_capacity: before.capacity.to_string(),
                    after_capacity: after.capacity.to_string(),
                    remaining: after.remaining.to_string(),
                });
            }
        }
        state.row.token = Some(
            ecad_adapters::RandomIds::sheet()
                .map_err(error)?
                .to_string(),
        );
        state.proposal = Some(proposal);
        Ok(state.response())
    }
}
