//! Convert shared action results into desktop requests and display projections.
use super::*;
impl DesktopBridge {
    pub(crate) fn outcome(&mut self, outcome: ActionOutcome) -> Result<Response, BridgeError> {
        self.reconcile_symbol_publication();
        let mut response = self.snapshot();
        match outcome {
            ActionOutcome::Selection(targets) => {
                if targets.is_empty() {
                    response.message=Some("Drawing items removed · equipment and conductors retained · one undo operation".into());
                }
                response.select = Some(targets.into_iter().map(Into::into).collect());
            }
            ActionOutcome::PageCopied => {
                response.message =
                    Some("Sheet copied · choose Paste sheet in the Pages tree".into())
            }
            ActionOutcome::Copied => response.message = Some("Selection copied".into()),
            ActionOutcome::Edited(_) => {}
            ActionOutcome::Saved => response.message = Some("Project saved".into()),
            ActionOutcome::Properties(p) => {
                response.properties = Some(properties::inspect(
                    self.document.session().project(),
                    p.objects,
                )?);
            }
            ActionOutcome::Request(r) => {
                if matches!(
                    r.kind,
                    ActionRequestKind::DrawCable | ActionRequestKind::Connectors
                ) {
                    response.drawing_context = Some(DrawingRequestContext {
                        revision: r.context.revision.expect("document action").into(),
                        view: r.context.view.expect("drawing action").to_string(),
                        sheet: r.context.sheet.map(|id| id.to_string()),
                        selection: r
                            .context
                            .selection
                            .iter()
                            .copied()
                            .map(Into::into)
                            .collect(),
                        focus: "canvas",
                    });
                }
                response.request = Some(
                    match r.kind {
                        ActionRequestKind::SelectOther => {
                            response.object_pick = Some(crate::dto::ObjectPickRow {
                                revision: r
                                    .context
                                    .revision
                                    .ok_or_else(|| {
                                        BridgeError::new("pick", "Missing project revision")
                                    })?
                                    .into(),
                                view: r
                                    .context
                                    .view
                                    .ok_or_else(|| {
                                        BridgeError::new("pick", "Missing drawing view")
                                    })?
                                    .to_string(),
                                sheet: r.context.sheet.map(|id| id.to_string()),
                            });
                            return Ok(response);
                        }
                        ActionRequestKind::ChooseDrawingDestination => {
                            response.object_locations = Some(crate::drawing_navigation::locations(
                                self.document.session().project(),
                                &r.context,
                                response.snapshot.as_ref().expect("project snapshot"),
                            )?);
                            return Ok(response);
                        }
                        ActionRequestKind::FindInExplorer
                        | ActionRequestKind::LocateOnDrawing { .. } => {
                            let target = match r.kind {
                                ActionRequestKind::LocateOnDrawing { target, .. } => target,
                                _ => *r.context.selection.first().ok_or_else(|| {
                                    BridgeError::new("navigation", "Missing captured target")
                                })?,
                            };
                            let explorer = matches!(r.kind, ActionRequestKind::FindInExplorer);
                            let sheet = match r.kind {
                                ActionRequestKind::LocateOnDrawing { sheet, .. } => {
                                    Some(sheet.to_string())
                                }
                                _ => None,
                            };
                            response.object_navigation = Some(crate::dto::ObjectNavigationRow {
                                revision: r
                                    .context
                                    .revision
                                    .ok_or_else(|| {
                                        BridgeError::new(
                                            "navigation",
                                            "Missing captured project revision",
                                        )
                                    })?
                                    .into(),
                                target: target.into(),
                                sheet,
                                explorer,
                            });
                            return Ok(response);
                        }
                        ActionRequestKind::ModifyLine(op) => {
                            self.move_serial =
                                self.move_serial.checked_add(1).ok_or_else(|| {
                                    BridgeError::new("line", "Tool identity exhausted")
                                })?;
                            let key = format!("line:{}", self.move_serial);
                            self.line_tool = Some(crate::line_tool::LineTool::new(
                                key.clone(),
                                r.context.clone(),
                                op,
                            ));
                            response.line_session = Some(key);
                            op.action()
                        }
                        ActionRequestKind::AppearanceSettings => "appearance_settings",
                        ActionRequestKind::ExportBom(kind) => {
                            return self.prepare_wire_export(match kind {
                                BomExportKind::Devices => {
                                    crate::report_export::WireListFormat::DeviceBom
                                }
                                BomExportKind::Cables => {
                                    crate::report_export::WireListFormat::CableBom
                                }
                                BomExportKind::CableCores => {
                                    crate::report_export::WireListFormat::CableCores
                                }
                            });
                        }
                        ActionRequestKind::RectangleCorners(tool) => tool.request_name(),
                        ActionRequestKind::RepeatShape => "repeat_shape",
                        ActionRequestKind::CameraViews => "camera_views",
                        ActionRequestKind::Ownership(operation) => {
                            return self.begin_ownership(r.context, operation, r.action);
                        }
                        ActionRequestKind::WorkspaceLayout(layout) => layout.request_name(),
                        ActionRequestKind::RibbonSettings => "ribbon_settings",
                        ActionRequestKind::SubsystemAdoption => {
                            return self.begin_subsystem_adoption(r.context);
                        }
                        ActionRequestKind::CableParts => return self.begin_cable_parts(r.context),
                        ActionRequestKind::ManufacturerParts => {
                            return self.begin_manufacturer_parts(r.context);
                        }
                        ActionRequestKind::ConnectionLabels => {
                            return self.begin_connection_labels(r.context);
                        }
                        ActionRequestKind::Hierarchy => return self.begin_hierarchy(r.context),
                        ActionRequestKind::HierarchyBack => {
                            return self.return_hierarchy(r.context);
                        }
                        ActionRequestKind::TerminalBridges => {
                            return self.begin_terminal_bridges(r.context);
                        }
                        ActionRequestKind::ExportCableStructure => {
                            return self.prepare_wire_export(
                                crate::report_export::WireListFormat::Structure,
                            );
                        }
                        ActionRequestKind::ExportTerminalBridges => {
                            return self.prepare_wire_export(
                                crate::report_export::WireListFormat::Bridges,
                            );
                        }
                        ActionRequestKind::Junction => return self.begin_junction(r.context),
                        ActionRequestKind::ExportDeviceInventory => {
                            return self.prepare_wire_export(
                                crate::report_export::WireListFormat::Devices,
                            );
                        }
                        ActionRequestKind::ExportWireList => {
                            return self
                                .prepare_wire_export(crate::report_export::WireListFormat::Legacy);
                        }
                        ActionRequestKind::ExportPhysicalWireList => {
                            return self.prepare_wire_export(
                                crate::report_export::WireListFormat::Physical,
                            );
                        }
                        ActionRequestKind::ExportNumberedWireList => {
                            return self.prepare_wire_export(
                                crate::report_export::WireListFormat::Numbered,
                            );
                        }
                        ActionRequestKind::ManufacturerLibrary(op) => {
                            return self.open_manufacturer_library(op);
                        }
                        ActionRequestKind::CableLibrary(op) => return self.cable_library_open(op),
                        ActionRequestKind::SymbolLibrary(op) => {
                            if op == SymbolLibraryOperation::Publish {
                                "symbol_library_publish"
                            } else {
                                "symbol_library"
                            }
                        }
                        ActionRequestKind::DrawingGrid { settings } => {
                            if settings {
                                "grid_settings"
                            } else {
                                "grid_toggle"
                            }
                        }
                        ActionRequestKind::SymbolEditor => {
                            return self.open_symbol(r.context, r.action.as_str() == "symbol.new");
                        }
                        ActionRequestKind::RoutePlacement => "route_existing",
                        ActionRequestKind::ConnectTerminals => "connect_terminals",
                        ActionRequestKind::DrawCable => "draw_cable",
                        ActionRequestKind::Connectors => "connectors",
                        ActionRequestKind::SymbolAdoption => {
                            let mut review = self.begin_symbol_adoption_context(r.context)?;
                            review.snapshot = self.snapshot().snapshot;
                            review.request = Some("symbol_revision_review".into());
                            return Ok(review);
                        }
                        ActionRequestKind::Cables => return self.begin_cable_review(r.context),
                        ActionRequestKind::WireNumbering => {
                            return self.begin_wire_numbering(r.context);
                        }
                        ActionRequestKind::Termination => {
                            return self.begin_termination_review(r.context);
                        }
                        ActionRequestKind::TemplateAdoption => {
                            return self.begin_template_adoption(r.context);
                        }
                        ActionRequestKind::RouteCut => return self.begin_route_cut(r.context),
                        ActionRequestKind::RouteSegment => "route_segment",
                        ActionRequestKind::NewProject => {
                            self.require_new_project_ready(true)?;
                            "new_project"
                        }
                        ActionRequestKind::ConfirmNewProject { discard } => {
                            return self.create_project(discard);
                        }
                        ActionRequestKind::PlaceGlobalLabel => "place_global_label",
                        ActionRequestKind::NamedNets => "named_nets",
                        ActionRequestKind::NewSheetFolder => {
                            response.folder_target = Some(self.folder_target(&r.context));
                            "new_sheet_folder"
                        }
                        ActionRequestKind::RemoveSheetFolder => {
                            let path = r.context.sheet_folder.clone().unwrap_or_default();
                            return self.edit_page_folder(r.context, path, false);
                        }
                        ActionRequestKind::MoveSheetFolder | ActionRequestKind::RenameSheet => {
                            let project = self.document.session().project();
                            let sheet = r
                                .context
                                .sheet
                                .and_then(|id| project.sheet(id))
                                .ok_or_else(|| {
                                    BridgeError::new("sheet", "Choose an existing sheet")
                                })?;
                            response.sheet_draft =
                                Some(crate::sheets::SheetRow::project(project, sheet));
                            if r.kind == ActionRequestKind::RenameSheet {
                                "rename_sheet"
                            } else {
                                "sheet_folder"
                            }
                        }
                        ActionRequestKind::DuplicateSheet => {
                            return self.insert_page_copy(r.context, false);
                        }
                        ActionRequestKind::PasteSheet => {
                            return self.insert_page_copy(r.context, true);
                        }
                        ActionRequestKind::NewSheet(kind) => match kind {
                            ecad_domain::SheetKind::Schematic => "new_schematic",
                            ecad_domain::SheetKind::Cover => "new_cover",
                            ecad_domain::SheetKind::DrawingList => "new_drawing_list",
                        },
                        ActionRequestKind::Editor(operation) => operation.request_name(),
                        ActionRequestKind::ToggleExplorer => "toggle_explorer",
                        ActionRequestKind::ToggleProperties => "toggle_properties",
                        ActionRequestKind::ExplorerPages => "explorer_pages",
                        ActionRequestKind::ExplorerElectrical => "explorer_electrical",
                        ActionRequestKind::Sheets => "sheets",
                        ActionRequestKind::TemplateLibrary => {
                            let mut response = self.open_templates()?;
                            response.request = Some("template_library".into());
                            return Ok(response);
                        }
                        ActionRequestKind::CompanyProfiles => {
                            response.profiles = self.profiles.load()?.profiles;
                            "profiles"
                        }
                        ActionRequestKind::ProjectMetadata => {
                            response.metadata = Some(metadata::project(
                                self.document.session().project().metadata(),
                            ));
                            response.project_templates = Some(self.saved_template_catalog()?);
                            "metadata"
                        }
                        ActionRequestKind::DrawingSettings => {
                            response.defaults = Some(defaults::project(
                                r.settings.as_ref().expect("settings request"),
                            ));
                            "defaults"
                        }
                        ActionRequestKind::Palette => "palette",
                        ActionRequestKind::OpenProject
                            if r.action.as_str() == "workspace.projects" =>
                        {
                            "project_catalogue"
                        }
                        ActionRequestKind::OpenProject => "open",
                        ActionRequestKind::FitDrawing => "fit",
                        ActionRequestKind::MoveSelection => "move",
                        ActionRequestKind::Picture => "picture",
                        ActionRequestKind::SymbolPlacement => {
                            self.ensure_generic_symbol()?;
                            response = self.snapshot();
                            if r.action.as_str() == "drawing.device.place" {
                                "symbol_library_place"
                            } else {
                                "place_symbol"
                            }
                        }
                        ActionRequestKind::LabelPlacement => "annotation",
                        ActionRequestKind::PolylinePlacement => match r.action.as_str() {
                            "drawing.line.create" => "shape_line",
                            "drawing.polygon.create" => "shape_polygon",
                            "drawing.circle.create" => "shape_circle",
                            "drawing.ellipse.create" => "shape_ellipse",
                            "drawing.rectangle.create" => "shape_rectangle",
                            _ => "path",
                        },
                        ActionRequestKind::RotateSelection => "rotate",
                        ActionRequestKind::MirrorSelection => "mirror",
                        ActionRequestKind::AlignSelection => "align",
                        ActionRequestKind::DistributeSelection => "distribute",
                        ActionRequestKind::CancelPlacement => {
                            let message = if self.line_tool.take().is_some() {
                                "Line modification cancelled"
                            } else if self.subsystem_adoption_review.take().is_some() {
                                "Subsystem revision review cancelled"
                            } else if self.cable_part_review.take().is_some() {
                                "Cable part review cancelled"
                            } else if self.part_review.take().is_some() {
                                "Manufacturer mapping review cancelled"
                            } else if self.connection_label_review.take().is_some() {
                                "Connection label review cancelled"
                            } else if self.hierarchy_review.take().is_some() {
                                "Hierarchy review cancelled"
                            } else if self.bridge_review.take().is_some() {
                                "Terminal bridge review cancelled"
                            } else if self.junction_review.take().is_some() {
                                "Junction/splice creation cancelled"
                            } else if self.numbering_review.take().is_some() {
                                "Wire numbering cancelled"
                            } else if self.cable_review.take().is_some() {
                                "Cable review cancelled"
                            } else if self.termination_review.take().is_some() {
                                "Wire endpoint review cancelled"
                            } else if self.template_adoption.take().is_some() {
                                "Template revision review cancelled"
                            } else if self.symbol_adoption.take().is_some() {
                                "Symbol revision review cancelled"
                            } else if self.route_cut_review.take().is_some() {
                                "Wire cut cancelled"
                            } else if self.route_segment_draft.take().is_some() {
                                "Wire edit cancelled"
                            } else if self.wire_draft.take().is_some() {
                                "Connection placement cancelled"
                            } else if self.symbol_pointer.take().is_some() {
                                "Symbol placement cancelled"
                            } else if self.path_draft.take().is_some() {
                                "Path cancelled"
                            } else if self.annotation.take().is_some() {
                                "Annotation cancelled"
                            } else if self.layout.take().is_some() {
                                "Transform cancelled"
                            } else {
                                "Move cancelled"
                            };
                            self.movement = None;
                            response.message = Some(message.into());
                            "cancel_move"
                        }
                        _ => "unsupported",
                    }
                    .into(),
                )
            }
            ActionOutcome::Bom(report) => {
                response.bom = Some(crate::bom_rows::project(
                    self.document.session().project(),
                    &report,
                    &self.project_handle,
                ));
            }
            ActionOutcome::ProjectDiagnostics(report) => {
                response.diagnostics = Some(crate::diagnostics::project_diagnostics(
                    self.document.session().project(),
                    &report,
                ));
            }
            ActionOutcome::ContinuityTrace(trace) => {
                response.physical_trace = Some(crate::continuity_trace::row(
                    self.document.session().project(),
                    &trace,
                    &self.project_handle,
                ));
            }
            ActionOutcome::PhysicalTrace(trace) => {
                response.physical_trace = Some(crate::physical_trace::row(
                    self.document.session().project(),
                    &trace,
                    &self.project_handle,
                ));
            }
            ActionOutcome::ConnectionReport(report) => {
                let mut rows = vec![vec![
                    "Conductor".into(),
                    "Wire number".into(),
                    "Core mark".into(),
                    "Physical colour".into(),
                    "Nominal area (mm²)".into(),
                    "End A".into(),
                    "End B".into(),
                    "Cable".into(),
                ]];
                for w in report.conductors() {
                    let ends = w.endpoints.map(|id| {
                        id.map_or_else(
                            || "Free end".into(),
                            |id| {
                                let t = report.terminal(id).expect("report terminal");
                                format!(
                                    "{} : {}",
                                    report.device(t.device).expect("owner").designation,
                                    t.number
                                )
                            },
                        )
                    });
                    rows.push(vec![
                        w.id.to_string(),
                        w.wire_number.clone().unwrap_or_default(),
                        w.physical
                            .core_mark
                            .as_ref()
                            .map(|m| m.as_str().to_owned())
                            .unwrap_or_default(),
                        w.physical
                            .colours
                            .as_ref()
                            .map(|c| c.descriptions().join(" / "))
                            .unwrap_or_default(),
                        w.physical
                            .nominal_area
                            .map(ecad_domain::NominalArea::format_mm2)
                            .unwrap_or_default(),
                        ends[0].clone(),
                        ends[1].clone(),
                        w.cable.map_or_else(
                            || "—".into(),
                            |id| report.cable(id).expect("cable").designation.clone(),
                        ),
                    ]);
                }
                response.report = Some(rows);
            }
            _ => {
                return Err(BridgeError::new(
                    "unsupported",
                    "This tool's UI is not available in the first desktop slice",
                ));
            }
        }
        Ok(response)
    }
}
