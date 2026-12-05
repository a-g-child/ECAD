//! One captured hierarchy authoring review; no scene or name lookup commits electrical edits.
use crate::{BridgeError, DesktopBridge, Response, hierarchy_rows::*};
use ecad_app::*;
use ecad_domain::*;
fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("hierarchy", e)
}
impl DesktopBridge {
    pub(crate) fn begin_hierarchy(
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
                &ActionId::new("project.hierarchy.edit").expect("registered"),
                &context,
                Some(self.document.session()),
            )
            .enabled()
        {
            return Err(error("Hierarchy review is unavailable in this context"));
        }
        let p = self.document.session().project();
        let row = ReviewRow {
            review: ecad_adapters::RandomIds::sheet()
                .map_err(error)?
                .to_string(),
            token: None,
            selected_object: context
                .selection
                .iter()
                .copied()
                .next()
                .filter(|_| context.selection.len() == 1)
                .map(Into::into),
            selected_sheet: context.sheet.map(|s| s.to_string()),
            new_subsystem: ecad_adapters::RandomIds::subsystem()
                .map_err(error)?
                .to_string(),
            new_port: ecad_adapters::RandomIds::interface_port()
                .map_err(error)?
                .to_string(),
            subsystems: p
                .subsystems()
                .map(|s| Choice {
                    id: s.id().to_string(),
                    label: s.name().into(),
                    scope: s.parent().map(|s| s.to_string()),
                })
                .collect(),
            devices: p
                .devices()
                .map(|d| Choice {
                    id: d.id().to_string(),
                    label: d.designation().into(),
                    scope: d.subsystem().map(|s| s.to_string()),
                })
                .collect(),
            terminals: p
                .devices()
                .flat_map(|d| {
                    d.terminals().map(move |t| Choice {
                        id: t.id().to_string(),
                        label: format!("{}:{}", d.designation(), t.number()),
                        scope: d.subsystem().map(|s| s.to_string()),
                    })
                })
                .collect(),
            ports: p
                .ports()
                .map(|p| PortChoice {
                    id: p.id().to_string(),
                    label: p.name().into(),
                    subsystem: p.subsystem().to_string(),
                    terminal: p.terminal().to_string(),
                })
                .collect(),
            sheets: p
                .sheets()
                .iter()
                .map(|s| SheetChoice {
                    id: s.id.to_string(),
                    label: format!("{} · {}", s.number, s.title),
                    schematic: s.kind == SheetKind::Schematic && s.placement.is_some(),
                })
                .collect(),
            layouts: LayoutRow::from_project(p),
            candidate: None,
            summary: None,
            cable_choices: p
                .cables()
                .map(|c| (c.id().to_string(), c.designation().into()))
                .collect(),
        };
        if p.subsystem(row.new_subsystem.parse().map_err(error)?)
            .is_some()
            || p.port(row.new_port.parse().map_err(error)?).is_some()
        {
            return Err(error("Hierarchy identity collision; retry review"));
        }
        self.hierarchy_review = Some(Review {
            context,
            row,
            serial: 0,
            proposal: None,
        });
        Ok(self.hierarchy_response())
    }
    fn hierarchy_response(&self) -> Response {
        Response {
            request: Some("hierarchy_review".into()),
            hierarchy: self.hierarchy_review.as_ref().map(|s| s.row.clone()),
            ..Response::default()
        }
    }
    pub(crate) fn hierarchy_request(
        &mut self,
        request: crate::HierarchyRequest,
    ) -> Result<Response, BridgeError> {
        match request {
            crate::HierarchyRequest::Begin { context } => {
                let ctx = self.context(context)?;
                self.begin_hierarchy(ctx)
            }
            crate::HierarchyRequest::Follow {
                context,
                kind,
                id,
                sheet,
                route,
                input,
            } => self.follow_hierarchy(context, &kind, &id, sheet, route, input),
            crate::HierarchyRequest::Preview { review, edit } => {
                let state = self
                    .hierarchy_review
                    .as_mut()
                    .ok_or_else(|| error("No hierarchy review"))?;
                if state.row.review != review {
                    return Err(error("Hierarchy review was replaced"));
                }
                state.proposal = None;
                state.row.token = None;
                state.row.candidate = None;
                state.row.summary = None;
                state.serial = state
                    .serial
                    .checked_add(1)
                    .ok_or_else(|| error("Preview counter exhausted"))?;
                if state.context.revision != Some(self.document.session().revision()) {
                    return Err(error("Project changed; cancel and reopen hierarchy review"));
                }
                let edit: Edit = serde_json::from_value(edit).map_err(error)?;
                let (edit,summary)=match edit {
                    Edit::Layout{layout}=>{let summary=format!("Replace hierarchy layout on sheet {} · exact before/after positions and links below",layout.sheet);(layout_edit(layout)?,summary)}
                    Edit::RemoveLayout{sheet}=>(HierarchyEdit::Drawings([(sheet.parse().map_err(error)?,None)].into()),"Remove only this sheet's hierarchy drawing and links".into()),
                    Edit::Subsystem{name,parent}=>(HierarchyEdit::CreateSubsystem(Subsystem::new(state.row.new_subsystem.parse().map_err(error)?,name,parent.map(|s|s.parse().map_err(error)).transpose()?).map_err(error)?),"Create one real functional subsystem; no devices or wires are copied".into()),
                    Edit::Port{name,subsystem,terminal}=>(HierarchyEdit::ExposePort(InterfacePort::new(state.row.new_port.parse().map_err(error)?,subsystem.parse().map_err(error)?,name,terminal.parse().map_err(error)?).map_err(error)?),"Expose the selected existing terminal; no connection point is duplicated".into()),
                    Edit::RemovePort{port}=>(HierarchyEdit::RemovePort(port.parse().map_err(error)?),"Remove only the selected unreferenced interface".into()),
                    Edit::MoveDevice{device,subsystem}=>(HierarchyEdit::MoveDevice(device.parse().map_err(error)?,subsystem.map(|s|s.parse().map_err(error)).transpose()?),"Move electrical containment only; validate every interface, cable and drawing reference".into()),
                };
                let proposal = preview_hierarchy(self.document.session(), edit).map_err(error)?;
                state.row.candidate = Some(LayoutRow::from_project(proposal.candidate()));
                state.row.summary = Some(summary);
                state.row.token = Some(state.key());
                state.proposal = Some(proposal);
                Ok(self.hierarchy_response())
            }
            crate::HierarchyRequest::Commit { token, input } => {
                let state = self
                    .hierarchy_review
                    .as_mut()
                    .ok_or_else(|| error("No hierarchy review"))?;
                if state.row.token.as_deref() != Some(&token) {
                    return Err(error("Preview the current hierarchy edit first"));
                }
                let proposal = state
                    .proposal
                    .take()
                    .ok_or_else(|| error("Preview required"))?;
                state.row.token = None;
                let state = self.hierarchy_review.take().expect("checked review");
                let before = self.document.session().revision();
                let result = self.invoke(ActionInvocation {
                    input_id: super::controller::input_id(&input)?,
                    action: ActionId::new("project.hierarchy.edit").expect("registered"),
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context: state.context.clone(),
                    parameters: ActionParameters::Hierarchy(Box::new(proposal)),
                });
                match result {
                    Ok(mut r) => {
                        r.message = Some(
                            if self.document.session().revision() == before {
                                "Hierarchy already matches · no document changes"
                            } else {
                                "Hierarchy edit applied · one exact undo operation"
                            }
                            .into(),
                        );
                        Ok(r)
                    }
                    Err(e) => {
                        self.hierarchy_review = Some(state);
                        Err(e)
                    }
                }
            }
            crate::HierarchyRequest::Cancel { review, .. } => {
                if self
                    .hierarchy_review
                    .as_ref()
                    .is_none_or(|s| s.row.review != review)
                {
                    return Err(error("Hierarchy review was replaced"));
                }
                self.hierarchy_review = None;
                Ok(self.snapshot())
            }
        }
    }
}
