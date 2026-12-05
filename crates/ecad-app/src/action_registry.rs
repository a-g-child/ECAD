//! One registry for metadata, availability, palette queries, and typed feature handlers.

use crate::*;
use std::collections::BTreeMap;

/// Rectangle corner inspector command. Opening the controls creates no edit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RectangleCornerTool {
    /// Round chosen corners using a radius.
    Fillet,
    /// Bevel the four corners using a setback.
    Chamfer,
}
impl RectangleCornerTool {
    /// Desktop request that focuses the corresponding inspector controls.
    pub fn request_name(self) -> &'static str {
        match self {
            Self::Fillet => "rectangle_fillet",
            Self::Chamfer => "rectangle_chamfer",
        }
    }
}

/// Explicit host pane arrangements, independent of document state and history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkspaceLayout {
    /// Toggle the ribbon between tabs only and full commands.
    ToggleRibbon,
    /// Explorer open with the properties pane collapsed.
    Drafting,
    /// Explorer and properties panes open.
    Inspecting,
    /// Replace saved layout preferences with the initial inspecting arrangement.
    Reset,
}

impl WorkspaceLayout {
    /// Stable host request name shared by drawing and definition editors.
    pub fn request_name(self) -> &'static str {
        match self {
            Self::ToggleRibbon => "layout_toggle_ribbon",
            Self::Drafting => "layout_drafting",
            Self::Inspecting => "layout_inspecting",
            Self::Reset => "layout_reset",
        }
    }
}

/// Implemented action handler families. Feature business logic remains in commands/services.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionHandler {
    /// Capture a read-only actual-occurrence inventory.
    Bom(BomKind),
    /// Export an explicitly selected current inventory format.
    ExportBom(BomExportKind),
    /// Review an explicit ownership/provenance change for one selected occurrence root.
    Ownership(OwnershipOperation),
    /// Open host appearance preferences without document changes.
    AppearanceSettings,
    /// Open personal named camera views without editing document state.
    CameraViews,
    /// Restart the last successfully placed graphical shape in the active workspace.
    RepeatShape,
    /// Modify straight graphical linework on a sheet.
    ModifyLine(LineOperation),
    /// Open the selected rectangle’s corner controls in the active editor.
    RectangleCorners(crate::RectangleCornerTool),
    /// Apply an explicit host workspace arrangement without editing the document.
    WorkspaceLayout(WorkspaceLayout),
    /// Open host workspace ribbon preferences without editing the document.
    RibbonSettings,
    /// Review project-owned connector profiles and live labels.
    ReviewConnectionLabels,
    /// Review manufacturer declarations, generic requirements and explicit mappings.
    ReviewManufacturerParts,
    /// Review cable declarations and explicit actual-core mappings.
    ReviewCableParts,
    /// Review one exact bundled electrical subsystem revision for a pinned occurrence.
    ReviewSubsystemAdoption,
    /// Review electrical hierarchy and sheet-owned overview/detail layouts.
    ReviewHierarchy,
    /// Return along transient hierarchy navigation history.
    HierarchyBack,
    /// Operate on the external symbol catalogue through a host service.
    SymbolLibrary(crate::SymbolLibraryOperation),
    /// Operate on generic cable types through the independent host catalogue.
    CableLibrary(crate::CableLibraryOperation),
    /// Reusable manufacturer catalogue operations.
    ManufacturerLibrary(crate::ManufacturerLibraryOperation),
    /// Show or configure the host drawing grid without document edits.
    DrawingGrid {
        /// Open settings rather than toggle visibility.
        settings: bool,
    },
    /// Manipulate an orthogonal wire segment without changing electrical connections.
    EditRouteSegment,
    /// Review explicit electrical endpoint changes and resolve routes across every view.
    ReviewTermination,
    /// Review cable overview endpoints and explicit core membership/transfers.
    ReviewCables,
    /// Edit real connector groups and their cable-level drawing depictions.
    Connectors,
    /// Review creation of one junction/splice and explicit free-end attachments.
    CreateJunction,
    /// Review installed terminal bridge creation, replacement and removal.
    ReviewTerminalBridges,
    /// Export actual installed terminal bridge memberships.
    ExportTerminalBridges,
    /// Export explicit cable pairs, screen ports/coverage and bonds.
    ExportCableStructure,
    /// Export real device classification and terminal inventory.
    ExportDeviceInventory,
    /// Review a closed batch of project conductor numbers.
    NumberWires,
    /// Review and explicitly adopt a saved symbol revision for selected occurrences.
    AdoptSymbolRevision,
    /// Review and explicitly adopt saved template revisions for chosen project sheets.
    AdoptTemplateRevision,
    /// Delete selected electrical objects and dependent drawings, or review a section cut.
    DeleteDrawing,
    /// Remove only selected view-local representations, preserving electrical objects.
    RemoveDrawing,
    /// Create a real connection and route, or explicitly route an existing connection.
    ConnectTerminals,
    /// Draw an overview cable using ordinary single-contact symbols.
    DrawCable,
    /// Switch a selected single-contact connection between wire and overview cable.
    ConvertConnection,
    /// Capture whole sheet objects for later duplication.
    CopySelection,
    /// Insert fresh copies from this document session.
    PasteSelection,
    /// Operate on an independent symbol definition draft.
    Symbol(crate::SymbolOperation),
    /// Place a generic device or another representation of existing equipment.
    PlaceSymbol,
    /// Navigate or arrange host editor tabs without changing document data.
    Editor(EditorOperation),
    /// Browse, place and edit portable drawing pictures.
    Picture,
    /// Open the independent drawing-template library workspace.
    TemplateLibrary,
    /// Template editor operation, independent of the electrical document.
    Template(crate::TemplateOperation),
    /// Review creation of a new typed sheet (and a fresh view for schematics).
    NewSheet(ecad_domain::SheetKind),
    /// Capture a paper sheet for pasting in this session.
    CopySheet,
    /// Remove the captured paper sheet, retaining its drawing view.
    DeleteSheet,
    /// Insert a sheet copy immediately after its source.
    DuplicateSheet,
    /// Edit the captured sheet title and drawing number.
    RenameSheet,
    /// Organise the captured sheet in its document tree.
    MoveSheetFolder,
    /// Create a persistent folder in the captured document branch.
    NewSheetFolder,
    /// Manage the project-wide net names used by global labels.
    NamedNets,
    /// Place a global label at a picked drawing point.
    PlaceGlobalLabel,
    /// Remove an empty folder at the captured path.
    RemoveSheetFolder,
    /// Insert a previously copied sheet at the captured destination.
    PasteSheet,
    /// Toggle the host explorer pane without editing document data.
    ToggleExplorer,
    /// Toggle the host properties pane without editing document data.
    ToggleProperties,
    /// Show project pages and logical drawing packages in the host explorer.
    ExplorerPages,
    /// Show the selected project's electrical structure in the host explorer.
    ExplorerElectrical,
    /// Manage logical drawing-package metadata and ownership.
    DrawingDocuments,
    /// Manage paper sheets and drawing-view placements.
    Sheets,
    /// Review creation of a new unsaved project, protecting the current session.
    NewProject,
    /// Ask the host to select and open a local project, protecting existing edits.
    OpenProject,
    /// Ask the active drawing surface to fit its current geometry.
    FitDrawing,
    /// Inspect a revision-bound report of actual terminals, conductors, and cable memberships.
    ConnectionReport,
    /// Trace one captured physical conductor/terminal component without editing.
    PhysicalTrace,
    /// Read-only declared continuity, with non-wire relations retained explicitly.
    ContinuityTrace,
    /// Inspect navigable, revision-bound draft completeness information.
    ProjectDiagnostics,
    /// Request a revision-checked wire-list export through the host.
    ExportWireList,
    /// Export an explicitly selected extended wire list including project numbers.
    ExportNumberedWireList,
    /// Export an explicitly selected format with project numbering and physical conductor fields.
    ExportPhysicalWireList,
    /// Request an exact quarter-turn and explicit pivot for the drawing selection.
    RotateSelection,
    /// Request an explicit reflection axis and pivot for the drawing selection.
    MirrorSelection,
    /// Request numeric translation of supported drawing origins.
    MoveSelection,
    /// Request origin alignment to an explicit document coordinate.
    AlignSelection,
    /// Request origin distribution between selected extrema.
    DistributeSelection,
    /// Request/create a whole representation of an existing electrical conductor.
    CreateRoute,
    /// Undo one document transaction.
    Undo,
    /// Redo one document transaction.
    Redo,
    /// Guarded save through the bound document controller.
    Save,
    /// Inspect the current existing selection.
    Properties,
    /// Reveal one exact selected object in the host electrical explorer.
    FindInExplorer,
    /// Ask the host to preview visible objects at a captured canvas location.
    SelectOther,
    /// Locate a drawing representation or choose an attached appearance of a physical source.
    LocateOnDrawing,
    /// Request annotation input/placement or create from supplied parameters.
    CreateLabel,
    /// Request graphical polyline input/placement or create from supplied parameters.
    CreatePolyline,
    /// Inspect/edit portable drawing settings.
    DrawingSettings,
    /// Inspect or replace portable project metadata.
    ProjectMetadata,
    /// Manage reusable company/contact profiles.
    CompanyProfiles,
    /// Request the registry-generated command palette.
    Palette,
    /// Request cancellation of host-owned transient placement.
    CancelPlacement,
}
/// Transient editor navigation shared by sheet, template and future visual editors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorOperation {
    /// Activate an explicitly chosen editor; the host collects its target.
    Activate,
    /// Close the active view, retaining its owner's lifecycle protection.
    Close,
    /// Activate the next open editor.
    Next,
    /// Activate the previous open editor.
    Previous,
    /// Move the active tab one position left.
    MoveLeft,
    /// Move the active tab one position right.
    MoveRight,
    /// Reorder an explicitly chosen tab by drag and drop.
    Reorder,
}
impl EditorOperation {
    /// Stable host interaction request name, independent of editor implementation.
    pub fn request_name(self) -> &'static str {
        match self {
            Self::Activate => "editor_activate",
            Self::Close => "editor_close",
            Self::Next => "editor_next",
            Self::Previous => "editor_previous",
            Self::MoveLeft => "editor_move_left",
            Self::MoveRight => "editor_move_right",
            Self::Reorder => "editor_reorder",
        }
    }
}
/// Declared input needs; missing creation input produces a typed request, not an invented point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionInputRequirement {
    /// Complete equipment/body/pin mapping and an exact drawing origin.
    SymbolPlacement,
    /// Supported selected drawing origins and explicit layout parameters.
    Layout,
    /// Real pin/anchor endpoints and whole-path geometry, with an explicit new/existing conductor choice.
    RoutePlacement,
    /// Logical package metadata or explicit sheet membership commands.
    DrawingDocuments,
    /// No additional parameters.
    None,
    /// Existing selected objects are required.
    Selection,
    /// Annotation text/identity and a definite position are required to commit.
    LabelPlacement,
    /// Whole graphical-path identity/vertices are required to commit.
    PolylinePlacement,
    /// Settings can be supplied or requested through an editor.
    DrawingSettings,
    /// Inspect or replace portable project metadata.
    ProjectMetadata,
}
/// Host key-repeat policy, separate from command undo grouping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionRepeat {
    /// One dispatch per deliberate key press.
    Ignore,
    /// Each repeated event may invoke one operation (used for undo/redo).
    Allow,
}
/// Explicit shipped binding policy. Unbound actions remain assignable and searchable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DefaultBindings {
    /// Shipped portable candidates; user overrides replace all candidates for this action.
    Suggested(Vec<ScopedShortcut>),
    /// Deliberately unbound by default, with palette/menu access still available.
    Unbound,
}
/// One registered operation, independent of UI surface and translated key labels.
#[derive(Clone, Debug)]
pub struct ActionDefinition {
    /// Stable namespaced ID.
    pub id: ActionId,
    /// Display name.
    pub label: String,
    /// Display category.
    pub category: String,
    /// Purpose and relevant behavior.
    pub description: String,
    /// Additional discoverability terms.
    pub search_terms: Vec<String>,
    /// Broadest permitted binding scope; overrides may narrow it.
    pub scope: BindingScope,
    /// Implemented handler family.
    pub handler: ActionHandler,
    /// Explicit key-repeat policy.
    pub repeat: ActionRepeat,
    /// Shipped bindings or a deliberate unbound policy.
    pub defaults: DefaultBindings,
}
impl ActionDefinition {
    /// Derive invocation needs from the actual typed handler, avoiding divergent metadata.
    pub fn input_requirement(&self) -> ActionInputRequirement {
        match self.handler {
            ActionHandler::EditRouteSegment => ActionInputRequirement::RoutePlacement,
            ActionHandler::ReviewTermination => ActionInputRequirement::RoutePlacement,
            ActionHandler::MoveSelection
            | ActionHandler::RotateSelection
            | ActionHandler::MirrorSelection
            | ActionHandler::AlignSelection
            | ActionHandler::DistributeSelection => ActionInputRequirement::Layout,
            ActionHandler::CreateRoute
            | ActionHandler::DrawCable
            | ActionHandler::ConnectTerminals => ActionInputRequirement::RoutePlacement,
            ActionHandler::DeleteDrawing
            | ActionHandler::RemoveDrawing
            | ActionHandler::AdoptSymbolRevision => ActionInputRequirement::Selection,
            ActionHandler::Properties
            | ActionHandler::NumberWires
            | ActionHandler::FindInExplorer
            | ActionHandler::LocateOnDrawing => ActionInputRequirement::Selection,
            ActionHandler::CreateLabel => ActionInputRequirement::LabelPlacement,
            ActionHandler::PlaceSymbol => ActionInputRequirement::SymbolPlacement,
            ActionHandler::CreatePolyline => ActionInputRequirement::PolylinePlacement,
            ActionHandler::DrawingSettings => ActionInputRequirement::DrawingSettings,
            ActionHandler::ProjectMetadata => ActionInputRequirement::ProjectMetadata,
            ActionHandler::DrawingDocuments => ActionInputRequirement::DrawingDocuments,
            _ => ActionInputRequirement::None,
        }
    }
}
/// Current eligibility; disabled actions remain visible and searchable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionState {
    /// Concrete reason the action cannot currently run; `None` means enabled.
    pub disabled: Option<ActionDisabled>,
    /// Optional toggle indication. Current built-ins are ordinary non-toggle actions.
    pub checked: Option<bool>,
}
impl ActionState {
    /// Whether a fresh invocation may proceed to parameter validation/execution.
    pub fn enabled(&self) -> bool {
        self.disabled.is_none()
    }
}
/// Registry-backed palette/menu listing, including unavailable actions and reasons.
pub struct ActionListing<'a> {
    /// Shared metadata; no duplicate action implementation is stored here.
    pub definition: &'a ActionDefinition,
    /// State computed against the same captured context as invocation.
    pub state: ActionState,
}
/// Dynamically sized central metadata registry, with no arbitrary action-count limit.
#[derive(Default)]
pub struct ActionRegistry {
    definitions: BTreeMap<ActionId, ActionDefinition>,
}
impl ActionRegistry {
    /// Register validated metadata; duplicate IDs never silently replace a handler.
    /// # Errors
    /// Rejects duplicate IDs and blank required/search metadata without mutation.
    pub fn register(&mut self, definition: ActionDefinition) -> Result<(), ActionConfigError> {
        if self.definitions.contains_key(&definition.id) {
            return Err(ActionConfigError::DuplicateAction(definition.id));
        }
        if [
            &definition.label,
            &definition.category,
            &definition.description,
        ]
        .iter()
        .any(|value| value.trim().is_empty())
            || definition
                .search_terms
                .iter()
                .any(|term| term.trim().is_empty())
        {
            return Err(ActionConfigError::EmptyMetadata);
        }
        if matches!(&definition.defaults, DefaultBindings::Suggested(bindings) if bindings.is_empty())
        {
            return Err(ActionConfigError::EmptyDefaultBindings);
        }
        self.definitions.insert(definition.id.clone(), definition);
        Ok(())
    }
    /// Inspect a stable action reference.
    pub fn get(&self, id: &ActionId) -> Option<&ActionDefinition> {
        self.definitions.get(id)
    }
    /// Iterate all actions in stable ID order, including deliberately unbound actions.
    pub fn definitions(&self) -> impl ExactSizeIterator<Item = &ActionDefinition> {
        self.definitions.values()
    }
    /// Compute shared availability without changing the document or requiring storage IO.
    pub fn state(
        &self,
        id: &ActionId,
        context: &ActionContext,
        session: Option<&Session>,
    ) -> ActionState {
        ActionState {
            disabled: self.disabled(id, context, session),
            checked: None,
        }
    }
    fn disabled(
        &self,
        id: &ActionId,
        context: &ActionContext,
        session: Option<&Session>,
    ) -> Option<ActionDisabled> {
        let Some(definition) = self.get(id) else {
            return Some(ActionDisabled::UnknownAction(id.clone()));
        };
        let handler = definition.handler;
        if matches!(
            handler,
            ActionHandler::WorkspaceLayout(_)
                | ActionHandler::PlaceGlobalLabel
                | ActionHandler::NamedNets
                | ActionHandler::ModifyLine(_)
                | ActionHandler::AppearanceSettings
                | ActionHandler::RectangleCorners(_)
                | ActionHandler::RepeatShape
                | ActionHandler::CameraViews
        ) && context.tool_active
        {
            return Some(ActionDisabled::ActiveTool);
        }
        if matches!(
            handler,
            ActionHandler::Palette
                | ActionHandler::OpenProject
                | ActionHandler::TemplateLibrary
                | ActionHandler::SymbolLibrary(_)
                | ActionHandler::CableLibrary(_)
                | ActionHandler::ManufacturerLibrary(_)
        ) {
            return None;
        }
        if context.symbol_editor {
            return matches!(
                handler,
                ActionHandler::Symbol(_)
                    | ActionHandler::DrawingGrid { .. }
                    | ActionHandler::ToggleExplorer
                    | ActionHandler::WorkspaceLayout(_)
                    | ActionHandler::AppearanceSettings
                    | ActionHandler::RectangleCorners(_)
                    | ActionHandler::RepeatShape
                    | ActionHandler::CameraViews
                    | ActionHandler::ToggleProperties
                    | ActionHandler::FitDrawing
                    | ActionHandler::Save
                    | ActionHandler::Undo
                    | ActionHandler::Redo
                    | ActionHandler::Editor(_)
                    | ActionHandler::Palette
                    | ActionHandler::CancelPlacement
            )
            .then_some(())
            .map_or(Some(ActionDisabled::NoDocument), |_| None);
        }
        if context.editor.is_some() {
            return if matches!(
                handler,
                ActionHandler::Template(_)
                    | ActionHandler::DeleteDrawing
                    | ActionHandler::DrawingGrid { .. }
                    | ActionHandler::CancelPlacement
                    | ActionHandler::Save
                    | ActionHandler::Undo
                    | ActionHandler::Redo
                    | ActionHandler::Properties
                    | ActionHandler::FitDrawing
                    | ActionHandler::WorkspaceLayout(_)
                    | ActionHandler::AppearanceSettings
                    | ActionHandler::RectangleCorners(_)
                    | ActionHandler::RepeatShape
                    | ActionHandler::CameraViews
                    | ActionHandler::ToggleExplorer
                    | ActionHandler::ToggleProperties
                    | ActionHandler::Editor(_)
            ) {
                None
            } else {
                Some(ActionDisabled::NoDocument)
            };
        }
        if matches!(handler, ActionHandler::Template(_)) {
            return Some(ActionDisabled::NoDocument);
        }
        if handler == ActionHandler::CancelPlacement {
            return if context.tool_active {
                None
            } else {
                Some(ActionDisabled::NoActiveTool)
            };
        }
        let Some(session) = session else {
            return Some(ActionDisabled::NoDocument);
        };
        if (!context.route_segments.is_empty() || !context.cable_segments.is_empty())
            && matches!(
                handler,
                ActionHandler::DeleteDrawing
                    | ActionHandler::RemoveDrawing
                    | ActionHandler::MoveSelection
                    | ActionHandler::RotateSelection
                    | ActionHandler::MirrorSelection
                    | ActionHandler::AlignSelection
                    | ActionHandler::DistributeSelection
            )
        {
            return Some(ActionDisabled::RouteSegmentsSelected);
        }
        if matches!(handler, ActionHandler::Undo | ActionHandler::Redo)
            && crate::shortcut::protected_focus(context)
        {
            return Some(ActionDisabled::TextEditorOwnsUndo);
        }
        if context.revision != Some(session.revision()) {
            return Some(ActionDisabled::StaleContext);
        }
        if let Some(id) = context.sheet
            && session
                .project()
                .sheet(id)
                .is_none_or(|s| s.placement.as_ref().map(|p| p.view) != context.view)
        {
            return Some(ActionDisabled::InvalidSheetContext(id));
        }
        match handler {
            ActionHandler::Ownership(operation) => {
                if context.tool_active {
                    Some(ActionDisabled::ActiveTool)
                } else if crate::ownership_root(session.project(), &context.selection, operation)
                    .is_none()
                {
                    Some(match operation {
                        OwnershipOperation::MakeLocal => ActionDisabled::PinnedOccurrenceRequired,
                        OwnershipOperation::ForgetAncestry => ActionDisabled::LocalAncestryRequired,
                    })
                } else {
                    None
                }
            }
            ActionHandler::AdoptTemplateRevision if context.tool_active => {
                Some(ActionDisabled::ActiveTool)
            }
            ActionHandler::DrawingGrid { .. } if context.view.is_none() => {
                Some(ActionDisabled::NoDrawingView)
            }
            ActionHandler::DrawingGrid { .. } if context.tool_active => {
                Some(ActionDisabled::ActiveTool)
            }
            ActionHandler::AdoptSymbolRevision => {
                if context.tool_active {
                    return Some(ActionDisabled::ActiveTool);
                }
                if context.focus != ActionFocus::Canvas {
                    return Some(ActionDisabled::CanvasRequired);
                }
                match crate::symbol_adoption_selection(session.project(), &context.selection) {
                    Ok((view, _)) if Some(view) == context.view => None,
                    _ => Some(ActionDisabled::NoSelection),
                }
            }
            ActionHandler::PhysicalTrace | ActionHandler::ContinuityTrace => {
                if context.tool_active {
                    return Some(ActionDisabled::ActiveTool);
                }
                if context.selection.is_empty() {
                    return Some(ActionDisabled::NoSelection);
                }
                if context.selection.len() != 1 {
                    return Some(ActionDisabled::SingleSelectionRequired);
                }
                let target = *context.selection.first().expect("validated selection");
                if session.project().require_object(target).is_err() {
                    return Some(ActionDisabled::MissingTarget(target));
                }
                crate::physical_trace_seed(session.project(), target)
                    .is_none()
                    .then_some(ActionDisabled::PhysicalTraceTargetRequired)
            }
            ActionHandler::NumberWires => {
                if context.tool_active {
                    return Some(ActionDisabled::ActiveTool);
                }
                if crate::numbering_selection(session.project(), context.selection.iter().copied())
                    .is_err()
                {
                    return Some(ActionDisabled::NoSelection);
                }
                None
            }
            ActionHandler::Bom(_)
            | ActionHandler::ExportBom(_)
            | ActionHandler::RibbonSettings
            | ActionHandler::ReviewSubsystemAdoption
            | ActionHandler::ReviewCableParts
            | ActionHandler::ReviewManufacturerParts
            | ActionHandler::ReviewConnectionLabels
            | ActionHandler::ReviewHierarchy
            | ActionHandler::HierarchyBack
            | ActionHandler::ReviewCables
            | ActionHandler::CreateJunction
            | ActionHandler::ReviewTerminalBridges
                if context.tool_active =>
            {
                Some(ActionDisabled::ActiveTool)
            }
            ActionHandler::CopySelection | ActionHandler::PasteSelection => {
                if context.tool_active {
                    return Some(ActionDisabled::ActiveTool);
                }
                let Some(view) = context.view else {
                    return Some(ActionDisabled::NoDrawingView);
                };
                if context.focus != ActionFocus::Canvas {
                    return Some(ActionDisabled::CanvasRequired);
                }
                if handler == ActionHandler::CopySelection
                    && crate::sheet_clipboard::copy_objects(
                        session.project(),
                        view,
                        &context.selection,
                    )
                    .is_none()
                {
                    Some(ActionDisabled::DrawingRepresentationRequired)
                } else if handler == ActionHandler::PasteSelection && session.clipboard.is_none() {
                    Some(ActionDisabled::ClipboardEmpty)
                } else {
                    None
                }
            }
            ActionHandler::ConvertConnection => {
                if context.tool_active {
                    Some(ActionDisabled::ActiveTool)
                } else if context.selection.len() != 1
                    || !context.selection.iter().any(|target| match target {
                        ecad_domain::ObjectRef::Route(id) => context
                            .view
                            .and_then(|view| {
                                crate::overview_cable::overview_route_symbols(
                                    session.project(),
                                    view,
                                    *id,
                                )
                            })
                            .is_some(),
                        ecad_domain::ObjectRef::Cable(id) => context
                            .view
                            .and_then(|v| session.project().symbol_cable_link(v, *id))
                            .is_some_and(|l| l.overview),
                        _ => false,
                    })
                {
                    Some(ActionDisabled::SingleContactConnectionRequired)
                } else {
                    None
                }
            }
            ActionHandler::Connectors => {
                if context.tool_active {
                    Some(ActionDisabled::ActiveTool)
                } else if context.view.is_none() {
                    Some(ActionDisabled::NoDrawingView)
                } else {
                    None
                }
            }
            ActionHandler::ReviewTermination => {
                if context.tool_active {
                    return Some(ActionDisabled::ActiveTool);
                }
                if crate::termination_selection(session.project(), &context.selection).is_err() {
                    return Some(ActionDisabled::NoSelection);
                }
                None
            }
            ActionHandler::EditRouteSegment if !context.cable_segments.is_empty() => {
                crate::validate_connection_segments(session.project(), context)
                    .err()
                    .map(|_| ActionDisabled::DrawingRepresentationRequired)
            }
            ActionHandler::EditRouteSegment
                if context.selection.len() == 1
                    && matches!(
                        context.selection.first(),
                        Some(ecad_domain::ObjectRef::Cable(_))
                    ) =>
            {
                let Some(view) = context.view else {
                    return Some(ActionDisabled::NoDrawingView);
                };
                let ecad_domain::ObjectRef::Cable(id) =
                    *context.selection.first().expect("one target")
                else {
                    unreachable!()
                };
                if !context.route_segments.is_empty() || !context.cable_segments.is_empty() {
                    return Some(ActionDisabled::DrawingRepresentationRequired);
                }
                if session.project().cable_path(view, id).is_err() {
                    Some(ActionDisabled::DrawingRepresentationRequired)
                } else {
                    None
                }
            }
            ActionHandler::EditRouteSegment if !context.route_segments.is_empty() => {
                let Some(view) = context.view else {
                    return Some(ActionDisabled::NoDrawingView);
                };
                crate::validate_route_segments(
                    session.project(),
                    view,
                    &context.selection,
                    &context.route_segments,
                )
                .err()
                .map(|_| ActionDisabled::OrthogonalRouteRequired)
            }
            ActionHandler::EditRouteSegment => {
                let Some(ecad_domain::ObjectRef::Route(id)) = context
                    .selection
                    .iter()
                    .copied()
                    .next()
                    .filter(|_| context.selection.len() == 1)
                else {
                    return Some(ActionDisabled::OrthogonalRouteRequired);
                };
                let Some(route) = session.project().drawing().route(id) else {
                    return Some(ActionDisabled::MissingTarget(
                        ecad_domain::ObjectRef::Route(id),
                    ));
                };
                if Some(route.view) != context.view
                    || route.mode != ecad_domain::RouteMode::Orthogonal
                {
                    return Some(ActionDisabled::OrthogonalRouteRequired);
                }
                None
            }
            ActionHandler::DeleteDrawing | ActionHandler::RemoveDrawing => {
                if context.tool_active {
                    return Some(ActionDisabled::ActiveTool);
                }
                let Some(view) = context.view else {
                    return Some(ActionDisabled::NoDrawingView);
                };
                let plan = if handler == ActionHandler::RemoveDrawing {
                    crate::drawing_delete_plan
                } else {
                    crate::electrical_delete_plan
                };
                plan(session.project(), view, &context.selection)
                    .err()
                    .map(ActionDisabled::DrawingDelete)
            }
            ActionHandler::PlaceSymbol if context.tool_active => Some(ActionDisabled::ActiveTool),
            ActionHandler::Undo if session.undo_len() == 0 => Some(ActionDisabled::NothingToUndo),
            ActionHandler::Redo if session.redo_len() == 0 => Some(ActionDisabled::NothingToRedo),
            ActionHandler::SelectOther => {
                if context.tool_active {
                    Some(ActionDisabled::ActiveTool)
                } else if context.view.is_none() {
                    Some(ActionDisabled::NoDrawingView)
                } else {
                    None
                }
            }
            ActionHandler::FindInExplorer | ActionHandler::LocateOnDrawing => {
                crate::navigation_actions::disabled(
                    session.project(),
                    context,
                    handler == ActionHandler::LocateOnDrawing,
                )
            }
            ActionHandler::Properties => {
                if context.selection.is_empty() {
                    return Some(ActionDisabled::NoSelection);
                }
                context
                    .selection
                    .iter()
                    .find(|target| session.project().require_object(**target).is_err())
                    .copied()
                    .map(ActionDisabled::MissingTarget)
            }
            ActionHandler::MoveSelection
            | ActionHandler::RotateSelection
            | ActionHandler::MirrorSelection
            | ActionHandler::AlignSelection
            | ActionHandler::DistributeSelection => {
                if context.focus != ActionFocus::Canvas {
                    return Some(ActionDisabled::CanvasRequired);
                }
                let Some(view) = context
                    .view
                    .filter(|id| session.project().drawing().view(*id).is_some())
                else {
                    return Some(ActionDisabled::NoDrawingView);
                };
                if context.selection.is_empty() {
                    return Some(ActionDisabled::NoSelection);
                }
                if matches!(
                    handler,
                    ActionHandler::RotateSelection | ActionHandler::MirrorSelection
                ) && let Some(target) = context.selection.iter().find(|target| {
                    matches!(target, ecad_domain::ObjectRef::Picture(_))
                        || (handler == ActionHandler::RotateSelection
                            && matches!(target, ecad_domain::ObjectRef::Symbol(_)))
                }) {
                    return Some(ActionDisabled::Layout(LayoutError::UnsupportedTarget(
                        *target,
                    )));
                }
                match crate::layout::layout_origins(
                    session.project(),
                    context.selection.iter().copied(),
                ) {
                    Err(error) => Some(ActionDisabled::Layout(error)),
                    Ok((selection_view, _)) if selection_view != view => {
                        Some(ActionDisabled::Layout(LayoutError::MixedViews))
                    }
                    Ok((_, origins))
                        if handler == ActionHandler::DistributeSelection && origins.len() < 3 =>
                    {
                        Some(ActionDisabled::Layout(LayoutError::TooFewObjects))
                    }
                    Ok(_) => None,
                }
            }
            ActionHandler::RemoveSheetFolder if context.sheet_folder.is_none() => {
                Some(ActionDisabled::NoSheet)
            }
            ActionHandler::CopySheet | ActionHandler::PasteSheet
                if context.focus != ActionFocus::ProjectTree =>
            {
                Some(ActionDisabled::ProjectTreeRequired)
            }
            ActionHandler::PasteSheet if session.copied_page().is_none() => {
                Some(ActionDisabled::NoCopiedSheet)
            }
            ActionHandler::CopySheet
            | ActionHandler::MoveSheetFolder
            | ActionHandler::RenameSheet
            | ActionHandler::DeleteSheet
            | ActionHandler::DuplicateSheet
                if context.sheet.is_none() =>
            {
                Some(ActionDisabled::NoSheet)
            }
            ActionHandler::FitDrawing if context.sheet.is_some() => {
                (context.focus != ActionFocus::Canvas).then_some(ActionDisabled::CanvasRequired)
            }
            ActionHandler::FitDrawing
            | ActionHandler::Picture
            | ActionHandler::PlaceSymbol
            | ActionHandler::PlaceGlobalLabel
            | ActionHandler::CreateLabel
            | ActionHandler::ModifyLine(_)
            | ActionHandler::CreatePolyline
            | ActionHandler::CreateRoute
            | ActionHandler::DrawCable
            | ActionHandler::ConnectTerminals => {
                if context.focus != ActionFocus::Canvas {
                    return Some(ActionDisabled::CanvasRequired);
                }
                if context
                    .view
                    .is_none_or(|view| session.project().drawing().view(view).is_none())
                {
                    return Some(ActionDisabled::NoDrawingView);
                }
                None
            }
            _ => None,
        }
    }
    /// Search metadata using all whitespace-separated case-insensitive terms; include
    /// disabled actions. Rank label prefix, label match, then other metadata, with ID ties.
    pub fn search(
        &self,
        query: &str,
        context: &ActionContext,
        session: Option<&Session>,
    ) -> Vec<ActionListing<'_>> {
        let query = query.trim().to_lowercase();
        let mut matches = Vec::new();
        for definition in self.definitions.values() {
            let label = definition.label.to_lowercase();
            let haystack = format!(
                "{} {} {} {} {}",
                definition.id,
                label,
                definition.category,
                definition.description,
                definition.search_terms.join(" ")
            )
            .to_lowercase();
            if !query.split_whitespace().all(|term| haystack.contains(term)) {
                continue;
            }
            let rank = if label.starts_with(&query) {
                0
            } else if label.contains(&query) {
                1
            } else {
                2
            };
            matches.push((rank, definition));
        }
        matches
            .sort_by(|(a_rank, a), (b_rank, b)| a_rank.cmp(b_rank).then_with(|| a.id.cmp(&b.id)));
        matches
            .into_iter()
            .map(|(_, definition)| ActionListing {
                definition,
                state: self.state(&definition.id, context, session),
            })
            .collect()
    }
}

impl ActionHandler {
    /// Keep parameter/preview compatibility shared across immediate and reviewed layout paths.
    pub(crate) fn accepts_layout(self, operation: LayoutOperation) -> bool {
        use ecad_domain::DrawingTransform;
        matches!(
            (self, operation),
            (Self::MoveSelection, LayoutOperation::Translate(_))
                | (Self::AlignSelection, LayoutOperation::Align { .. })
                | (Self::DistributeSelection, LayoutOperation::Distribute(_))
                | (
                    Self::RotateSelection,
                    LayoutOperation::Transform(DrawingTransform::Rotate { .. })
                )
                | (
                    Self::MirrorSelection,
                    LayoutOperation::Transform(DrawingTransform::Mirror { .. })
                )
        )
    }
}
