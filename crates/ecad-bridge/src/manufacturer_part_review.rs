//! Retained manufacturer mapping reviews; explicit declarations never mutate wiring or drawings.
use crate::{
    BridgeError, DesktopBridge, Request, Response, manufacturer_part_rows::*,
    manufacturer_part_values::*,
};
use ecad_adapters::RandomIds;
use ecad_app::*;
use ecad_domain::*;
use std::sync::Arc;
impl DesktopBridge {
    pub(crate) fn guard_manufacturer_part_request(&self, r: &Request) -> Result<(), BridgeError> {
        if self.part_review.is_some()
            && !matches!(
                r,
                Request::ManufacturerParts { .. }
                    | Request::Snapshot {}
                    | Request::Action { .. }
                    | Request::Key { .. }
                    | Request::DrawingActions { .. }
                    | Request::Inspect { .. }
            )
        {
            return Err(error("Finish or cancel manufacturer part review first"));
        }
        Ok(())
    }
    pub(crate) fn begin_manufacturer_parts(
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
                &ActionId::new("project.manufacturer_parts.edit").expect("registered"),
                &context,
                Some(self.document.session()),
            )
            .enabled()
        {
            return Err(error("Manufacturer mapping is unavailable here"));
        }
        let mut catalogue = self.manufacturer_review_sources();
        let p = self.document.session().project();
        for (_, binding) in p.part_reference_mappings() {
            if binding
                .connections
                .keys()
                .any(|id| matches!(id, PartConnectionRef::Catalogue(_)))
            {
                catalogue
                    .records
                    .insert(key(binding.mapping.part), (&binding.record()).into());
            }
        }
        let names = crate::connection_label_scene::device_references(p);
        let report = DeviceBomReport::from_session(self.document.session()).map_err(error)?;
        let devices = report
            .rows()
            .iter()
            .map(|r| DeviceRow {
                mapping: crate::manufacturer_part_graph::reference_mapping(p, &context, r.device),
                symbol: crate::manufacturer_part_graph::device_symbol(p, &context, r.device),
                id: r.device.to_string(),
                label: names[&r.device].clone(),
                terminals: p
                    .device(r.device)
                    .expect("report device")
                    .terminals()
                    .map(|t| (t.id().to_string(), t.number().into()))
                    .collect(),
                editable: p
                    .property(ObjectRef::Device(r.device), PropertyId::Designation)
                    .is_ok_and(|o| o.access == PropertyAccess::Editable),
                state: {
                    let port = crate::manufacturer_part_graph::device_symbol(p, &context, r.device)
                        .and_then(|s| s.connector)
                        .and_then(|id| id.parse().ok())
                        .and_then(|connector| {
                            p.connector(ConnectorRef {
                                device: r.device,
                                connector,
                            })
                        })
                        .filter(|g| !g.standalone);
                    if let Some(port) = port {
                        (&DevicePartState {
                            requirements: Default::default(),
                            assignment: port.part.map(|part| PartAssignment {
                                selection_only: true,
                                part,
                                terminals: Default::default(),
                                allow_unverified: true,
                            }),
                        })
                            .into()
                    } else {
                        (&r.state).into()
                    }
                },
                status: match r.status {
                    DevicePartStatus::Unassigned => "Unassigned",
                    DevicePartStatus::CheckedDeclarations => "Checked declarations",
                    DevicePartStatus::Unverified => "Unverified",
                }
                .into(),
            })
            .collect();
        let selected_device = context
            .selection
            .iter()
            .find_map(|o| match o {
                ObjectRef::Device(d) => Some(*d),
                ObjectRef::Terminal(t) => p.terminal_owner(*t),
                ObjectRef::Symbol(id) => p.symbol_representation(*id).map(|r| r.device),
                _ => None,
            })
            .map(|d| d.to_string());
        self.part_review = Some(Review {
            context,
            serial: 0,
            proposal: None,
            catalogue_sources: catalogue.bodies.clone(),
            row: ReviewRow {
                catalogue_series: catalogue.catalogue_series,
                catalogue_numbers: catalogue.catalogue_numbers,
                mappings: catalogue.mappings,
                connections: p
                    .manufacturer_parts()
                    .chain(catalogue.bodies.iter())
                    .map(|part| {
                        let record = catalogue
                            .records
                            .get(&key(part.reference()))
                            .cloned()
                            .map(|r| r.parse())
                            .transpose()?
                            .unwrap_or_default();
                        Ok((
                            key(part.reference()),
                            crate::part_reference_review::endpoints(part, &record),
                        ))
                    })
                    .collect::<Result<_, BridgeError>>()?,
                review: RandomIds::sheet().map_err(error)?.to_string(),
                token: None,
                new_part: key(ManufacturerPartRef {
                    definition: RandomIds::manufacturer_part().map_err(error)?,
                    revision: RandomIds::manufacturer_part_revision().map_err(error)?,
                }),
                new_contacts: (0..256)
                    .map(|_| {
                        RandomIds::part_terminal()
                            .map(|t| t.to_string())
                            .map_err(error)
                    })
                    .collect::<Result<_, _>>()?,
                selected_device,
                devices,
                parts: p
                    .manufacturer_parts()
                    .map(|p| PartRow::from(p.as_ref()))
                    .chain(catalogue.bodies.iter().map(|p| PartRow::from(p.as_ref())))
                    .collect(),
                catalogue_parts: catalogue
                    .bodies
                    .iter()
                    .map(|p| key(p.reference()))
                    .collect(),
                catalogue_records: catalogue.records,
                catalogue_pictures: catalogue.pictures,
                catalogue_warning: catalogue.warning,
                draft: None,
                findings: vec![],
                summary: None,
                error: None,
            },
        });
        let mut r = self.part_response();
        r.request = Some("manufacturer_part_review".into());
        Ok(r)
    }
    fn part_response(&self) -> Response {
        Response {
            manufacturer_parts: self.part_review.as_ref().map(|s| s.row.clone()),
            ..Default::default()
        }
    }
    pub(crate) fn manufacturer_part_request(
        &mut self,
        r: crate::ManufacturerPartRequest,
    ) -> Result<Response, BridgeError> {
        use crate::ManufacturerPartRequest::*;
        match r {
            Begin { context } => {
                let context = self.context(context)?;
                self.begin_manufacturer_parts(context)
            }
            Draft { review, edit } => self.update_part_review(&review, edit, false),
            Preview { review, edit } => self.update_part_review(&review, edit, true),
            Commit { token, input } => {
                let s = self
                    .part_review
                    .as_mut()
                    .ok_or_else(|| error("No manufacturer review"))?;
                if s.row.token.as_deref() != Some(&token) {
                    return Err(error("Preview the current mapping first"));
                }
                let preview = s
                    .proposal
                    .take()
                    .ok_or_else(|| error("No accepted proposal"))?;
                s.row.token = None;
                let s = self.part_review.take().expect("checked review");
                match self.invoke(ActionInvocation {
                    input_id: crate::controller::input_id(&input)?,
                    action: ActionId::new("project.manufacturer_parts.edit").expect("registered"),
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context: s.context.clone(),
                    parameters: ActionParameters::ManufacturerPart(Box::new(preview)),
                }) {
                    Ok(mut r) => {
                        r.message = Some("Manufacturer mapping review completed".into());
                        Ok(r)
                    }
                    Err(e) => {
                        self.part_review = Some(s);
                        Err(e)
                    }
                }
            }
            Cancel { review, .. } => {
                if self
                    .part_review
                    .as_ref()
                    .is_none_or(|s| s.row.review != review)
                {
                    return Err(error("Manufacturer review was replaced"));
                }
                self.part_review = None;
                Ok(self.snapshot())
            }
        }
    }
    fn update_part_review(
        &mut self,
        review: &str,
        edit: serde_json::Value,
        preview: bool,
    ) -> Result<Response, BridgeError> {
        let s = self
            .part_review
            .as_mut()
            .ok_or_else(|| error("No manufacturer review"))?;
        if s.row.review != review {
            return Err(error("Manufacturer review was replaced"));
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
            return Err(error("Manufacturer draft exceeds its size limit"));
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
        Ok(self.part_response())
    }
}
fn prepare(
    session: &Session,
    s: &mut Review,
    edit: serde_json::Value,
) -> Result<DevicePartPreview, BridgeError> {
    if s.context.revision != Some(session.revision()) {
        return Err(error(
            "Project changed; cancel and reopen manufacturer review",
        ));
    }
    if edit["kind"] == "reference_mapping" {
        return crate::part_reference_review::prepare(session, s, edit);
    }
    let edit: Edit = serde_json::from_value(edit).map_err(error)?;
    let d = s
        .row
        .devices
        .iter()
        .find(|d| d.id == edit.device)
        .ok_or_else(|| error("Choose a captured real device"))?;
    let device = edit.device.parse().map_err(error)?;
    let mut source = edit
        .source
        .map(|part| {
            if part.key != s.row.new_part
                || part
                    .terminals
                    .iter()
                    .any(|t| !s.row.new_contacts.contains(&t.id))
            {
                return Err(error("New source identities must belong to this review"));
            }
            part.parse().map(Arc::new)
        })
        .transpose()?;
    let state = edit.state.parse()?;
    if source.is_none()
        && let Some(assignment) = &state.assignment
        && session
            .project()
            .manufacturer_part(assignment.part)
            .is_none()
    {
        source = s
            .catalogue_sources
            .iter()
            .find(|p| p.reference() == assignment.part)
            .cloned();
    }
    if let Some(source) = &source
        && state.assignment.as_ref().map(|a| a.part) != Some(source.reference())
    {
        return Err(error(
            "Select the new declaration explicitly before bundling it",
        ));
    }
    let mut candidate = session.project().clone();
    if let Some(p) = &source {
        candidate
            .insert_manufacturer_part(p.clone())
            .map_err(error)?;
    }
    let findings = candidate.part_findings(device, &state).map_err(error)?;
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
        .and_then(|a| candidate.manufacturer_part(a.part))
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
            "Use Make local before changing this source-owned device",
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
    preview_device_part(session, source, device, state).map_err(error)
}
