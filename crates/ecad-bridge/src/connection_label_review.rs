//! One retained, revision-bound connector/profile/import review with no derived-value mutation.
use crate::{
    BridgeError, DesktopBridge, Response, connection_label_rows::*,
    connector_profile_rows::ProfileRow,
};
use ecad_adapters::RandomIds;
use ecad_app::*;
use ecad_domain::*;
impl DesktopBridge {
    pub(crate) fn guard_connection_label_request(
        &self,
        r: &crate::Request,
    ) -> Result<(), BridgeError> {
        if self.connection_label_review.is_some()
            && !matches!(
                r,
                crate::Request::ConnectionLabels { .. }
                    | crate::Request::Snapshot {}
                    | crate::Request::Action { .. }
                    | crate::Request::Key { .. }
                    | crate::Request::DrawingActions { .. }
                    | crate::Request::Inspect { .. }
            )
        {
            return Err(error("Finish or cancel connection label review first"));
        }
        Ok(())
    }
    pub(crate) fn begin_connection_labels(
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
        let action = ActionId::new("project.connection_labels.edit").expect("registered");
        if !self
            .registry
            .state(&action, &context, Some(self.document.session()))
            .enabled()
        {
            return Err(error("Connection label authoring is unavailable here"));
        }
        let p = self.document.session().project();
        let device_names = crate::connection_label_scene::device_references(p);
        let reference = ConnectorProfileRef {
            definition: RandomIds::connector_profile().map_err(error)?,
            revision: RandomIds::connector_profile_revision().map_err(error)?,
        };
        let row = ReviewRow {
            draft: None,
            review: RandomIds::sheet().map_err(error)?.to_string(),
            token: None,
            selected_sheet: context.sheet.map(|s| s.to_string()),
            selected_device: context.selection.iter().find_map(|o| {
                match o {
                    ObjectRef::Device(d) => Some(*d),
                    ObjectRef::Symbol(id) => p.symbol_representation(*id).map(|r| r.device),
                    ObjectRef::Terminal(t) => p.terminal_owner(*t),
                    _ => None,
                }
                .map(|d| d.to_string())
            }),
            new_label: RandomIds::connection_label().map_err(error)?.to_string(),
            new_device: RandomIds::device().map_err(error)?.to_string(),
            new_profile: profile_key(reference),
            contacts: (0..128)
                .map(|_| RandomIds::contact().map(|c| c.to_string()).map_err(error))
                .collect::<Result<_, _>>()?,
            sheets: p
                .sheets()
                .iter()
                .filter(|s| s.kind == SheetKind::Schematic && s.placement.is_some())
                .map(|s| Choice {
                    id: s.id.to_string(),
                    label: format!("{} · {}", s.number, s.title),
                })
                .collect(),
            devices: p
                .devices()
                .map(|d| DeviceChoice {
                    id: d.id().to_string(),
                    label: device_names[&d.id()].clone(),
                    terminals: d
                        .terminals()
                        .map(|t| Choice {
                            id: t.id().to_string(),
                            label: t.number().into(),
                        })
                        .collect(),
                })
                .collect(),
            profiles: p
                .connector_profiles()
                .map(|v| ProfileRow::from(v.as_ref()))
                .collect(),
            labels: p.connection_labels().map(Into::into).collect(),
            text_preset: (&p.drawing().settings().text_creation).into(),
            stroke_preset: (&p.drawing().settings().stroke_creation).into(),
            styles: p
                .drawing()
                .styles()
                .map(|s| {
                    (
                        s.id().to_string(),
                        s.name().into(),
                        match s.role() {
                            DrawingRole::Text => "text",
                            DrawingRole::Stroke => "stroke",
                        }
                        .into(),
                    )
                })
                .collect(),
            diagnostics: vec![],
            unapplied: vec![],
            presentation: None,
            candidate_profile: None,
            candidate: None,
            summary: None,
        };
        if p.connection_label(row.new_label.parse().map_err(error)?)
            .is_some()
            || p.device(row.new_device.parse().map_err(error)?).is_some()
            || p.connector_profile(reference).is_some()
        {
            return Err(error("Identity collision; reopen the review"));
        }
        self.connection_label_review = Some(Review {
            context,
            row,
            serial: 0,
            terminals: (0..128)
                .map(|_| RandomIds::terminal().map_err(error))
                .collect::<Result<_, _>>()?,
            proposal: None,
        });
        Ok(self.connection_label_response())
    }
    fn connection_label_response(&self) -> Response {
        Response {
            request: Some("connection_labels_review".into()),
            connection_labels: self.connection_label_review.as_ref().map(|s| s.row.clone()),
            ..Default::default()
        }
    }
    pub(crate) fn connection_label_request(
        &mut self,
        r: crate::ConnectionLabelRequest,
    ) -> Result<Response, BridgeError> {
        match r {
            crate::ConnectionLabelRequest::Begin { context } => {
                let context = self.context(context)?;
                self.begin_connection_labels(context)
            }
            crate::ConnectionLabelRequest::Preview { review, edit } => {
                let s = self
                    .connection_label_review
                    .as_mut()
                    .ok_or_else(|| error("No connection label review"))?;
                if s.row.review != review {
                    return Err(error("Connection label review was replaced"));
                }
                s.row.draft = Some(edit.clone());
                s.proposal = None;
                s.row.token = None;
                s.row.candidate = None;
                s.row.candidate_profile = None;
                s.row.summary = None;
                s.row.diagnostics.clear();
                s.row.unapplied.clear();
                s.row.presentation = None;
                s.serial = s
                    .serial
                    .checked_add(1)
                    .ok_or_else(|| error("Preview counter exhausted"))?;
                if s.context.revision != Some(self.document.session().revision()) {
                    return Err(error("Project changed; reopen connection label review"));
                }
                let (edit, summary) = match serde_json::from_value::<Edit>(edit).map_err(error)? {
                    Edit::Profile { profile } => {
                        if profile.key != s.row.new_profile {
                            return Err(error("Profile edits create a new immutable local copy"));
                        }
                        let profile = profile.parse()?;
                        s.row.candidate_profile = Some((&profile).into());
                        (
                            ConnectionLabelEdit::Profile(std::sync::Arc::new(profile)),
                            "Bundle a new immutable local profile; existing labels remain pinned"
                                .into(),
                        )
                    }
                    Edit::Import {
                        text,
                        micrometres_per_unit,
                    } => {
                        let import = ecad_adapters::import_connector_document(
                            &text,
                            profile_ref(&s.row.new_profile)?,
                            micrometres_per_unit.parse().map_err(error)?,
                        )
                        .map_err(error)?;
                        s.row.diagnostics = import.diagnostics;
                        s.row.unapplied = import
                            .assignments
                            .into_iter()
                            .map(|a| (a.contact.to_string(), a.label, a.colour))
                            .collect();
                        s.row.presentation = import.presentation;
                        s.row.candidate_profile = Some((&import.profile).into());
                        (ConnectionLabelEdit::Profile(std::sync::Arc::new(import.profile)),"Import geometry only; assignment text, colours and presentation remain unapplied review data".into())
                    }
                    Edit::Device {
                        designation,
                        contacts,
                    } => {
                        let count: usize = contacts.parse().map_err(error)?;
                        if !(1..=128).contains(&count) {
                            return Err(error("Choose 1–128 real connector terminals"));
                        }
                        let terminals = s
                            .terminals
                            .iter()
                            .take(count)
                            .enumerate()
                            .map(|(i, id)| Terminal::new(*id, (i + 1).to_string()))
                            .collect::<Result<Vec<_>, _>>()
                            .map_err(error)?;
                        (
                            ConnectionLabelEdit::Device(
                                Device::new(
                                    s.row.new_device.parse().map_err(error)?,
                                    designation,
                                    terminals,
                                )
                                .map_err(error)?,
                            ),
                            format!(
                                "Create one real device with {count} terminals; no wires or label mappings are inferred"
                            ),
                        )
                    }
                    Edit::Label { label } => {
                        if label.id != s.row.new_label
                            && !s.row.labels.iter().any(|l| l.id == label.id)
                        {
                            return Err(error("Label identity was not captured by this review"));
                        }
                        (ConnectionLabelEdit::Label(label.parse()?),"Place/update one representation; live electrical fields remain read-only".into())
                    }
                    Edit::Remove { id } => {
                        if !s.row.labels.iter().any(|l| l.id == id) {
                            return Err(error("Choose a captured label to remove"));
                        }
                        (ConnectionLabelEdit::Remove(id.parse().map_err(error)?),"Remove only this label; keep its real device, terminals, wires and profile".into())
                    }
                };
                let proposal =
                    preview_connection_label(self.document.session(), edit).map_err(error)?;
                // Projection reads the complete candidate; only the closed proposal can commit.
                let candidate = Session::new(proposal.candidate().clone());
                s.row.candidate = Some(crate::connection_label_scene::scenes(&candidate));
                s.row.summary = Some(summary);
                s.row.token = Some(s.key());
                s.proposal = Some(proposal);
                Ok(self.connection_label_response())
            }
            crate::ConnectionLabelRequest::Commit { token, input } => {
                let s = self
                    .connection_label_review
                    .as_mut()
                    .ok_or_else(|| error("No connection label review"))?;
                if s.row.token.as_deref() != Some(&token) {
                    return Err(error("Preview the current edit first"));
                }
                let proposal = s.proposal.take().ok_or_else(|| error("Preview required"))?;
                s.row.token = None;
                let s = self.connection_label_review.take().expect("checked review");
                match self.invoke(ActionInvocation {
                    input_id: super::controller::input_id(&input)?,
                    action: ActionId::new("project.connection_labels.edit").expect("registered"),
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context: s.context.clone(),
                    parameters: ActionParameters::ConnectionLabel(Box::new(proposal)),
                }) {
                    Ok(mut r) => {
                        r.message = Some(
                            "Connection label/profile edit applied · exact undo available".into(),
                        );
                        Ok(r)
                    }
                    Err(e) => {
                        self.connection_label_review = Some(s);
                        Err(e)
                    }
                }
            }
            crate::ConnectionLabelRequest::Cancel { review, .. } => {
                if self
                    .connection_label_review
                    .as_ref()
                    .is_none_or(|s| s.row.review != review)
                {
                    return Err(error("Connection label review was replaced"));
                }
                self.connection_label_review = None;
                Ok(self.snapshot())
            }
        }
    }
}
