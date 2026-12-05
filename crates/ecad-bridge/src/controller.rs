//! Guarded document ownership and one shared action/key routing path for desktop requests.
use crate::{
    annotation::Annotation, defaults, dto::*, layout_tool::LayoutTool, metadata,
    movement::Movement, path::PathDraft, projection, properties,
};
#[path = "request_guards.rs"]
mod request_guards;
#[path = "request_input.rs"]
mod request_input;
#[path = "review_lifecycle.rs"]
mod review_lifecycle;
#[path = "controller_snapshot.rs"]
mod snapshot;
use ecad_adapters::JsonFile;
use ecad_app::*;

use std::{
    num::NonZeroU64,
    path::{Path, PathBuf},
};
#[path = "new_project.rs"]
mod new_project;
#[path = "outcomes.rs"]
mod outcomes;
#[path = "settings_requests.rs"]
mod settings_requests;
#[path = "tools.rs"]
mod tools;
/// One desktop document controller, independent of Tauri/windowing and testable locally.
pub struct DesktopBridge {
    pub(crate) ownership_review: Option<crate::ownership_review::PendingOwnership>,
    pub(crate) subsystem_adoption_review: Option<crate::subsystem_adoption_rows::Review>,
    pub(crate) cable_part_review: Option<crate::cable_part_rows::Review>,
    pub(crate) part_review: Option<crate::manufacturer_part_rows::Review>,
    pub(crate) connection_label_review: Option<crate::connection_label_rows::Review>,
    pub(crate) hierarchy_review: Option<crate::hierarchy_rows::Review>,
    pub(crate) hierarchy_history: Vec<(ecad_domain::SheetId, ecad_domain::SheetId)>,
    pub(crate) document: Document<JsonFile>,
    path: Option<PathBuf>,
    user_defaults_path: Option<PathBuf>,
    pub(crate) project_handle: String,
    pub(crate) registry: ActionRegistry,
    keymap: EffectiveKeymap,
    pub(crate) router: ActionInputRouter,
    pub(crate) dispatcher: ActionDispatcher,
    pub(crate) inspector_pending: Option<serde_json::Value>,
    demo: bool,
    pub(crate) report_export: Option<crate::report_export::PendingWireExport>,
    pub(crate) report_export_serial: u64,
    pub(crate) last_input: u64,
    clock: std::time::Instant,
    line_tool: Option<crate::line_tool::LineTool>,
    movement: Option<Movement>,
    layout: Option<LayoutTool>,
    annotation: Option<Annotation>,
    symbol_pointer: Option<crate::symbol_pointer::SymbolPointer>,
    pub(crate) generic_symbol: Option<std::sync::Arc<ecad_domain::SymbolRevision>>,
    pub(crate) manufacturer_library: crate::manufacturer_library::Workspace,
    pub(crate) cable_library: crate::cable_library::CableWorkspace,
    pub(crate) symbol_library: crate::symbol_library::LibraryWorkspace,
    pub(crate) symbols: crate::symbol_workspace::SymbolWorkspace,
    path_draft: Option<PathDraft>,
    pub(crate) move_serial: u64,
    pub(crate) wire_draft: Option<crate::wire_draft::WireDraft>,
    pub(crate) cable_review: Option<crate::cable_rows::CableReview>,
    pub(crate) bridge_review: Option<crate::terminal_bridge_rows::BridgeReview>,
    pub(crate) junction_review: Option<crate::junction_rows::JunctionReview>,
    pub(crate) numbering_review: Option<crate::wire_numbering_rows::NumberingReview>,
    pub(crate) termination_review: Option<crate::termination_rows::TerminationReview>,
    pub(crate) symbol_adoption: Option<crate::symbol_adoption::AdoptionReview>,
    pub(crate) template_adoption: Option<crate::template_adoption_rows::TemplateAdoptionReview>,
    pub(crate) route_cut_review: Option<crate::route_cut::RouteCutReview>,
    pub(crate) route_segment_draft: Option<crate::path_edit_draft::PathEditDraft>,
    pub(crate) template_choices: Option<crate::saved_template_choices::CapturedTemplates>,
    pub(crate) sheet_tool: crate::sheets::SheetTool,
    profiles: crate::profiles::ProfilePanel,
    pub(crate) templates: crate::template_workspace::TemplateWorkspace,
}
impl DesktopBridge {
    /// Start an explicitly unsaved demonstration backed by the real electrical/drawing model.
    /// # Errors
    /// Returns a sample/registry initialization failure without exposing a partial controller.
    pub fn demo() -> Result<Self, BridgeError> {
        let registry = ActionRegistry::builtins();
        let platform = if cfg!(target_os = "macos") {
            ShortcutPlatform::MacOS
        } else if cfg!(target_os = "windows") {
            ShortcutPlatform::Windows
        } else {
            ShortcutPlatform::Linux
        };
        let keymap = compile_keymap(&registry, &KeymapOverrides::default(), platform)
            .map_err(|e| BridgeError::new("keymap", format!("{e:?}")))?;
        let router =
            ActionInputRouter::new(keymap.clone(), NonZeroU64::new(1200).expect("constant"));
        let document = Document::new(
            ecad_adapters::migrate_template_assignments(&projection::demo()?)
                .map_err(|e| BridgeError::new("templates", e))?,
            JsonFile::new(std::env::temp_dir().join("ecad-unsaved-never-written.json"))
                .with_saved_templates(),
        );
        Ok(Self {
            project_handle: document.session().revision().epoch().get().to_string(),
            document,
            path: None,
            user_defaults_path: None,
            registry,
            keymap,
            router,
            dispatcher: ActionDispatcher::default(),
            inspector_pending: None,
            ownership_review: None,
            demo: true,
            report_export: None,
            report_export_serial: 0,
            last_input: 0,
            clock: std::time::Instant::now(),
            line_tool: None,
            movement: None,
            layout: None,
            annotation: None,
            symbol_pointer: None,
            generic_symbol: None,
            symbol_library: Default::default(),
            manufacturer_library: Default::default(),
            cable_library: Default::default(),
            symbols: Default::default(),
            path_draft: None,
            move_serial: 0,
            wire_draft: None,
            route_segment_draft: None,
            route_cut_review: None,
            subsystem_adoption_review: None,
            cable_part_review: None,
            part_review: None,
            connection_label_review: None,
            hierarchy_review: None,
            hierarchy_history: vec![],
            cable_review: None,
            numbering_review: None,
            junction_review: None,
            bridge_review: None,
            termination_review: None,
            symbol_adoption: None,
            template_adoption: None,
            template_choices: None,
            sheet_tool: crate::sheets::SheetTool::default(),
            profiles: crate::profiles::ProfilePanel::default(),
            templates: crate::template_workspace::TemplateWorkspace::default(),
        })
    }
    /// Set the machine-local store used to seed each subsequently created project.
    pub fn configure_user_defaults(&mut self, path: impl Into<PathBuf>) {
        self.user_defaults_path = Some(path.into());
    }
    /// Configure per-user profile storage without performing IO or modifying the document.
    pub fn configure_profile_store(&mut self, path: impl Into<PathBuf>) {
        self.profiles.configure(path.into());
    }
    /// Whether a native save-as chooser is required before a save can complete.
    pub fn needs_save_as(&self) -> bool {
        !self.symbols.active && !self.templates.active && self.path.is_none()
    }
    /// Open an explicitly chosen local file. Dirty edits are never discarded implicitly.
    /// # Errors
    /// Rejects dirty replacement or invalid/missing files, retaining the current model/history.
    pub fn open(&mut self, path: &Path) -> Result<Response, BridgeError> {
        if self.symbols.active {
            return Err(BridgeError::new(
                "symbol",
                "Return to a project sheet first",
            ));
        }
        if self.templates.active {
            return Err(BridgeError::new(
                "template",
                "Return to a project sheet before opening a project",
            ));
        }
        if self.symbols.has_drafts() {
            return Err(BridgeError::new(
                "symbol",
                "Close the retained symbol editor before opening another project",
            ));
        }
        if self.is_dirty() {
            return Err(BridgeError::new(
                "dirty",
                "Save the current document before opening another project",
            ));
        }
        let document = Document::open(JsonFile::new(path).with_saved_templates())
            .map_err(|e| BridgeError::new("open", e))?;
        self.project_handle = document.session().revision().epoch().get().to_string();
        self.document = document;
        self.profiles.invalidate();
        self.sheet_tool.preview = None;
        self.sheet_tool.new_view = None;
        self.sheet_tool.entry_pending = None;
        self.movement = None;
        self.layout = None;
        self.annotation = None;
        self.symbol_pointer = None;
        self.generic_symbol = None;
        self.line_tool = None;
        self.path_draft = None;
        self.wire_draft = None;
        self.route_segment_draft = None;
        self.route_cut_review = None;
        self.subsystem_adoption_review = None;
        self.cable_part_review = None;
        self.part_review = None;
        self.connection_label_review = None;
        self.hierarchy_review = None;
        self.hierarchy_history.clear();
        self.ownership_review = None;
        self.cable_review = None;
        self.numbering_review = None;
        self.junction_review = None;
        self.bridge_review = None;
        self.termination_review = None;
        self.symbol_adoption = None;
        self.template_adoption = None;
        self.demo = false;
        self.path = Some(path.into());
        self.router.cancel_pending();
        Ok(self.snapshot())
    }
    /// Load a chosen file as the initial document before UI exposure, including browser tests.
    /// # Errors
    /// Returns a validation/IO error without replacing a live user document.
    pub fn from_path(path: &Path) -> Result<Self, BridgeError> {
        let mut bridge = Self::demo()?;
        bridge.document = Document::open(JsonFile::new(path).with_saved_templates())
            .map_err(|e| BridgeError::new("open", e))?;
        bridge.project_handle = bridge
            .document
            .session()
            .revision()
            .epoch()
            .get()
            .to_string();
        bridge.path = Some(path.into());
        bridge.demo = false;
        Ok(bridge)
    }
    /// Save as an explicitly chosen destination using the guarded document store contract.
    /// # Errors
    /// Existing unobserved destinations and IO failures preserve the document checkpoint/path.
    pub fn save_as(&mut self, path: &Path) -> Result<Response, BridgeError> {
        if self.symbol_library.pending
            || self.cable_library.pending
            || self.manufacturer_library.pending
            || self.manufacturer_library.mapping_pending
        {
            return Err(BridgeError::new(
                "symbol_library",
                "Save or revert pending library fields first",
            ));
        }
        self.require_no_inspector()?;
        if self.sheet_tool.entry_pending.is_some() {
            return Err(BridgeError::new(
                "sheet_entries",
                "Complete or cancel the sheet entries before saving",
            ));
        }
        if self.symbol_pointer.is_some()
            || self.wire_draft.is_some()
            || self.subsystem_adoption_review.is_some()
            || self.cable_part_review.is_some()
            || self.part_review.is_some()
            || self.connection_label_review.is_some()
            || self.hierarchy_review.is_some()
            || self.cable_review.is_some()
            || self.numbering_review.is_some()
            || self.junction_review.is_some()
            || self.bridge_review.is_some()
            || self.termination_review.is_some()
            || self.symbol_adoption.is_some()
            || self.template_adoption.is_some()
            || self.route_segment_draft.is_some()
            || self.route_cut_review.is_some()
        {
            return Err(BridgeError::new(
                "tool",
                "Finish or cancel placement before saving",
            ));
        }
        if self.symbols.active {
            return Err(BridgeError::new(
                "symbol",
                "Return to a project sheet first",
            ));
        }
        if self.templates.active {
            return Err(BridgeError::new(
                "template",
                "Use Save template revision in the template editor",
            ));
        }
        self.save_project_as(path)?;
        Ok(self.snapshot())
    }
    /// Whether a project save at exit needs a destination, independent of the active editor.
    pub fn project_needs_destination(&self) -> bool {
        self.path.is_none()
    }
    /// Save the project checkpoint after a guarded close confirmation.
    /// # Errors
    /// Rejects pending drafts, missing destinations and storage conflicts.
    pub fn save_for_close(&mut self, destination: Option<&Path>) -> Result<(), BridgeError> {
        if let Some(reason) = self.close_blocker() {
            return Err(BridgeError::new("close", reason));
        }
        if self.project_needs_destination() {
            return self.save_project_as(
                destination
                    .ok_or_else(|| BridgeError::new("save", "Choose a project file first"))?,
            );
        }
        if destination.is_some() {
            return Err(BridgeError::new(
                "save",
                "The project acquired a file while choosing a destination. Close again to review it.",
            ));
        }
        self.document
            .save()
            .map_err(|e| BridgeError::new("save", e))
    }
    fn save_project_as(&mut self, path: &Path) -> Result<(), BridgeError> {
        self.document
            .save_as(JsonFile::new(path).with_saved_templates())
            .map_err(|e| BridgeError::new("save", e))?;
        self.path = Some(path.into());
        self.demo = false;
        Ok(())
    }
    pub(crate) fn project_path(&self) -> Option<&Path> {
        self.path.as_deref()
    }
    pub(crate) fn invoke(
        &mut self,
        mut invocation: ActionInvocation,
    ) -> Result<Response, BridgeError> {
        if (self.manufacturer_library.pending || self.manufacturer_library.mapping_pending)
            && !matches!(
                self.registry.get(&invocation.action).map(|d| d.handler),
                Some(ActionHandler::ManufacturerLibrary(_))
            )
        {
            return Err(BridgeError::new(
                "manufacturer_library",
                "Publish or revert manufacturer library fields first",
            ));
        }

        if self.cable_library.pending
            && !matches!(
                self.registry.get(&invocation.action).map(|d| d.handler),
                Some(ActionHandler::CableLibrary(_))
            )
        {
            return Err(BridgeError::new(
                "cable_library",
                "Save or revert pending cable library fields first",
            ));
        }
        self.guard_sheet_entry_action(invocation.action.as_str(), &invocation.parameters)?;
        if self.symbol_library.pending
            && !matches!(
                self.registry.get(&invocation.action).map(|d| d.handler),
                Some(ActionHandler::SymbolLibrary(_))
            )
        {
            return Err(BridgeError::new(
                "symbol_library",
                "Save or revert pending library fields first",
            ));
        }
        if self.line_tool.is_some()
            && invocation.action.as_str() != "placement.cancel"
            && !matches!(invocation.parameters, ActionParameters::LineModification(_))
        {
            return Err(BridgeError::new(
                "line",
                "Finish or cancel the active line tool.",
            ));
        }
        self.guard_review_action(invocation.action.as_str())?;
        if self.route_segment_draft.is_some()
            && !matches!(
                invocation.action.as_str(),
                "drawing.route.edit_segment" | "placement.cancel"
            )
        {
            return Err(BridgeError::new(
                "route_segment",
                "Finish or cancel wire editing first",
            ));
        }
        if self.wire_draft.as_ref().is_some_and(|draft| {
            invocation.action.as_str() != draft.action()
                && invocation.action.as_str() != "placement.cancel"
        }) {
            return Err(BridgeError::new(
                "wire",
                "Finish or cancel connection placement first",
            ));
        }
        if self.inspector_pending.is_some()
            && !Self::inspector_safe_action(invocation.action.as_str())
        {
            self.require_no_inspector()?;
        }
        if matches!(
            self.registry.get(&invocation.action).map(|d| d.handler),
            Some(ActionHandler::CableLibrary(_))
        ) {
            return self.cable_library_action(invocation);
        }
        if matches!(
            self.registry.get(&invocation.action).map(|d| d.handler),
            Some(ActionHandler::DrawingGrid { .. })
        ) {
            return self.grid_action(invocation);
        }
        if matches!(
            self.registry.get(&invocation.action).map(|d| d.handler),
            Some(ActionHandler::SymbolLibrary(_))
        ) {
            return self.symbol_library_action(invocation);
        }
        if invocation.context.symbol_editor {
            return self.symbol_invoke(invocation);
        }
        if invocation.context.editor.is_some() {
            return self.template_invoke(invocation);
        }
        if invocation.action.as_str() == "document.save" && self.path.is_none() {
            return Ok(Response {
                request: Some("save_as".into()),
                ..Response::default()
            });
        }
        if invocation.action.as_str() == "drawing.selection.paste"
            && matches!(invocation.parameters, ActionParameters::None)
            && self
                .registry
                .state(
                    &invocation.action,
                    &invocation.context,
                    Some(self.document.session()),
                )
                .disabled
                .is_none()
        {
            let plan = self
                .document
                .session()
                .prepare_sheet_paste(
                    invocation.context.view.expect("available paste"),
                    &mut || {
                        ecad_adapters::RandomIds::fresh_value().map_err(|e| e.to_string().into())
                    },
                )
                .map_err(|e| BridgeError::new("paste", e))?;
            invocation.parameters = ActionParameters::SheetPaste(Box::new(plan));
        }
        if invocation.action.as_str() == "drawing.connection.convert"
            && matches!(invocation.parameters, ActionParameters::None)
        {
            let error = |e| BridgeError::new("identity", e);
            invocation.parameters = ActionParameters::ConvertConnection {
                cable: ecad_adapters::RandomIds::cable().map_err(error)?,
                route: ecad_adapters::RandomIds::route().map_err(error)?,
                wire: ecad_adapters::RandomIds::conductor().map_err(error)?,
            };
        }
        let outcome = self
            .dispatcher
            .invoke(&self.registry, invocation, Some(&mut self.document))
            .map_err(|e| BridgeError::new("action", e))?;
        self.outcome(outcome)
    }
    /// Validate and execute one strict bridge request through normal core contracts.
    /// # Errors
    /// Invalid/stale input, model validation, replay/protected input, and IO errors preserve
    /// the document/history. Invalid move updates deliberately invalidate older proposals.
    pub fn handle(&mut self, request: Request) -> Result<Response, BridgeError> {
        self.track_request_input(&request)?;
        self.guard_request(&request)?;
        match request {
            Request::CommitRouteCut {
                token,
                acknowledged,
                input,
            } => self.commit_route_cut(&token, acknowledged, &input),
            Request::OwnershipCancel { token, .. } => {
                self.cancel_ownership(&token);
                Ok(Response::default())
            }
            Request::OwnershipCommit { token, input } => self.commit_ownership(token, input),
            Request::SavedTemplates { context } => {
                self.context(context)?;
                Ok(Response {
                    project_templates: Some(self.saved_template_catalog()?),
                    ..Response::default()
                })
            }
            Request::ReportExport { token, cancel, .. } => self.finish_wire_export(&token, cancel),
            Request::ManufacturerLibrary { request } => self.manufacturer_library_request(request),
            Request::CableLibrary { request } => self.cable_library_request(request),
            Request::SymbolLibrary { request } => self.symbol_library_request(request),
            Request::DrawingActions { context } => self.drawing_actions(context),
            Request::LocateRepresentation {
                context,
                target,
                sheet,
                input,
            } => {
                let target = serde_json::from_value(target)
                    .map_err(|e| BridgeError::new("navigation", e))?;
                self.locate_representation(context, target, sheet, input)
            }
            Request::SheetEntryPending { context, sheet, .. } => {
                self.mark_sheet_entries(context, sheet)
            }
            Request::SubsystemAdoption { request } => self.subsystem_adoption_request(request),
            Request::CableParts { request } => self.cable_part_request(request),
            Request::ManufacturerParts { request } => self.manufacturer_part_request(request),
            Request::ConnectionLabels { request } => self.connection_label_request(request),
            Request::Hierarchy { request } => self.hierarchy_request(request),
            Request::Cables { request } => self.cable_request(request),
            Request::TerminalBridges { request } => self.terminal_bridge_request(request),
            Request::Junction { request } => self.junction_request(request),
            Request::WireNumbering { request } => self.wire_numbering_request(request),
            Request::Termination { request } => self.termination_request(request),
            Request::SymbolAdoption { request } => self.symbol_adoption_request(request),
            Request::TemplateAdoption { request } => self.template_adoption_request(request),
            Request::RouteSegment { request } => self.route_segment_request(request),
            Request::Wire { request } => self.wire_request(request),
            Request::SymbolActions { context } => {
                let context = self.context(context)?;
                if !context.symbol_editor {
                    return Err(BridgeError::new(
                        "symbol",
                        "Choose the active symbol editor",
                    ));
                }
                let draft = self
                    .symbols
                    .current
                    .draft
                    .as_ref()
                    .expect("checked symbol draft");
                Ok(Response {
                    symbol_actions: Some(
                        self.registry
                            .definitions()
                            .map(|d| {
                                (
                                    d.id.to_string(),
                                    self.registry.symbol_state(&d.id, &context, draft).enabled(),
                                )
                            })
                            .collect(),
                    ),
                    ..Response::default()
                })
            }
            Request::SymbolPreview { context, edit } => self.symbol_preview(context, edit),
            Request::CommitSymbolPrimitive { token, input } => {
                self.commit_symbol_primitive(token, input)
            }
            Request::SymbolEdit {
                context,
                edit,
                input,
            } => self.symbol_edit(context, edit, input),
            Request::SymbolPending {
                context,
                pending,
                gesture,
                ..
            } => {
                if !self.context(context)?.symbol_editor || (pending && gesture) {
                    return Err(BridgeError::new(
                        "symbol",
                        "Choose the active symbol editor and finish fields before drawing",
                    ));
                }
                self.symbols.current.pending = pending;
                self.symbols.current.gesture = gesture;
                if !gesture {
                    self.symbols.current.copy_review = None;
                }
                if !gesture {
                    self.symbols.current.preview = None;
                }
                Ok(Response::default())
            }
            Request::NewProject {
                context,
                discard,
                input,
            } => {
                let context = self.context(context)?;
                self.invoke(ActionInvocation {
                    input_id: input_id(&input)?,
                    action: ActionId::new("document.new").expect("registered"),
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context,
                    parameters: ActionParameters::NewProject { discard },
                })
            }
            Request::InspectorPending {
                context, pending, ..
            } => self.inspector_pending(context, pending),
            Request::EditProperties {
                context,
                changes,
                picture,
                ..
            } => self.inspector_commit(context, changes, picture),
            Request::ActivateEditor {
                context,
                target,
                input,
            } => self.activate_editor(context, target, input),
            Request::ImportPicture { data } => {
                let asset = ecad_adapters::picture_from_base64(&data)
                    .map_err(|e| BridgeError::new("picture", e))?;
                Ok(Response {
                    imported_picture: Some(crate::picture_rows::ImportedPictureRow {
                        pixels: [asset.width().to_string(), asset.height().to_string()],
                        picture: crate::picture_rows::PictureRow {
                            data: ecad_adapters::picture_base64(&asset),
                            mime: asset.format().mime().into(),
                            fit: "contain".into(),
                        },
                    }),
                    ..Response::default()
                })
            }
            Request::ConnectorEdit {
                context,
                edit,
                input,
            } => self.edit_connector(context, edit, input),
            Request::PlaceSymbol {
                connector,
                mapping,
                symbol,
                context,
                device,
                designation,
                position,
                input,
            } => self.place_symbol(
                context,
                crate::symbol_placement::PlacementValues {
                    connector,
                    device,
                    designation,
                    position,
                    symbol,
                    mapping,
                },
                input,
            ),
            Request::EditPicture {
                context,
                id,
                values,
                input,
            } => {
                let context = self.context(context)?;
                let target = id
                    .map(|s| {
                        s.parse::<ecad_domain::PictureId>()
                            .map_err(|e| BridgeError::new("picture", e))
                    })
                    .transpose()?;
                let value = values
                    .map(|v| {
                        let row: crate::picture_rows::PlacementRow = serde_json::from_value(v)
                            .map_err(|e| BridgeError::new("picture", e))?;
                        let id = match target {
                            Some(id) => id,
                            None => ecad_adapters::RandomIds::picture()
                                .map_err(|e| BridgeError::new("picture", e))?,
                        };
                        row.drawing(
                            id,
                            context.view.ok_or_else(|| {
                                BridgeError::new("picture", "Select a schematic drawing view")
                            })?,
                        )
                        .map(Box::new)
                    })
                    .transpose()?;
                self.invoke(ActionInvocation {
                    input_id: input_id(&input)?,
                    action: ActionId::new("drawing.picture").expect("registered"),
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context,
                    parameters: ActionParameters::Picture { target, value },
                })
            }
            Request::TemplateActions { context } => self.template_actions(context),
            request @ (Request::TemplateTablePreview { .. }
            | Request::TemplateTableCommit { .. }) => self.template_table_request(request),
            request @ (Request::TemplateOperation { .. } | Request::TemplatePending { .. }) => {
                self.template_request(request)
            }
            request @ (Request::BeginSymbol { .. }
            | Request::PreviewSymbol { .. }
            | Request::CommitSymbol { .. }
            | Request::PreviewLineModification { .. }
            | Request::CommitLineModification { .. }
            | Request::BeginMove { .. }
            | Request::PreviewMove { .. }
            | Request::CommitMove { .. }
            | Request::BeginTransform { .. }
            | Request::PreviewTransform { .. }
            | Request::CommitTransform { .. }
            | Request::BeginAnnotation { .. }
            | Request::PreviewAnnotation { .. }
            | Request::CommitAnnotation { .. }
            | Request::BeginPath { .. }
            | Request::PreviewPath { .. }
            | Request::AddPathVertex { .. }
            | Request::BackPathVertex { .. }
            | Request::CommitPath { .. }) => self.tool(request),
            request @ (Request::NewSheet { .. }
            | Request::PreviewSheet { .. }
            | Request::CommitSheet { .. }
            | Request::CreatePageFolder { .. }
            | Request::ChangeSheet { .. }
            | Request::CancelSheet { .. }) => self.sheet_request(request),
            Request::Snapshot {} => {
                let mut reply = self.snapshot();
                if let Some(tool) = &self.line_tool {
                    reply.line_session = Some(tool.session.clone());
                    reply.request = Some(tool.op.action().into());
                }
                Ok(reply)
            }
            request @ (Request::UpdateMetadata { .. }
            | Request::PlaceNamedLabel { .. }
            | Request::EditGlobalLabel { .. }
            | Request::EditNamedNet { .. }
            | Request::UpdateDefaults { .. }
            | Request::CancelProfileImport {}
            | Request::LoadUserDefaults {}
            | Request::SaveUserDefaults { .. }
            | Request::LoadProfiles {}
            | Request::SaveProfile { .. }
            | Request::PreviewProfileImport { .. }
            | Request::CommitProfileImport { .. }) => self.settings_request(request),
            Request::Inspect { context } => {
                let context = self.context(context)?;
                Ok(Response {
                    properties: Some(properties::inspect(
                        self.document.session().project(),
                        context.selection.iter().map(|t| {
                            self.document
                                .session()
                                .project()
                                .drawing_property_target(*t, context.view)
                        }),
                    )?),
                    ..Response::default()
                })
            }
            Request::Edit {
                context,
                property,
                value,
            } => {
                let context = self.context(context)?;
                let commands = properties::edit(
                    self.document.session().project(),
                    context.selection.iter().map(|t| {
                        self.document
                            .session()
                            .project()
                            .drawing_property_target(*t, context.view)
                    }),
                    &property,
                    &value,
                )?;
                self.document
                    .execute_batch(context.revision.expect("validated"), commands)
                    .map_err(|e| BridgeError::new("edit", e))?;
                Ok(self.snapshot())
            }
            Request::EditAppearance { context, changes } => {
                let context = self.context(context)?;
                let commands = properties::appearance(
                    self.document.session().project(),
                    context.selection.iter().map(|t| {
                        self.document
                            .session()
                            .project()
                            .drawing_property_target(*t, context.view)
                    }),
                    changes,
                )?;
                self.document
                    .execute_batch(context.revision.expect("validated"), commands)
                    .map_err(|e| BridgeError::new("edit", e))?;
                Ok(self.snapshot())
            }
            Request::Action {
                context,
                action,
                input,
            } => {
                let context = self.context(context)?;
                let invocation = ActionInvocation {
                    input_id: input_id(&input)?,
                    action: ActionId::new(action).map_err(|e| BridgeError::new("action", e))?,
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context,
                    parameters: ActionParameters::None,
                };
                self.invoke(invocation)
            }
            Request::Key {
                context,
                key,
                control,
                meta,
                alt,
                shift,
                repeat,
                composing,
                input,
                now_ms: _,
            } => {
                let mut context = self.context(context)?;
                context.composing = composing;
                let key = match key.as_str() {
                    "Escape" => ShortcutKey::named(NamedKey::Escape),
                    "Delete" => ShortcutKey::named(NamedKey::Delete),
                    "Backspace" => ShortcutKey::named(NamedKey::Backspace),
                    _ => {
                        let mut chars = key.chars();
                        let character = chars
                            .next()
                            .ok_or_else(|| BridgeError::new("key", "Empty key"))?;
                        if chars.next().is_some() {
                            return Ok(Response::default());
                        }
                        ShortcutKey::character(character).map_err(|e| BridgeError::new("key", e))?
                    }
                };
                let event = ActionKeyEvent {
                    id: input_id(&input)?,
                    chord: ResolvedChord {
                        key,
                        modifiers: PhysicalModifiers {
                            control,
                            meta,
                            alt,
                            shift,
                        },
                    },
                    repeat,
                };
                let now_ms = u64::try_from(self.clock.elapsed().as_millis()).unwrap_or(u64::MAX);
                match self.router.route(&self.registry, event, &context, now_ms) {
                    KeyRoute::Invoke(invocation) => self.invoke(*invocation),
                    KeyRoute::Pending { .. } => Ok(Response {
                        message: Some("Waiting for the next shortcut key…".into()),
                        request: Some("key_prefix".into()),
                        ..Response::default()
                    }),
                    _ => Ok(Response::default()),
                }
            }
        }
    }
}
pub(crate) fn input_id(text: &str) -> Result<InputId, BridgeError> {
    text.parse().ok().and_then(InputId::new).ok_or_else(|| {
        BridgeError::new("input", "Input identity must be a nonzero unsigned integer")
    })
}
