//! One invocation boundary for every UI surface; commands retain model/history authority.

use crate::*;

/// Serial action boundary; share one instance across native/web/menu surfaces.
/// A host must provide one monotonic ID stream, reusing an ID for duplicate deliveries.
/// Failed attempts also consume IDs so delayed callbacks cannot replay after state changes.
#[derive(Default)]
pub struct ActionDispatcher {
    last_input: Option<InputId>,
}
impl ActionDispatcher {
    /// Record rejected routing attempts too, so a closed target cannot release an input ID.
    pub(crate) fn record_input(&mut self, input: InputId) -> Result<(), InputId> {
        if self.last_input.is_some_and(|previous| input <= previous) {
            return Err(input);
        }
        self.last_input = Some(input);
        Ok(())
    }

    /// Revalidate and execute one invocation using actual commands and document lifecycle.
    /// # Errors
    /// Reports replay/protected/disabled/parameter failures or original model/save errors.
    pub fn invoke<S: VersionedProjectStore>(
        &mut self,
        registry: &ActionRegistry,
        invocation: ActionInvocation,
        mut document: Option<&mut Document<S>>,
    ) -> Result<ActionOutcome, ActionDispatchError<S::Error>> {
        self.record_input(invocation.input_id)
            .map_err(ActionDispatchError::ReplayedInput)?;
        if matches!(
            invocation.source,
            InvocationSource::Keyboard | InvocationSource::NativeAccelerator
        ) && crate::shortcut::protected_focus(&invocation.context)
        {
            return Err(ActionDispatchError::ProtectedInput);
        }
        if invocation.context.editor.is_some()
            && !matches!(
                registry.get(&invocation.action).map(|d| d.handler),
                Some(
                    ActionHandler::DrawingGrid { .. }
                        | ActionHandler::SymbolLibrary(_)
                        | ActionHandler::CableLibrary(_)
                        | ActionHandler::ManufacturerLibrary(_)
                )
            )
        {
            return Err(ActionDispatchError::Disabled(ActionDisabled::NoDocument));
        }
        let state = registry.state(
            &invocation.action,
            &invocation.context,
            document.as_ref().map(|document| document.session()),
        );
        if let Some(reason) = state.disabled {
            return Err(ActionDispatchError::Disabled(reason));
        }
        let definition = registry
            .get(&invocation.action)
            .expect("availability resolved registered action");
        if invocation.repeat && definition.repeat == ActionRepeat::Ignore {
            return Err(ActionDispatchError::RepeatedInput);
        }
        let handler = definition.handler;
        let request = |kind, settings| {
            ActionOutcome::Request(Box::new(ActionRequest {
                action: invocation.action.clone(),
                kind,
                context: invocation.context.clone(),
                settings,
            }))
        };
        match (handler, &invocation.parameters) {
            (
                ActionHandler::Symbol(SymbolOperation::Open | SymbolOperation::New),
                ActionParameters::None,
            ) => {
                return Ok(request(ActionRequestKind::SymbolEditor, None));
            }
            (ActionHandler::TemplateLibrary, ActionParameters::None) => {
                return Ok(request(ActionRequestKind::TemplateLibrary, None));
            }
            (ActionHandler::TemplateLibrary, _) => {
                return Err(ActionDispatchError::WrongParameters);
            }
            (ActionHandler::NewProject, ActionParameters::None) => {
                return Ok(request(ActionRequestKind::NewProject, None));
            }
            (ActionHandler::NewProject, ActionParameters::NewProject { discard }) => {
                return Ok(request(
                    ActionRequestKind::ConfirmNewProject { discard: *discard },
                    None,
                ));
            }
            (ActionHandler::NewProject, _) => return Err(ActionDispatchError::WrongParameters),
            (ActionHandler::OpenProject, ActionParameters::None) => {
                return Ok(request(ActionRequestKind::OpenProject, None));
            }
            (ActionHandler::OpenProject, _) => return Err(ActionDispatchError::WrongParameters),
            (ActionHandler::DrawingGrid { settings }, ActionParameters::None) => {
                return Ok(request(ActionRequestKind::DrawingGrid { settings }, None));
            }
            (ActionHandler::DrawingGrid { .. }, _) => {
                return Err(ActionDispatchError::WrongParameters);
            }
            (ActionHandler::ManufacturerLibrary(op), ActionParameters::None) => {
                return Ok(request(ActionRequestKind::ManufacturerLibrary(op), None));
            }
            (ActionHandler::ManufacturerLibrary(_), _) => {
                return Err(ActionDispatchError::WrongParameters);
            }
            (ActionHandler::CableLibrary(op), ActionParameters::None) => {
                return Ok(request(ActionRequestKind::CableLibrary(op), None));
            }
            (ActionHandler::CableLibrary(_), _) => {
                return Err(ActionDispatchError::WrongParameters);
            }
            (ActionHandler::SymbolLibrary(op), ActionParameters::None) => {
                return Ok(request(ActionRequestKind::SymbolLibrary(op), None));
            }
            (ActionHandler::SymbolLibrary(_), _) => {
                return Err(ActionDispatchError::WrongParameters);
            }
            (ActionHandler::Palette, ActionParameters::None) => {
                return Ok(request(ActionRequestKind::Palette, None));
            }
            (ActionHandler::CancelPlacement, ActionParameters::None) => {
                return Ok(request(ActionRequestKind::CancelPlacement, None));
            }
            (ActionHandler::Palette | ActionHandler::CancelPlacement, _) => {
                return Err(ActionDispatchError::WrongParameters);
            }
            _ => {}
        }
        let document = document
            .as_mut()
            .ok_or(ActionDispatchError::Disabled(ActionDisabled::NoDocument))?;
        let revision = invocation
            .context
            .revision
            .expect("document availability checked revision");
        if matches!(invocation.parameters, ActionParameters::None)
            && let Some(outcome) =
                crate::report_actions::outcome(handler, &invocation, document.session())
                    .map_err(ActionDispatchError::Model)?
        {
            return Ok(outcome);
        }
        let outcome = match (handler, invocation.parameters) {
            (ActionHandler::AdoptTemplateRevision, ActionParameters::None) => {
                request(ActionRequestKind::TemplateAdoption, None)
            }
            (ActionHandler::AdoptTemplateRevision, ActionParameters::TemplateAdoption(preview)) => {
                if preview.revision() != revision {
                    return Err(ActionDispatchError::WrongParameters);
                }
                ActionOutcome::Edited(
                    document
                        .execute_batch(revision, preview.commands())
                        .map_err(ActionDispatchError::Edit)?,
                )
            }
            (ActionHandler::AdoptSymbolRevision, ActionParameters::None) => {
                request(ActionRequestKind::SymbolAdoption, None)
            }
            (ActionHandler::AdoptSymbolRevision, ActionParameters::SymbolAdoption(preview)) => {
                if preview.revision() != revision
                    || Some(preview.view()) != invocation.context.view
                    || preview.selection() != &invocation.context.selection
                {
                    return Err(ActionDispatchError::WrongParameters);
                }
                document
                    .execute_batch(revision, preview.commands())
                    .map_err(ActionDispatchError::Edit)?;
                ActionOutcome::Selection(preview.selection().iter().copied().collect())
            }
            (ActionHandler::ReviewTerminalBridges, ActionParameters::None) => {
                request(ActionRequestKind::TerminalBridges, None)
            }
            (ActionHandler::ReviewTerminalBridges, ActionParameters::TerminalBridge(preview)) => {
                if preview.revision() != revision {
                    return Err(ActionDispatchError::WrongParameters);
                }
                ActionOutcome::Edited(
                    document
                        .execute_batch(revision, preview.commands())
                        .map_err(ActionDispatchError::Edit)?,
                )
            }
            (ActionHandler::CreateJunction, ActionParameters::None) => {
                request(ActionRequestKind::Junction, None)
            }
            (ActionHandler::CreateJunction, ActionParameters::Junction(preview)) => {
                if preview.revision() != revision {
                    return Err(ActionDispatchError::WrongParameters);
                }
                document
                    .execute_batch(revision, preview.commands())
                    .map_err(ActionDispatchError::Edit)?;
                ActionOutcome::Selection(vec![ecad_domain::ObjectRef::Device(
                    preview.device().id(),
                )])
            }
            (ActionHandler::NumberWires, ActionParameters::None) => {
                request(ActionRequestKind::WireNumbering, None)
            }
            (ActionHandler::NumberWires, ActionParameters::WireNumbering(preview)) => {
                if preview.revision() != revision
                    || crate::numbering_selection(
                        document.session().project(),
                        invocation.context.selection.iter().copied(),
                    )
                    .ok()
                    .as_ref()
                        != Some(preview.selection())
                {
                    return Err(ActionDispatchError::WrongParameters);
                }
                ActionOutcome::Edited(
                    document
                        .execute_batch(revision, preview.commands())
                        .map_err(ActionDispatchError::Edit)?,
                )
            }
            (ActionHandler::Ownership(operation), ActionParameters::None) => {
                request(ActionRequestKind::Ownership(operation), None)
            }
            (ActionHandler::Ownership(operation), ActionParameters::ConfirmOwnership) => {
                crate::ownership_actions::commit(document, &invocation.context, operation)?
            }
            (ActionHandler::ReviewSubsystemAdoption, ActionParameters::None) => {
                request(ActionRequestKind::SubsystemAdoption, None)
            }
            (
                ActionHandler::ReviewSubsystemAdoption,
                ActionParameters::SubsystemAdoption(preview),
            ) => {
                if preview.revision() != revision {
                    return Err(ActionDispatchError::WrongParameters);
                }
                ActionOutcome::Edited(
                    preview
                        .commit(document)
                        .map_err(ActionDispatchError::Edit)?,
                )
            }
            (ActionHandler::ReviewCableParts, ActionParameters::None) => {
                request(ActionRequestKind::CableParts, None)
            }
            (ActionHandler::ReviewCableParts, ActionParameters::CablePart(preview)) => {
                if preview.revision() != revision {
                    return Err(ActionDispatchError::WrongParameters);
                }
                ActionOutcome::Edited(
                    preview
                        .commit(document)
                        .map_err(ActionDispatchError::Edit)?,
                )
            }
            (ActionHandler::ReviewManufacturerParts, ActionParameters::None) => {
                request(ActionRequestKind::ManufacturerParts, None)
            }
            (
                ActionHandler::ReviewManufacturerParts,
                ActionParameters::ManufacturerPart(preview),
            ) => {
                if preview.revision() != revision {
                    return Err(ActionDispatchError::WrongParameters);
                }
                ActionOutcome::Edited(
                    preview
                        .commit(document)
                        .map_err(ActionDispatchError::Edit)?,
                )
            }
            (ActionHandler::ReviewConnectionLabels, ActionParameters::None) => {
                request(ActionRequestKind::ConnectionLabels, None)
            }
            (ActionHandler::ReviewConnectionLabels, ActionParameters::ConnectionLabel(preview)) => {
                if preview.revision() != revision {
                    return Err(ActionDispatchError::WrongParameters);
                }
                ActionOutcome::Edited(
                    preview
                        .commit(document)
                        .map_err(ActionDispatchError::Edit)?,
                )
            }
            (ActionHandler::ReviewHierarchy, ActionParameters::None) => {
                request(ActionRequestKind::Hierarchy, None)
            }
            (ActionHandler::HierarchyBack, ActionParameters::None) => {
                request(ActionRequestKind::HierarchyBack, None)
            }
            (ActionHandler::ReviewHierarchy, ActionParameters::Hierarchy(preview)) => {
                if preview.revision() != revision {
                    return Err(ActionDispatchError::WrongParameters);
                }
                ActionOutcome::Edited(
                    document
                        .execute_batch(revision, preview.commands())
                        .map_err(ActionDispatchError::Edit)?,
                )
            }
            (ActionHandler::ReviewCables, ActionParameters::None) => {
                request(ActionRequestKind::Cables, None)
            }
            (ActionHandler::ReviewCables, ActionParameters::Cable(preview)) => {
                if preview.revision() != revision {
                    return Err(ActionDispatchError::WrongParameters);
                }
                document
                    .execute_batch(revision, preview.commands())
                    .map_err(ActionDispatchError::Edit)?;
                ActionOutcome::Selection(
                    if document
                        .session()
                        .project()
                        .cable(preview.target())
                        .is_some()
                    {
                        vec![ecad_domain::ObjectRef::Cable(preview.target())]
                    } else {
                        vec![]
                    },
                )
            }
            (ActionHandler::DrawCable, ActionParameters::None) => {
                request(ActionRequestKind::DrawCable, None)
            }
            (
                ActionHandler::ConvertConnection,
                ActionParameters::ConvertConnection { cable, route, wire },
            ) => {
                let (target, preview) = crate::overview_cable::convert_selected(
                    document.session(),
                    &invocation.context,
                    cable,
                    route,
                    wire,
                )
                .map_err(ActionDispatchError::Model)?;
                document
                    .execute_batch(revision, preview.commands())
                    .map_err(ActionDispatchError::Edit)?;
                ActionOutcome::Selection(vec![target])
            }
            (ActionHandler::Connectors, ActionParameters::None) => {
                request(ActionRequestKind::Connectors, None)
            }
            (ActionHandler::Connectors, ActionParameters::Connector(preview)) => {
                if preview.revision() != revision || Some(preview.view()) != invocation.context.view
                {
                    return Err(ActionDispatchError::WrongParameters);
                }
                document
                    .execute_batch(revision, preview.commands())
                    .map_err(ActionDispatchError::Edit)?;
                ActionOutcome::Selection(invocation.context.selection.iter().copied().collect())
            }
            (ActionHandler::ReviewTermination, ActionParameters::None) => {
                request(ActionRequestKind::Termination, None)
            }
            (ActionHandler::ReviewTermination, ActionParameters::Termination(preview)) => {
                if preview.revision() != revision
                    || crate::termination_selection(
                        document.session().project(),
                        &invocation.context.selection,
                    )
                    .ok()
                        != Some(preview.conductor())
                {
                    return Err(ActionDispatchError::WrongParameters);
                }
                document
                    .execute_batch(revision, preview.commands())
                    .map_err(ActionDispatchError::Edit)?;
                let selection: Vec<_> = invocation
                    .context
                    .selection
                    .iter()
                    .copied()
                    .filter(|target| match target {
                        ecad_domain::ObjectRef::Route(id) => {
                            document.session().project().drawing().route(*id).is_some()
                        }
                        _ => true,
                    })
                    .collect();
                ActionOutcome::Selection(if selection.is_empty() {
                    vec![ecad_domain::ObjectRef::Conductor(preview.conductor())]
                } else {
                    selection
                })
            }
            (ActionHandler::EditRouteSegment, ActionParameters::None) => {
                request(ActionRequestKind::RouteSegment, None)
            }
            (
                ActionHandler::EditRouteSegment,
                parameters @ (ActionParameters::CablePath(_)
                | ActionParameters::RouteSegment(_)
                | ActionParameters::ConnectionSegments(_)),
            ) => crate::path_dispatch::commit(document, &invocation.context, parameters)?,
            (ActionHandler::DeleteDrawing, ActionParameters::RouteCut(preview)) => {
                if preview.revision() != revision
                    || invocation.context.route_segment != Some(preview.index())
                    || invocation.context.selection
                        != [ecad_domain::ObjectRef::Route(preview.route())].into()
                {
                    return Err(ActionDispatchError::WrongParameters);
                }
                document
                    .execute_batch(revision, preview.commands())
                    .map_err(ActionDispatchError::Edit)?;
                ActionOutcome::Selection(preview.selected().to_vec())
            }
            (ActionHandler::CopySelection, ActionParameters::None) => {
                let view = invocation.context.view.expect("validated view");
                let objects = crate::sheet_clipboard::copy_objects(
                    document.session().project(),
                    view,
                    &invocation.context.selection,
                )
                .ok_or(ActionDispatchError::WrongParameters)?;
                document.capture_sheet_clipboard(invocation.input_id, view, objects);
                ActionOutcome::Copied
            }
            (ActionHandler::PasteSelection, ActionParameters::SheetPaste(plan)) => {
                if plan.revision != revision
                    || Some(plan.view) != invocation.context.view
                    || !document
                        .session()
                        .clipboard
                        .as_ref()
                        .is_some_and(|clip| clip.input == plan.copied_at)
                {
                    return Err(ActionDispatchError::WrongParameters);
                }
                document
                    .execute_batch(revision, plan.commands.clone())
                    .map_err(ActionDispatchError::Edit)?;
                document.advance_sheet_clipboard();
                ActionOutcome::Selection(plan.selected.clone())
            }
            (ActionHandler::DeleteDrawing, ActionParameters::None)
                if invocation.context.route_segment.is_some() =>
            {
                request(ActionRequestKind::RouteCut, None)
            }
            (
                ActionHandler::DeleteDrawing | ActionHandler::RemoveDrawing,
                ActionParameters::None,
            ) => {
                let plan = if definition.handler == ActionHandler::RemoveDrawing {
                    crate::drawing_delete_plan
                } else {
                    crate::electrical_delete_plan
                };
                let commands = plan(
                    document.session().project(),
                    invocation.context.view.expect("view"),
                    &invocation.context.selection,
                )
                .map_err(|e| ActionDispatchError::Disabled(ActionDisabled::DrawingDelete(e)))?;
                document
                    .execute_batch(revision, commands)
                    .map_err(ActionDispatchError::Edit)?;
                ActionOutcome::Selection(vec![])
            }
            (ActionHandler::ConnectTerminals, ActionParameters::None) => {
                request(ActionRequestKind::ConnectTerminals, None)
            }
            (ActionHandler::ConnectTerminals, ActionParameters::Connection(preview)) => {
                if preview.revision() != revision || Some(preview.view()) != invocation.context.view
                {
                    return Err(ActionDispatchError::WrongParameters);
                }
                let route = preview.route();
                document
                    .execute_batch(revision, preview.commands())
                    .map_err(ActionDispatchError::Edit)?;
                ActionOutcome::Selection(vec![ecad_domain::ObjectRef::Route(route)])
            }
            (ActionHandler::Editor(operation), ActionParameters::None) => {
                request(ActionRequestKind::Editor(operation), None)
            }
            (ActionHandler::RectangleCorners(tool), ActionParameters::None) => {
                request(ActionRequestKind::RectangleCorners(tool), None)
            }
            (ActionHandler::ModifyLine(op), ActionParameters::None) => {
                request(ActionRequestKind::ModifyLine(op), None)
            }
            (ActionHandler::ModifyLine(op), ActionParameters::LineModification(plan)) => {
                if plan.operation != op
                    || plan.revision != revision
                    || Some(plan.view) != invocation.context.view
                {
                    return Err(ActionDispatchError::WrongParameters);
                }
                let targets = plan
                    .paths()
                    .filter(|path| op != LineOperation::Fillet || path.arc)
                    .map(|path| ecad_domain::ObjectRef::Polyline(path.id))
                    .collect();
                document
                    .execute_batch(revision, plan.commands())
                    .map_err(ActionDispatchError::Edit)?;
                ActionOutcome::Selection(targets)
            }
            (ActionHandler::RepeatShape, ActionParameters::None) => {
                request(ActionRequestKind::RepeatShape, None)
            }
            (ActionHandler::CameraViews, ActionParameters::None) => {
                request(ActionRequestKind::CameraViews, None)
            }
            (ActionHandler::AppearanceSettings, ActionParameters::None) => {
                request(ActionRequestKind::AppearanceSettings, None)
            }
            (ActionHandler::RibbonSettings, ActionParameters::None) => {
                request(ActionRequestKind::RibbonSettings, None)
            }
            (ActionHandler::WorkspaceLayout(layout), ActionParameters::None) => {
                request(ActionRequestKind::WorkspaceLayout(layout), None)
            }
            (ActionHandler::ToggleExplorer, ActionParameters::None) => {
                request(ActionRequestKind::ToggleExplorer, None)
            }
            (ActionHandler::ToggleProperties, ActionParameters::None) => {
                request(ActionRequestKind::ToggleProperties, None)
            }
            (ActionHandler::ExplorerPages, ActionParameters::None) => {
                request(ActionRequestKind::ExplorerPages, None)
            }
            (ActionHandler::ExplorerElectrical, ActionParameters::None) => {
                request(ActionRequestKind::ExplorerElectrical, None)
            }
            (ActionHandler::CopySheet, ActionParameters::None) => {
                let page = crate::CopiedPage::capture(
                    document.session().project(),
                    invocation
                        .context
                        .sheet
                        .ok_or(ActionDispatchError::WrongParameters)?,
                )
                .ok_or(ActionDispatchError::WrongParameters)?;
                document.copy_page(page);
                ActionOutcome::PageCopied
            }
            (ActionHandler::PlaceGlobalLabel, ActionParameters::None) => {
                request(ActionRequestKind::PlaceGlobalLabel, None)
            }
            (
                ActionHandler::PlaceGlobalLabel,
                ActionParameters::PlaceNamedLabel(id, label, new_name),
            ) => {
                if Some(label.view) != invocation.context.view
                    || document
                        .session()
                        .project()
                        .global_labels()
                        .contains_key(&id)
                {
                    return Err(ActionDispatchError::WrongParameters);
                }
                let mut commands = vec![];
                if let Some(name) = new_name {
                    if document
                        .session()
                        .project()
                        .named_nets()
                        .contains_key(&label.net)
                    {
                        return Err(ActionDispatchError::WrongParameters);
                    }
                    commands.push(Command::NamedNet(label.net, Some(name)));
                }
                commands.push(Command::GlobalLabel(id, Some(label)));
                ActionOutcome::Edited(
                    document
                        .execute_batch(revision, commands)
                        .map_err(ActionDispatchError::Edit)?,
                )
            }
            (ActionHandler::NamedNets, ActionParameters::None) => {
                request(ActionRequestKind::NamedNets, None)
            }
            (ActionHandler::NamedNets, ActionParameters::GlobalLabel(id, label, new_name)) => {
                let project = document.session().project();
                let labels = project.global_labels();
                let mut commands = Vec::new();
                if let Some(name) = new_name {
                    let target = label.ok_or(ActionDispatchError::WrongParameters)?;
                    if project.named_nets().contains_key(&target.net) {
                        return Err(ActionDispatchError::WrongParameters);
                    }
                    commands.push(Command::NamedNet(target.net, Some(name)));
                }
                commands.push(Command::GlobalLabel(id, label));
                if let Some(old) = labels.get(&id)
                    && label.is_none_or(|next| next.net != old.net)
                    && !labels
                        .iter()
                        .any(|(other, placed)| *other != id && placed.net == old.net)
                {
                    commands.push(Command::NamedNet(old.net, None));
                }
                ActionOutcome::Edited(
                    document
                        .execute_batch(revision, commands)
                        .map_err(ActionDispatchError::Edit)?,
                )
            }
            (ActionHandler::NamedNets, ActionParameters::NamedNet(id, name)) => {
                ActionOutcome::Edited(
                    document
                        .execute(revision, Command::NamedNet(id, name))
                        .map_err(ActionDispatchError::Edit)?,
                )
            }
            (ActionHandler::NewSheetFolder, ActionParameters::None) => {
                request(ActionRequestKind::NewSheetFolder, None)
            }
            (ActionHandler::RemoveSheetFolder, ActionParameters::None) => {
                request(ActionRequestKind::RemoveSheetFolder, None)
            }
            (ActionHandler::MoveSheetFolder, ActionParameters::None) => {
                request(ActionRequestKind::MoveSheetFolder, None)
            }
            (ActionHandler::RenameSheet, ActionParameters::None) => {
                request(ActionRequestKind::RenameSheet, None)
            }
            (ActionHandler::DeleteSheet, ActionParameters::None) => {
                let sheet = invocation
                    .context
                    .sheet
                    .ok_or(ActionDispatchError::WrongParameters)?;
                ActionOutcome::Edited(
                    document
                        .execute(revision, Command::Sheet(SheetCommand::Remove(sheet)))
                        .map_err(ActionDispatchError::Edit)?,
                )
            }
            (ActionHandler::DuplicateSheet, ActionParameters::None) => {
                request(ActionRequestKind::DuplicateSheet, None)
            }
            (ActionHandler::PasteSheet, ActionParameters::None) => {
                request(ActionRequestKind::PasteSheet, None)
            }
            (ActionHandler::NewSheet(kind), ActionParameters::None) => {
                request(ActionRequestKind::NewSheet(kind), None)
            }
            (ActionHandler::FitDrawing, ActionParameters::None) => {
                request(ActionRequestKind::FitDrawing, None)
            }
            (ActionHandler::Undo, ActionParameters::None) => {
                ActionOutcome::Edited(document.undo(revision).map_err(ActionDispatchError::Edit)?)
            }
            (ActionHandler::Redo, ActionParameters::None) => {
                ActionOutcome::Edited(document.redo(revision).map_err(ActionDispatchError::Edit)?)
            }
            (ActionHandler::Save, ActionParameters::None) => {
                document.save().map_err(ActionDispatchError::Store)?;
                ActionOutcome::Saved
            }
            (ActionHandler::SelectOther, ActionParameters::None) => {
                request(ActionRequestKind::SelectOther, None)
            }
            (ActionHandler::FindInExplorer, ActionParameters::None) => {
                request(ActionRequestKind::FindInExplorer, None)
            }
            (ActionHandler::LocateOnDrawing, parameters) => request(
                crate::navigation_actions::locate_request(
                    document.session().project(),
                    &invocation.context,
                    parameters,
                )?,
                None,
            ),
            (ActionHandler::Properties, ActionParameters::None) => ActionOutcome::Properties(
                inspect_properties(
                    document.session().project(),
                    invocation.context.selection.iter().map(|t| {
                        document
                            .session()
                            .project()
                            .drawing_property_target(*t, invocation.context.view)
                    }),
                )
                .map_err(ActionDispatchError::Model)?,
            ),
            (
                ActionHandler::MoveSelection
                | ActionHandler::RotateSelection
                | ActionHandler::MirrorSelection
                | ActionHandler::AlignSelection
                | ActionHandler::DistributeSelection,
                parameters,
            ) => crate::layout_dispatch::dispatch(
                handler,
                parameters,
                &invocation.action,
                &invocation.context,
                document,
            )?,
            (ActionHandler::CreateRoute, ActionParameters::Connection(preview)) => {
                if preview.existing_conductor().is_none()
                    || preview.revision() != revision
                    || Some(preview.view()) != invocation.context.view
                {
                    return Err(ActionDispatchError::WrongParameters);
                }
                let route = preview.route();
                let commands = preview.commands();
                if !commands.is_empty() {
                    document
                        .execute_batch(revision, commands)
                        .map_err(ActionDispatchError::Edit)?;
                }
                ActionOutcome::Selection(vec![ecad_domain::ObjectRef::Route(route)])
            }
            (ActionHandler::CreateRoute, ActionParameters::None) => {
                request(ActionRequestKind::RoutePlacement, None)
            }
            (
                ActionHandler::CreateRoute,
                ActionParameters::Route {
                    id,
                    conductor,
                    anchors,
                    points,
                    mode,
                },
            ) => ActionOutcome::Edited(
                document
                    .execute(
                        revision,
                        Command::Route(RouteCommand::Create {
                            id,
                            conductor,
                            anchors,
                            points,
                            mode,
                            view: invocation
                                .context
                                .view
                                .expect("placement availability checked view"),
                        }),
                    )
                    .map_err(ActionDispatchError::Edit)?,
            ),
            (ActionHandler::PlaceSymbol, ActionParameters::None) => {
                request(ActionRequestKind::SymbolPlacement, None)
            }
            (
                ActionHandler::PlaceSymbol,
                ActionParameters::Symbol {
                    body,
                    device,
                    representation,
                },
            ) => {
                if Some(representation.view) != invocation.context.view
                    || (invocation.action.as_str() == "drawing.device.place") != device.is_some()
                    || device
                        .as_ref()
                        .is_some_and(|d| d.id() != representation.device)
                {
                    return Err(ActionDispatchError::WrongParameters);
                }
                let plan = plan_symbol_placement(
                    document.session().project(),
                    body,
                    device,
                    *representation,
                )
                .map_err(ActionDispatchError::Model)?;
                ActionOutcome::Edited(
                    document
                        .execute_batch(revision, plan.commands)
                        .map_err(ActionDispatchError::Edit)?,
                )
            }
            (
                ActionHandler::PlaceSymbol,
                ActionParameters::MappedSymbol {
                    body,
                    device,
                    representation,
                    part,
                },
            ) => {
                if invocation.action.as_str() != "drawing.device.place"
                    || Some(representation.view) != invocation.context.view
                    || device.id() != representation.device
                {
                    return Err(ActionDispatchError::WrongParameters);
                }
                let plan = plan_mapped_symbol_placement(
                    document.session().project(),
                    body,
                    Some(device),
                    *representation,
                    Some(part),
                )
                .map_err(ActionDispatchError::Model)?;
                ActionOutcome::Edited(
                    document
                        .execute_batch(revision, plan.commands)
                        .map_err(ActionDispatchError::Edit)?,
                )
            }
            (ActionHandler::Picture, ActionParameters::None) => {
                request(ActionRequestKind::Picture, None)
            }
            (ActionHandler::Picture, ActionParameters::Picture { target, value }) => {
                use ecad_domain::ObjectRef;
                if target.is_some_and(|id| {
                    invocation.context.selection
                        != std::collections::BTreeSet::from([ObjectRef::Picture(id)])
                }) {
                    return Err(ActionDispatchError::WrongParameters);
                }
                let command = match (target, value) {
                    (None, Some(p)) if Some(p.view) == invocation.context.view => {
                        DrawingCommand::InsertPicture(*p)
                    }
                    (Some(id), Some(p))
                        if id == p.id
                            && Some(p.view) == invocation.context.view
                            && document
                                .session()
                                .project()
                                .drawing()
                                .picture(id)
                                .is_some_and(|old| old.view == p.view) =>
                    {
                        DrawingCommand::ReplacePicture(*p)
                    }
                    (Some(id), None)
                        if document
                            .session()
                            .project()
                            .drawing()
                            .picture(id)
                            .is_some_and(|p| Some(p.view) == invocation.context.view) =>
                    {
                        DrawingCommand::RemovePicture(id)
                    }
                    _ => return Err(ActionDispatchError::WrongParameters),
                };
                ActionOutcome::Edited(
                    document
                        .execute(revision, Command::Drawing(command))
                        .map_err(ActionDispatchError::Edit)?,
                )
            }
            (ActionHandler::CreateLabel, ActionParameters::None) => {
                request(ActionRequestKind::LabelPlacement, None)
            }
            (ActionHandler::CreatePolyline, ActionParameters::None) => {
                request(ActionRequestKind::PolylinePlacement, None)
            }
            (ActionHandler::DrawingDocuments, ActionParameters::None) => {
                request(ActionRequestKind::DrawingDocuments, None)
            }
            (ActionHandler::DrawingDocuments, ActionParameters::DrawingDocument(command)) => {
                ActionOutcome::Edited(
                    document
                        .execute(revision, Command::DrawingDocument(command))
                        .map_err(ActionDispatchError::Edit)?,
                )
            }
            (ActionHandler::Sheets, ActionParameters::None) => {
                request(ActionRequestKind::Sheets, None)
            }
            (ActionHandler::Sheets, ActionParameters::SheetPreview(preview)) => {
                if preview.revision() != revision {
                    return Err(ActionDispatchError::WrongParameters);
                }
                ActionOutcome::Edited(
                    document
                        .execute_batch(revision, preview.commands)
                        .map_err(ActionDispatchError::Edit)?,
                )
            }
            (ActionHandler::Sheets, ActionParameters::Sheet(command)) => ActionOutcome::Edited(
                document
                    .execute(revision, Command::Sheet(command))
                    .map_err(ActionDispatchError::Edit)?,
            ),
            (ActionHandler::CompanyProfiles, ActionParameters::None) => {
                request(ActionRequestKind::CompanyProfiles, None)
            }
            (ActionHandler::ProjectMetadata, ActionParameters::ProfileImport(preview)) => {
                if preview.revision() != revision {
                    return Err(ActionDispatchError::WrongParameters);
                }
                ActionOutcome::Edited(
                    document
                        .execute(revision, Command::ProjectMetadata(preview.proposed))
                        .map_err(ActionDispatchError::Edit)?,
                )
            }
            (ActionHandler::ProjectMetadata, ActionParameters::None) => {
                request(ActionRequestKind::ProjectMetadata, None)
            }
            (
                ActionHandler::ProjectMetadata,
                ActionParameters::ProjectProperties {
                    imports,
                    metadata,
                    templates,
                },
            ) => {
                let mut commands: Vec<_> = imports
                    .into_iter()
                    .map(Command::InsertTemplateRevision)
                    .collect();
                commands.extend([
                    Command::ProjectMetadata(metadata),
                    Command::TemplateDefaults(templates),
                ]);
                ActionOutcome::Edited(
                    document
                        .execute_batch(revision, commands)
                        .map_err(ActionDispatchError::Edit)?,
                )
            }
            (ActionHandler::ProjectMetadata, ActionParameters::ProjectMetadata(values)) => {
                ActionOutcome::Edited(
                    document
                        .execute(revision, Command::ProjectMetadata(values))
                        .map_err(ActionDispatchError::Edit)?,
                )
            }
            (ActionHandler::DrawingSettings, ActionParameters::None) => request(
                ActionRequestKind::DrawingSettings,
                Some(document.session().project().drawing().settings().clone()),
            ),
            (ActionHandler::CreateLabel, ActionParameters::Label { id, text, position }) => {
                ActionOutcome::Edited(
                    document
                        .execute(
                            revision,
                            Command::Drawing(DrawingCommand::CreateLabel {
                                id,
                                text,
                                position,
                                view: invocation
                                    .context
                                    .view
                                    .expect("placement availability checked view"),
                            }),
                        )
                        .map_err(ActionDispatchError::Edit)?,
                )
            }
            (
                ActionHandler::CreatePolyline,
                ActionParameters::Polyline {
                    id,
                    points,
                    ellipse,
                },
            ) => ActionOutcome::Edited(
                document
                    .execute(
                        revision,
                        Command::Drawing(DrawingCommand::CreatePolyline {
                            ellipse,
                            id,
                            points,
                            view: invocation
                                .context
                                .view
                                .expect("placement availability checked view"),
                        }),
                    )
                    .map_err(ActionDispatchError::Edit)?,
            ),
            (ActionHandler::DrawingSettings, ActionParameters::DrawingSettings(settings)) => {
                ActionOutcome::Edited(
                    document
                        .execute(
                            revision,
                            Command::Drawing(DrawingCommand::Settings(settings)),
                        )
                        .map_err(ActionDispatchError::Edit)?,
                )
            }
            _ => return Err(ActionDispatchError::WrongParameters),
        };
        Ok(outcome)
    }
}
