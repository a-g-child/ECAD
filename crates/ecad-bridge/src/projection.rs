//! Revisioned tree/scene projections. Millimetre floats are presentation-only, never edit coordinates.
use crate::{dto::*, properties};
use ecad_app::*;
use ecad_domain::*;
fn tree(
    target: ObjectRef,
    label: String,
    parent: Option<ObjectRef>,
    view: Option<ViewId>,
) -> TreeRow {
    TreeRow {
        target: target.into(),
        label,
        parent: parent.map(Into::into),
        view: view.map(|id| id.to_string()),
    }
}
fn mm(p: DrawingPoint) -> [f64; 2] {
    [p.x as f64 / 1000.0, p.y as f64 / 1000.0]
}
pub(crate) fn snapshot(
    document: &Document<ecad_adapters::JsonFile>,
    path: Option<&std::path::Path>,
    registry: &ActionRegistry,
    keymap: &EffectiveKeymap,
) -> Snapshot {
    let session = document.session();
    let project = session.project();
    let drawing = project.drawing();
    let mut objects = vec![];
    let mut scene = vec![];
    for s in project.subsystems() {
        objects.push(tree(
            ObjectRef::Subsystem(s.id()),
            s.name().into(),
            s.parent().map(ObjectRef::Subsystem),
            None,
        ));
    }
    let mut junction_ends = std::collections::BTreeMap::new();
    for d in project.devices() {
        objects.push(tree(
            ObjectRef::Device(d.id()),
            match d.kind() {
                DeviceKind::Equipment => d.designation().into(),
                DeviceKind::Junction => format!("Junction · {}", d.designation()),
                DeviceKind::Splice => format!("Splice · {}", d.designation()),
            },
            d.subsystem().map(ObjectRef::Subsystem),
            None,
        ));
        for t in d.terminals() {
            if matches!(d.kind(), DeviceKind::Junction | DeviceKind::Splice) {
                junction_ends.insert(t.id(), 0usize);
            }
            objects.push(tree(
                ObjectRef::Terminal(t.id()),
                format!("Terminal {}", t.number()),
                Some(ObjectRef::Device(d.id())),
                None,
            ));
        }
    }
    for c in project.cables() {
        objects.push(tree(
            ObjectRef::Cable(c.id()),
            c.designation().into(),
            None,
            None,
        ));
    }
    for c in project.conductors() {
        for end in [End::A, End::B] {
            if let Some(count) = c.endpoint(end).and_then(|id| junction_ends.get_mut(&id)) {
                *count += 1;
            }
        }
        objects.push(tree(
            ObjectRef::Conductor(c.id()),
            crate::object_caption::conductor(project, c.id()),
            project.conductor_cable(c.id()).map(ObjectRef::Cable),
            None,
        ));
    }
    for p in project.ports() {
        objects.push(tree(
            ObjectRef::Port(p.id()),
            p.name().into(),
            Some(ObjectRef::Subsystem(p.subsystem())),
            None,
        ));
    }
    for v in drawing.views() {
        objects.push(tree(
            ObjectRef::View(v.id),
            v.name.clone(),
            None,
            Some(v.id),
        ));
    }
    for p in drawing.pictures() {
        objects.push(tree(
            ObjectRef::Picture(p.id),
            "Picture".into(),
            Some(ObjectRef::View(p.view)),
            Some(p.view),
        ));
        scene.push(picture(p));
    }
    for l in drawing.labels() {
        let target = ObjectRef::Label(l.id);
        objects.push(tree(
            target,
            l.text.clone(),
            Some(ObjectRef::View(l.view)),
            Some(l.view),
        ));
        scene.push(label(project, l));
    }
    for p in drawing.polylines() {
        let row = polyline(project, p);
        objects.push(tree(
            ObjectRef::Polyline(p.id),
            row.label.clone(),
            Some(ObjectRef::View(p.view)),
            Some(p.view),
        ));
        scene.push(row);
    }
    for r in drawing.routes() {
        let target = ObjectRef::Route(r.id);
        let label = format!(
            "Route · {}",
            crate::object_caption::conductor(project, r.conductor)
        );
        objects.push(tree(
            target,
            label.clone(),
            Some(ObjectRef::View(r.view)),
            Some(r.view),
        ));
        let mut row = route(project, r);
        let wire = project.conductor(r.conductor).expect("route conductor");
        let ends = [End::A, End::B].map(|end| {
            let id = wire.endpoint(end)?;
            Some(crate::snapshot_rows::JunctionAttachment {
                terminal: id.to_string(),
                attached_ends: *junction_ends.get(&id)?,
            })
        });
        if ends.iter().any(Option::is_some) {
            row.route_junctions = Some(ends);
        }
        scene.push(row);
    }
    for value in project.symbol_representations() {
        objects.push(tree(
            ObjectRef::Symbol(value.id),
            project
                .device(value.device)
                .expect("validated device")
                .designation()
                .into(),
            Some(ObjectRef::View(value.view)),
            Some(value.view),
        ));
        scene.push(crate::symbol_rows::symbol(project, value));
    }
    for link in project.symbol_cable_links() {
        scene.push(crate::connector_edits::cable_row(project, link));
    }
    for a in drawing.terminal_anchors() {
        let device = project
            .device(
                project
                    .terminal_owner(a.terminal)
                    .expect("validated terminal"),
            )
            .expect("validated owner");
        let terminal = device
            .terminals()
            .find(|t| t.id() == a.terminal)
            .expect("validated terminal");
        let label = format!("{} : {}", device.designation(), terminal.number());
        let target = ObjectRef::Anchor(a.id);
        objects.push(tree(
            target,
            label.clone(),
            Some(ObjectRef::View(a.view)),
            Some(a.view),
        ));
        let mut row = crate::symbol_rows::anchor(project, a);
        if row.shape == "junction" {
            row.junction_attached_ends = junction_ends.get(&a.terminal).copied();
        }
        scene.push(row);
    }
    let captions = crate::object_label_rows::rows(project, &scene);
    scene.extend(captions);
    let mut context = ActionContext::for_session(session);
    context.view = drawing.views().next().map(|v| v.id);
    let actions = registry
        .definitions()
        .map(|d| {
            let supported = matches!(
                d.handler,
                ActionHandler::SymbolLibrary(_)
                    | ActionHandler::CableLibrary(_)
                    | ActionHandler::ManufacturerLibrary(_)
                    | ActionHandler::Symbol(SymbolOperation::Open | SymbolOperation::New)
                    | ActionHandler::Editor(_)
                    | ActionHandler::CopySheet
                    | ActionHandler::MoveSheetFolder
                    | ActionHandler::RenameSheet
                    | ActionHandler::DeleteSheet
                    | ActionHandler::DuplicateSheet
                    | ActionHandler::PlaceGlobalLabel
                    | ActionHandler::NamedNets
                    | ActionHandler::NewSheetFolder
                    | ActionHandler::RemoveSheetFolder
                    | ActionHandler::PasteSheet
                    | ActionHandler::Sheets
                    | ActionHandler::TemplateLibrary
                    | ActionHandler::NewSheet(_)
                    | ActionHandler::RibbonSettings
                    | ActionHandler::WorkspaceLayout(_)
                    | ActionHandler::AppearanceSettings
                    | ActionHandler::Bom(_)
                    | ActionHandler::ExportBom(_)
                    | ActionHandler::ModifyLine(_)
                    | ActionHandler::RectangleCorners(_)
                    | ActionHandler::RepeatShape
                    | ActionHandler::CameraViews
                    | ActionHandler::ToggleExplorer
                    | ActionHandler::ToggleProperties
                    | ActionHandler::ExplorerPages
                    | ActionHandler::ExplorerElectrical
                    | ActionHandler::NewProject
                    | ActionHandler::OpenProject
                    | ActionHandler::CompanyProfiles
                    | ActionHandler::Ownership(_)
                    | ActionHandler::ReviewSubsystemAdoption
                    | ActionHandler::ReviewCableParts
                    | ActionHandler::ReviewManufacturerParts
                    | ActionHandler::ReviewConnectionLabels
                    | ActionHandler::ReviewHierarchy
                    | ActionHandler::HierarchyBack
                    | ActionHandler::ReviewTerminalBridges
                    | ActionHandler::CreateJunction
                    | ActionHandler::NumberWires
                    | ActionHandler::ReviewCables
                    | ActionHandler::ProjectMetadata
                    | ActionHandler::DrawingSettings
                    | ActionHandler::Picture
                    | ActionHandler::PlaceSymbol
                    | ActionHandler::CopySelection
                    | ActionHandler::PasteSelection
                    | ActionHandler::ConvertConnection
                    | ActionHandler::DrawCable
                    | ActionHandler::Connectors
                    | ActionHandler::ConnectTerminals
                    | ActionHandler::DrawingGrid { .. }
                    | ActionHandler::EditRouteSegment
                    | ActionHandler::DeleteDrawing
                    | ActionHandler::RemoveDrawing
                    | ActionHandler::CreateLabel
                    | ActionHandler::CreatePolyline
                    | ActionHandler::FitDrawing
                    | ActionHandler::MoveSelection
                    | ActionHandler::RotateSelection
                    | ActionHandler::MirrorSelection
                    | ActionHandler::AlignSelection
                    | ActionHandler::DistributeSelection
                    | ActionHandler::Undo
                    | ActionHandler::Redo
                    | ActionHandler::Save
                    | ActionHandler::SelectOther
                    | ActionHandler::FindInExplorer
                    | ActionHandler::LocateOnDrawing
                    | ActionHandler::Properties
                    | ActionHandler::Palette
                    | ActionHandler::ProjectDiagnostics
                    | ActionHandler::AdoptTemplateRevision
                    | ActionHandler::CreateRoute
                    | ActionHandler::ConnectionReport
                    | ActionHandler::ContinuityTrace
                    | ActionHandler::PhysicalTrace
                    | ActionHandler::ExportTerminalBridges
                    | ActionHandler::ExportCableStructure
                    | ActionHandler::ExportDeviceInventory
                    | ActionHandler::ExportPhysicalWireList
                    | ActionHandler::ExportNumberedWireList
                    | ActionHandler::ExportWireList
            );
            let mut target = context.clone();
            if matches!(
                d.handler,
                ActionHandler::FitDrawing
                    | ActionHandler::CopySheet
                    | ActionHandler::MoveSheetFolder
                    | ActionHandler::RenameSheet
                    | ActionHandler::DeleteSheet
                    | ActionHandler::DuplicateSheet
            ) && let Some(sheet) = project.sheets().first()
            {
                target.sheet = Some(sheet.id);
                target.view = sheet.placement.as_ref().map(|p| p.view);
            }
            match d.handler {
                ActionHandler::CopySheet | ActionHandler::PasteSheet => {
                    target.focus = ActionFocus::ProjectTree
                }
                ActionHandler::PasteSelection => target.focus = ActionFocus::Canvas,
                _ => {}
            }
            let state = registry.state(&d.id, &target, Some(session));
            ActionRow {
                id: d.id.to_string(),
                label: d.label.clone(),
                description: d.description.clone(),
                category: d.category.clone(),
                search_terms: d.search_terms.clone(),
                enabled: supported
                    && (state.enabled()
                        || matches!(
                            d.handler,
                            ActionHandler::EditRouteSegment
                                | ActionHandler::DeleteDrawing
                                | ActionHandler::RemoveDrawing
                                | ActionHandler::FindInExplorer
                                | ActionHandler::LocateOnDrawing
                                | ActionHandler::Properties
                                | ActionHandler::MoveSelection
                                | ActionHandler::RotateSelection
                                | ActionHandler::MirrorSelection
                                | ActionHandler::AlignSelection
                                | ActionHandler::DistributeSelection
                        )),
                reason: if !supported
                    && matches!(
                        d.handler,
                        ActionHandler::Symbol(_) | ActionHandler::Template(_)
                    ) {
                    Some("NoDocument".into())
                } else if !supported {
                    Some("Tool UI is planned".into())
                } else {
                    state.disabled.map(|r| format!("{r:?}"))
                },
                shortcuts: keymap.shortcuts(&d.id),
            }
        })
        .collect();
    Snapshot {
        global_labels: crate::net_labels::rows(project),
        cable_cores: project
            .cables()
            .map(|c| {
                (
                    c.id().to_string(),
                    c.conductors()
                        .map(|w| (w.to_string(), crate::object_caption::conductor(project, w)))
                        .collect(),
                )
            })
            .collect(),
        named_nets: project
            .named_nets()
            .iter()
            .map(|(id, name)| (id.to_string(), name.clone()))
            .collect(),
        project_id: project.id().to_string(),
        connectors: crate::connector_edits::rows(project),
        hierarchy_trail: vec![],
        design_search: crate::design_search::rows(project),
        object_links: crate::object_links::rows(project),
        connection_labels: crate::connection_label_scene::scenes(document.session()),
        hierarchy: crate::hierarchy_scene::scenes(project),
        symbol_bodies: vec![],
        symbol_editor: None,
        symbol_tab: None,
        symbol_tabs: vec![],
        symbol_choices: vec![],
        template_editor: None,
        template_tab: None,
        inspector_pending: None,
        project_handle: session.revision().epoch().get().to_string(),
        template_choices: crate::project_templates::choices(project),
        drawing_documents: crate::document_rows::project(project),
        sheets: project
            .sheets()
            .iter()
            .map(|s| crate::sheets::SheetRow::project(project, s))
            .collect(),
        drawing_lists: project
            .sheets()
            .iter()
            .filter_map(|s| project.drawing_list(s.id).expect("validated list"))
            .map(|p| (&p).into())
            .collect(),
        sheet_frames: project
            .sheets()
            .iter()
            .map(|s| {
                crate::frame_rows::FrameRow::new(
                    s.id,
                    &project.sheet_frame(s.id).expect("validated sheet owner"),
                )
            })
            .collect(),
        bridge_version: 1,
        next_input: "1".into(),
        revision: session.revision().into(),
        name: path.and_then(|p| p.file_name()).map_or_else(
            || "Conveyor demonstration".into(),
            |n| n.to_string_lossy().into_owned(),
        ),
        path: path.map(|p| p.to_string_lossy().into_owned()),
        dirty: session.is_dirty(),
        can_undo_sheet_deletion: session.can_undo_sheet_deletion(),
        views: drawing
            .views()
            .map(|v| ViewRow {
                id: v.id.to_string(),
                name: v.name.clone(),
            })
            .collect(),
        objects,
        scene,
        actions,
    }
}
pub(crate) fn demo() -> Result<Project, BridgeError> {
    let mut project = ecad_adapters::decode_project(include_str!(
        "../../ecad-adapters/tests/fixtures/controller-conveyor-v6.json"
    ))
    .map_err(|e| BridgeError::new("sample", e))?;
    let view = ViewId::new(1).map_err(|e| BridgeError::new("sample", e))?;
    let result = (|| -> Result<(), ModelError> {
        project.insert_drawing_view(DrawingView {
            id: view,
            name: "Conveyor · detailed wiring".into(),
            overrides: StylePatch::default(),
        })?;
        for (id, terminal, x) in [(1, 101, 0), (2, 201, 50000), (3, 301, 100000)] {
            project.insert_terminal_anchor(TerminalAnchor {
                label_offset: Default::default(),
                id: AnchorId::new(id).expect("constant"),
                view,
                terminal: TerminalId::new(terminal).expect("constant"),
                position: DrawingPoint { x, y: 0 },
            })?;
        }
        for (id, points) in [
            (
                1,
                vec![
                    (0, 0),
                    (20000, 0),
                    (20000, 15000),
                    (50000, 15000),
                    (50000, 0),
                ],
            ),
            (
                2,
                vec![
                    (50000, 0),
                    (75000, 0),
                    (75000, -15000),
                    (100000, -15000),
                    (100000, 0),
                ],
            ),
        ] {
            project.insert_drawing_route(DrawingRoute {
                id: RouteId::new(id).expect("constant"),
                view,
                conductor: ConductorId::new(id).expect("constant"),
                anchors: [
                    Some(AnchorId::new(id).expect("constant")),
                    Some(AnchorId::new(id + 1).expect("constant")),
                ],
                points: points
                    .into_iter()
                    .map(|(x, y)| DrawingPoint { x, y })
                    .collect(),
                mode: RouteMode::Orthogonal,
                appearance: Appearance {
                    style: None,
                    overrides: StylePatch {
                        stroke_width: Some(DrawingLength::new(500)?),
                        colour: Some(DrawingColour {
                            red: 43,
                            green: 108,
                            blue: 94,
                        }),
                        ..StylePatch::default()
                    },
                },
            })?;
        }
        project.insert_drawing_label(DrawingLabel {
            id: LabelId::new(1).expect("constant"),
            view,
            text: "CONVEYOR / SIGNAL HARNESS".into(),
            position: DrawingPoint { x: 0, y: -33000 },
            appearance: Appearance {
                style: None,
                overrides: StylePatch {
                    text_height: Some(DrawingLength::new(3500)?),
                    ..StylePatch::default()
                },
            },
        })?;
        project.insert_sheet(
            DrawingSheet {
                entries: Default::default(),
                folder: String::new(),
                inherited_variant: None,
                kind: ecad_domain::SheetKind::Schematic,
                template: None,
                id: SheetId::new(1).expect("constant"),
                number: "DEMO".into(),
                title: "Conveyor · detailed wiring".into(),
                paper: SheetPaper::default(),
                placement: Some(SheetViewPlacement {
                    view,
                    paper_origin: DrawingPoint {
                        x: 20_000,
                        y: 60_000,
                    },
                    view_origin: DrawingPoint::default(),
                    numerator: 1,
                    denominator: 1,
                }),
            },
            0,
        )?;
        project.validate()
    })();
    result.map_err(|e| BridgeError::new("sample", e))?;
    Ok(project)
}

pub(crate) fn label(project: &Project, l: &DrawingLabel) -> SceneRow {
    let target = ObjectRef::Label(l.id);
    let (colour, width) = properties::stroke(project, target);
    let height = match project
        .property(target, PropertyId::TextHeight)
        .map(|v| v.value)
    {
        Ok(PropertyValue::Length(v)) => f64::from(v.micrometres()) / 1000.0,
        _ => 2.5,
    };
    let font = match project
        .property(target, PropertyId::FontFamily)
        .map(|v| v.value)
    {
        Ok(PropertyValue::Text(v)) => v,
        _ => "sans-serif".into(),
    };
    SceneRow {
        corner_radii: None,
        rectangle_vertices: None,
        route_mode: None,
        route_free_ends: None,
        route_terminals: None,
        route_cable: None,
        cable_symbols: None,
        terminal_unused: false,
        route_wire_number: None,
        route_core_mark: None,
        junction_attached_ends: None,
        route_junctions: None,
        route_conductor: None,
        symbol: None,
        symbol_pin: None,
        text_format: (&TextFormat {
            bold: match project
                .property(target, PropertyId::TextBold)
                .map(|v| v.value)
            {
                Ok(PropertyValue::Boolean(v)) => Some(v),
                _ => None,
            },
            italic: match project
                .property(target, PropertyId::TextItalic)
                .map(|v| v.value)
            {
                Ok(PropertyValue::Boolean(v)) => Some(v),
                _ => None,
            },
            horizontal: match project
                .property(target, PropertyId::TextHorizontal)
                .map(|v| v.value)
            {
                Ok(PropertyValue::Text(v)) => v.parse().ok(),
                _ => None,
            },
            vertical: match project
                .property(target, PropertyId::TextVertical)
                .map(|v| v.value)
            {
                Ok(PropertyValue::Text(v)) => v.parse().ok(),
                _ => None,
            },
        })
            .into(),
        picture: None,
        target: target.into(),
        view: l.view.to_string(),
        label: l.text.clone(),
        shape: "text".into(),
        points: vec![mm(l.position)],
        colour,
        line_pattern: "solid",
        width,
        text_height: height,
        font,
    }
}

pub(crate) fn polyline(project: &Project, p: &DrawingPolyline) -> SceneRow {
    let target = ObjectRef::Polyline(p.id);
    let (colour, width) = properties::stroke(project, target);
    SceneRow {
        corner_radii: crate::rectangle::radii_row(p.corner_radii),
        rectangle_vertices: (p.ellipse
            || ecad_domain::DrawingRectangle::from_outline(&p.points).is_some())
        .then(|| {
            p.points
                .iter()
                .map(|v| [v.x.to_string(), v.y.to_string()])
                .collect()
        }),
        route_mode: None,
        route_free_ends: None,
        route_terminals: None,
        route_cable: None,
        cable_symbols: None,
        terminal_unused: false,
        route_wire_number: None,
        route_core_mark: None,
        junction_attached_ends: None,
        route_junctions: None,
        route_conductor: None,
        symbol: None,
        symbol_pin: None,
        text_format: Default::default(),
        picture: None,
        target: target.into(),
        view: p.view.to_string(),
        label: match p.points.as_slice() {
            _ if p.arc => "Circular arc",
            [a, b] if p.ellipse && a.x.abs_diff(b.x) == a.y.abs_diff(b.y) => "Circle",
            _ if p.ellipse => "Ellipse",
            _ => "Graphical path",
        }
        .into(),
        shape: if p.arc {
            "arc"
        } else if p.ellipse {
            "ellipse"
        } else {
            "path"
        }
        .into(),
        points: p.points.iter().copied().map(mm).collect(),
        colour,
        line_pattern: properties::line_pattern(project, target),
        width,
        text_height: 0.0,
        font: String::new(),
    }
}

pub(crate) fn picture(p: &DrawingPicture) -> SceneRow {
    SceneRow {
        corner_radii: None,
        rectangle_vertices: None,
        route_mode: None,
        route_free_ends: None,
        route_terminals: None,
        route_cable: None,
        cable_symbols: None,
        terminal_unused: false,
        route_wire_number: None,
        route_core_mark: None,
        junction_attached_ends: None,
        route_junctions: None,
        route_conductor: None,
        symbol: None,
        symbol_pin: None,
        text_format: Default::default(),
        picture: Some(crate::picture_rows::PlacementRow::from(p)),
        target: ObjectRef::Picture(p.id).into(),
        view: p.view.to_string(),
        label: "Picture".into(),
        shape: "picture".into(),
        points: vec![
            mm(p.position),
            mm(DrawingPoint {
                x: p.position.x + i64::from(p.width),
                y: p.position.y + i64::from(p.height),
            }),
        ],
        colour: "#000000".into(),
        line_pattern: "solid",
        width: 0.0,
        text_height: 0.0,
        font: String::new(),
    }
}

/// Display projection shared by committed routes and closed connection previews.
pub(crate) fn route(project: &Project, r: &DrawingRoute) -> SceneRow {
    let target = ObjectRef::Route(r.id);
    let (colour, width) = properties::stroke(project, target);
    let wire = project.conductor(r.conductor).expect("route conductor");
    let endpoints = [ecad_domain::End::A, ecad_domain::End::B].map(|end| wire.endpoint(end));
    SceneRow {
        corner_radii: None,
        rectangle_vertices: None,
        route_mode: Some(if r.mode == RouteMode::Orthogonal {
            "orthogonal"
        } else {
            "free"
        }),
        route_free_ends: Some(endpoints.map(|terminal| terminal.is_none())),
        route_wire_number: project.wire_number(r.conductor).map(str::to_owned),
        route_core_mark: wire
            .physical()
            .core_mark
            .as_ref()
            .map(|m| m.as_str().to_owned()),
        junction_attached_ends: None,
        route_junctions: None,
        route_conductor: Some(r.conductor.to_string()),
        cable_symbols: None,
        terminal_unused: false,
        route_cable: project
            .conductor_cable(r.conductor)
            .and_then(|id| project.cable(id))
            .map(|cable| cable.designation().to_owned()),
        route_terminals: Some(endpoints.map(|terminal| {
            terminal.and_then(|id| crate::termination_rows::terminal_designation(project, id))
        })),
        symbol: None,
        symbol_pin: None,
        text_format: Default::default(),
        picture: None,
        target: target.into(),
        view: r.view.to_string(),
        label: format!(
            "Route · {}",
            crate::object_caption::conductor(project, r.conductor)
        ),
        shape: "path".into(),
        points: r.points.iter().copied().map(mm).collect(),
        colour,
        line_pattern: properties::line_pattern(project, target),
        width,
        text_height: 0.0,
        font: String::new(),
    }
}
