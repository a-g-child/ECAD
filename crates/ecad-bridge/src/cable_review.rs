//! Project-wide cable review with exact source transfers, lifecycle guards and closed command dispatch.
use crate::{
    cable_rows::*,
    controller::{DesktopBridge, input_id},
    dto::*,
};
use ecad_app::*;
use ecad_domain::*;
use std::collections::BTreeSet;
fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("cables", e)
}
impl DesktopBridge {
    pub(crate) fn guard_cable_request(&self, request: &Request) -> Result<(), BridgeError> {
        if self.cable_review.is_some()
            && !matches!(
                request,
                Request::Cables { .. }
                    | Request::Snapshot {}
                    | Request::Action { .. }
                    | Request::Key { .. }
                    | Request::DrawingActions { .. }
                    | Request::Inspect { .. }
            )
        {
            return Err(error("Finish or cancel the cable review first"));
        }
        Ok(())
    }
    pub(crate) fn begin_cable_review(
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
        let action = ActionId::new("project.cables.edit").expect("registered");
        if !self
            .registry
            .state(&action, &context, Some(self.document.session()))
            .enabled()
        {
            return Err(error("Cable review is unavailable in this context"));
        }
        let p = self.document.session().project();
        let mut endpoints: Vec<_> = p
            .devices()
            .map(|d| EndpointRow {
                id: endpoint_key(CableEndpoint::Device(d.id())),
                label: format!("Device {} · {}", d.designation(), d.id()),
            })
            .collect();
        endpoints.extend(p.subsystems().map(|s| EndpointRow {
            id: endpoint_key(CableEndpoint::Subsystem(s.id())),
            label: format!("Subsystem {} · {}", s.name(), s.id()),
        }));
        let conductors = p
            .conductors()
            .map(|c| {
                let ends = [c.endpoint(End::A), c.endpoint(End::B)];
                CoreRow {
                    physical: c.physical().into(),
                    id: c.id().to_string(),
                    label: format!(
                        "{} → {} · {}",
                        ends[0]
                            .map(|t| crate::termination_rows::terminal_label(p, t))
                            .unwrap_or_else(|| "Free A".into()),
                        ends[1]
                            .map(|t| crate::termination_rows::terminal_label(p, t))
                            .unwrap_or_else(|| "Free B".into()),
                        c.id()
                    ),
                    endpoints: ends.map(|t| t.map(|t| t.to_string())),
                    cable: p.conductor_cable(c.id()).map(|id| id.to_string()),
                    routes: p.drawing().conductor_routes(c.id()).count().to_string(),
                }
            })
            .collect();
        let new_id = ecad_adapters::RandomIds::cable().map_err(error)?;
        if p.cable(new_id).is_some() {
            return Err(error("New cable identity collided; retry the review"));
        }
        let mut terminals = vec![];
        for device in p.devices() {
            for terminal in device.terminals() {
                if !p
                    .terminal_bridge_terminal_allowed(terminal.id())
                    .map_err(error)?
                {
                    continue;
                }
                let mut allowed = vec![endpoint_key(CableEndpoint::Device(device.id()))];
                allowed.extend(
                    p.subsystems()
                        .filter(|s| p.exposes_terminal(s.id(), terminal.id()))
                        .map(|s| endpoint_key(CableEndpoint::Subsystem(s.id()))),
                );
                terminals.push(crate::cable_structure_rows::StructureTerminal {
                    id: terminal.id().to_string(),
                    label: crate::termination_rows::terminal_label(p, terminal.id()),
                    endpoints: allowed,
                });
            }
        }
        let row = CableReviewRow {
            pinned: p
                .instances()
                .flat_map(|b| b.ids().cables.values().map(ToString::to_string))
                .collect(),
            structure_ids: crate::cable_structure_rows::identity_pool(p)?,
            terminals,
            review: ecad_adapters::RandomIds::sheet()
                .map_err(error)?
                .to_string(),
            token: None,
            new_id: new_id.to_string(),
            selected_id: context
                .selection
                .iter()
                .next()
                .filter(|_| context.selection.len() == 1)
                .and_then(|target| match target {
                    ObjectRef::Cable(id) => p.cable(*id).map(|_| id.to_string()),
                    ObjectRef::Route(id) => p
                        .drawing()
                        .route(*id)
                        .and_then(|r| p.conductor_cable(r.conductor))
                        .map(|id| id.to_string()),
                    ObjectRef::Conductor(id) => p.conductor_cable(*id).map(|id| id.to_string()),
                    _ => None,
                }),
            cables: p.cables().map(Into::into).collect(),
            endpoints,
            conductors,
            changes: vec![],
            new_spares: vec![],
        };
        self.cable_review = Some(CableReview {
            context,
            row,
            serial: 0,
            proposal: None,
            preset_cores: Default::default(),
            preset_class: String::new(),
            preset_area: None,
            spare_pool: vec![],
        });
        let mut response = self.cable_response();
        response.request = Some("cable_review".into());
        Ok(response)
    }
    fn cable_response(&self) -> Response {
        Response {
            cables: Some(self.cable_review.as_ref().expect("review").row.clone()),
            ..Default::default()
        }
    }
    pub(crate) fn cable_request(&mut self, request: CableRequest) -> Result<Response, BridgeError> {
        match request {
            CableRequest::Begin { context } => {
                let context = self.context(context)?;
                self.begin_cable_review(context)
            }
            CableRequest::Preview { review, edit } => {
                let state = self
                    .cable_review
                    .as_mut()
                    .ok_or_else(|| error("No cable review"))?;
                if state.row.review != review {
                    return Err(error("Cable review was replaced"));
                }
                state.proposal = None;
                state.row.token = None;
                state.row.changes.clear();
                state.row.new_spares.clear();
                state.serial = state
                    .serial
                    .checked_add(1)
                    .ok_or_else(|| error("Preview identity exhausted"))?;
                if state.context.revision != Some(self.document.session().revision()) {
                    return Err(error("Project changed during cable review"));
                }
                let edit: CableEdit = serde_json::from_value(edit).map_err(error)?;
                let id = match &edit {
                    CableEdit::Upsert { id, .. }
                    | CableEdit::Remove { id }
                    | CableEdit::Structure { id, .. } => id,
                };
                let existing = state.row.cables.iter().any(|c| &c.id == id);
                if !existing && id != &state.row.new_id {
                    return Err(error("Cable identity is outside this captured review"));
                }
                let proposal =
                    match edit {
                        CableEdit::Structure { id, structure } => {
                            let old = state.row.cables.iter().find(|c| c.id == id).ok_or_else(
                                || {
                                    error(
                                        "Create the cable grouping before editing its construction",
                                    )
                                },
                            )?;
                            crate::cable_structure_rows::check_ids(
                                &structure,
                                &old.structure,
                                &state.row.structure_ids,
                            )?;
                            preview_cable_structure(
                                self.document.session(),
                                id.parse().map_err(error)?,
                                structure.try_into()?,
                            )
                            .map_err(error)?
                        }
                        CableEdit::Remove { id } => preview_cable_removal(
                            self.document.session(),
                            id.parse().map_err(error)?,
                        )
                        .map_err(error)?,
                        CableEdit::Upsert {
                            id,
                            designation,
                            endpoints,
                            conductors,
                            transfers,
                            new_spares,
                            physical,
                        } => {
                            let mut cores: Vec<ConductorId> = conductors
                                .iter()
                                .map(|id| id.parse().map_err(error))
                                .collect::<Result<_, _>>()?;
                            let approved: Vec<ConductorId> = transfers
                                .iter()
                                .map(|id| id.parse().map_err(error))
                                .collect::<Result<_, _>>()?;
                            let approved_set: BTreeSet<_> = approved.iter().copied().collect();
                            if approved_set.len() != approved.len() {
                                return Err(error("Transfer approval is duplicated"));
                            }
                            let count = new_spares
                                .as_deref()
                                .unwrap_or("0")
                                .parse::<usize>()
                                .map_err(error)?;
                            if count > MAX_NEW_CABLE_SPARES {
                                return Err(error("Create at most 128 new spare cores per Apply"));
                            }
                            while state.spare_pool.len() < count {
                                let id = ecad_adapters::RandomIds::conductor().map_err(error)?;
                                if self.document.session().project().conductor(id).is_some()
                                    || state.spare_pool.contains(&id)
                                {
                                    return Err(error("Spare identity collided; retry Preview"));
                                }
                                state.spare_pool.push(id);
                            }
                            let spares: BTreeSet<_> =
                                state.spare_pool[..count].iter().copied().collect();
                            cores.extend(spares.iter().copied());
                            let target = Cable::new(
                                id.parse().map_err(error)?,
                                designation,
                                endpoint(&endpoints[0])?,
                                endpoint(&endpoints[1])?,
                                cores,
                            )
                            .map_err(error)?;
                            let target = if let Some(old) =
                                self.document.session().project().cable(target.id())
                            {
                                target.with_connectors([End::A, End::B].map(|e| old.connector(e)))
                            } else {
                                target
                            };
                            let target = if id == state.row.new_id {
                                target
                                    .with_class(state.preset_class.clone())
                                    .map_err(error)?
                            } else {
                                target
                            };
                            let mut values = std::collections::BTreeMap::new();
                            if !existing {
                                for (index, id) in state.spare_pool[..count].iter().enumerate() {
                                    if let Some(mut core) =
                                        state.preset_cores.get(&(index as u16 + 1)).cloned()
                                    {
                                        core.nominal_area = core.nominal_area.or(state.preset_area);
                                        values.insert(*id, core);
                                    }
                                }
                            }
                            for (key, row) in physical {
                                let id = if let Some(slot) = key.strip_prefix("spare:") {
                                    let index = slot
                                        .parse::<usize>()
                                        .ok()
                                        .and_then(|i| i.checked_sub(1))
                                        .filter(|i| *i < count)
                                        .ok_or_else(|| error("Choose a current spare core"))?;
                                    state.spare_pool[index]
                                } else {
                                    key.parse().map_err(error)?
                                };
                                values.insert(id, row.try_into().map_err(error)?);
                            }
                            preview_cable_assignment_with_area(
                                self.document.session(),
                                target,
                                approved_set,
                                spares,
                                if existing { None } else { state.preset_area },
                            )
                            .and_then(|preview| preview.with_core_properties(values))
                            .map_err(error)?
                        }
                    };
                let p = self.document.session().project();
                state.row.changes = proposal
                    .changed()
                    .iter()
                    .map(|id| CableChange {
                        id: id.to_string(),
                        before: p.cable(*id).map(Into::into),
                        after: proposal.candidate().cable(*id).map(Into::into),
                    })
                    .collect();
                state.row.new_spares = proposal.spares().iter().map(|id| id.to_string()).collect();
                state.row.token = Some(state.key());
                state.proposal = Some(proposal);
                Ok(self.cable_response())
            }
            CableRequest::Commit { token, input } => {
                let input = input_id(&input)?;
                let state = self
                    .cable_review
                    .as_mut()
                    .ok_or_else(|| error("No cable review"))?;
                if state.row.token.as_deref() != Some(&token) {
                    return Err(error("Cable proposal changed"));
                }
                let proposal = state
                    .proposal
                    .take()
                    .ok_or_else(|| error("Preview cable changes first"))?;
                state.row.token = None;
                let created = proposal.spares().len();
                let state = self.cable_review.take().expect("review");
                let revision = self.document.session().revision();
                let result = self.invoke(ActionInvocation {
                    input_id: input,
                    action: ActionId::new("project.cables.edit").expect("registered"),
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context: state.context.clone(),
                    parameters: ActionParameters::Cable(Box::new(proposal)),
                });
                match result {
                    Ok(mut r) => {
                        r.message = Some(
                            if self.document.session().revision() == revision {
                                "Cable grouping already matches · no document changes"
                            } else {
                                "Cable changes applied · existing wiring and routes retained"
                            }
                            .into(),
                        );
                        if created > 0 {
                            r.message = Some(format!(
                                "Cable changes applied · {created} new spare conductor(s) created"
                            ));
                        }
                        Ok(r)
                    }
                    Err(e) => {
                        self.cable_review = Some(state);
                        Err(e)
                    }
                }
            }
            CableRequest::Cancel { review, .. } => {
                if self
                    .cable_review
                    .as_ref()
                    .is_none_or(|r| r.row.review != review)
                {
                    return Err(error("Cable review was replaced"));
                }
                self.cable_review = None;
                Ok(Response {
                    message: Some("Cable review cancelled".into()),
                    ..Default::default()
                })
            }
        }
    }
}
