//! Shared invocation data, typed transient requests/projections, and preserved source errors.

use crate::*;
use ecad_domain::{DrawingPoint, DrawingSettings, LabelId, ModelError, PolylineId};
use std::{error::Error, fmt, num::NonZeroU64};

/// Host-issued monotonic input identity, shared by native and web handlers for one event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct InputId(NonZeroU64);
impl InputId {
    /// Wrap a nonzero host-issued monotonic ID; zero is invalid.
    pub fn new(value: u64) -> Option<Self> {
        NonZeroU64::new(value).map(Self)
    }
    /// Inspect the input sequence number, which is not a project/session revision.
    pub fn get(self) -> u64 {
        self.0.get()
    }
}
/// Invocation origin; accelerators receive the same input protection as web shortcuts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InvocationSource {
    /// Web/host keyboard router.
    Keyboard,
    /// Native accelerator for the same normalized input stream.
    NativeAccelerator,
    /// Explicit menu selection.
    Menu,
    /// Explicit toolbar activation.
    Toolbar,
    /// Command-palette selection.
    Palette,
    /// Explicit contextual menu selection.
    ContextMenu,
}
/// Concrete parameters; missing placement data becomes a request, not inferred geometry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ActionParameters {
    /// Validated project-net target and proposed name, or removal.
    NamedNet(ecad_domain::NetId, Option<String>),
    /// Place, reposition or remove a named signal tag.
    GlobalLabel(
        ecad_domain::LabelId,
        Option<ecad_domain::GlobalLabel>,
        Option<String>,
    ),
    /// Insert the net when needed and place the label in a single transaction.
    PlaceNamedLabel(
        ecad_domain::LabelId,
        ecad_domain::GlobalLabel,
        Option<String>,
    ),
    /// Closed line edit validated at its originating revision.
    LineModification(Box<LineModification>),
    /// Closed paste proposal with freshly allocated electrical and drawing identities.
    SheetPaste(Box<crate::SheetPaste>),
    /// Confirm a previously reviewed ownership transition for the exact captured selection.
    ConfirmOwnership,
    /// Exact representation/sheet chosen for the captured original source.
    DrawingDestination(crate::DrawingDestination),
    /// Closed profile/label proposal at its originating revision.
    ConnectionLabel(Box<crate::ConnectionLabelPreview>),
    /// Closed manufacturer selection at its original revision.
    ManufacturerPart(Box<crate::DevicePartPreview>),
    /// Closed cable part selection at its original revision.
    CablePart(Box<crate::CablePartPreview>),
    /// Closed electrical subsystem adoption at its original revision.
    SubsystemAdoption(Box<crate::SubsystemAdoptionPreview>),
    /// Closed hierarchy authoring proposal at its original revision.
    Hierarchy(Box<crate::HierarchyPreview>),
    /// Closed perpendicular route-segment proposal at the original document revision.
    RouteSegment(Box<crate::RouteSegmentPreview>),
    /// One captured geometry-only span group, including cables and wires.
    ConnectionSegments(Box<crate::ConnectionSegmentsPreview>),
    /// One captured view-local cable path edit.
    CablePath(Box<crate::CablePathPreview>),
    /// Closed electrical section cut with exact all-view consequences.
    RouteCut(Box<crate::RouteCutPreview>),
    /// Closed electrical end and all-view route resolution.
    Termination(Box<crate::TerminationPreview>),
    /// Closed connector edit at its originating revision.
    Connector(Box<crate::ConnectorPreview>),
    /// Fresh identities for a conversion of the captured sole selection.
    ConvertConnection {
        /// New assembly when converting a wire.
        cable: ecad_domain::CableId,
        /// New drawing route when converting a cable.
        route: ecad_domain::RouteId,
        /// New conductor when converting an empty overview cable.
        wire: ecad_domain::ConductorId,
    },
    /// Closed cable grouping and explicitly approved source-cable transfers.
    Cable(Box<crate::CablePreview>),
    /// Closed project wire-numbering proposal, bound to its original selected conductors.
    WireNumbering(Box<crate::WireNumberingPreview>),
    /// Closed classified-device creation proposal at its original revision.
    Junction(Box<crate::JunctionPreview>),
    /// Closed installed bridge edit at its original revision.
    TerminalBridge(Box<crate::TerminalBridgePreview>),
    /// Closed exact symbol update proposal at the captured project revision.
    SymbolAdoption(Box<crate::SymbolAdoptionPreview>),
    /// Closed complete saved-template import and selected-sheet update.
    TemplateAdoption(Box<crate::TemplateAdoptionPreview>),
    /// Closed exact conductor/route proposal, validated against its captured session revision.
    Connection(Box<crate::ConnectionPreview>),
    /// Exact validated definition-local symbol edit.
    SymbolEdit(crate::SymbolDraftCommand),
    /// Save captured edited content as a separate definition at an explicit destination.
    SymbolSaveAsNew {
        /// Nonblank name for the new definition.
        name: String,
        /// Owning publication destination.
        target: crate::SymbolSaveTarget,
    },
    /// Complete placement proposal; the body and optional equipment commit together.
    Symbol {
        /// Bundled immutable symbol body.
        body: std::sync::Arc<ecad_domain::SymbolRevision>,
        /// New equipment only; None preserves existing equipment identity.
        device: Option<ecad_domain::Device>,
        /// Complete checked drawing placement.
        representation: Box<ecad_domain::SymbolRepresentation>,
    },
    /// New symbol placement with a captured default manufacturer part, committed atomically.
    MappedSymbol {
        /// Exact symbol source.
        body: std::sync::Arc<ecad_domain::SymbolRevision>,
        /// Newly created equipment.
        device: ecad_domain::Device,
        /// Complete pin-to-real-terminal mapping.
        representation: Box<ecad_domain::SymbolRepresentation>,
        /// Exact offline manufacturer selection.
        part: crate::SymbolPlacementPart,
    },
    /// Confirm a reviewed new-project replacement; explicit discard is separate from Save.
    NewProject {
        /// Whether the user explicitly permitted discarding current unsaved project edits.
        discard: bool,
    },
    /// Insert, replace or remove a picture through captured view/selection and history.
    Picture {
        /// Existing identity for replacement/removal; None creates a fresh placement.
        target: Option<ecad_domain::PictureId>,
        /// Complete validated placement, or None to remove the captured target.
        value: Option<Box<ecad_domain::DrawingPicture>>,
    },
    /// Exact saved source chosen in the template library.
    TemplateSource(ecad_domain::TemplateVariantRef),
    /// Complete validated template variant edit, at its captured editor revision.
    TemplateEdit {
        /// Stable draft variant target.
        variant: ecad_domain::TemplateVariantId,
        /// Literal multiline display name.
        name: String,
        /// Exact retained paper/table proposal.
        layout: Box<ecad_domain::TemplateLayout>,
    },
    /// Prepare exact geometry for a layout action without changing the document.
    PreviewLayout(LayoutOperation),
    /// Commit an inspected closed layout proposal for the matching captured action.
    CommitLayout(LayoutPreview),
    /// Prepare a non-mutating move preview using the captured selection and view.
    PreviewMove {
        /// Explicit selected origin, independent of pointer hover or popup position.
        reference: ecad_domain::ObjectRef,
        /// Exact or snapped placement policy.
        placement: MovePlacement,
    },
    /// Commit an already inspected, closed move preview at its original revision.
    CommitMove(MovePreview),
    /// Explicit numeric translation, alignment, or distribution for captured drawing selection.
    Layout(LayoutOperation),
    /// Complete existing-conductor routing input, with view and stroke preset taken from context.
    Route {
        /// Fresh whole-route identity.
        id: ecad_domain::RouteId,
        /// Existing real electrical conductor.
        conductor: ecad_domain::ConductorId,
        /// Explicit same-view A/B placed anchors.
        anchors: [Option<ecad_domain::AnchorId>; 2],
        /// Complete ordered document geometry.
        points: Vec<DrawingPoint>,
        /// Explicit geometry policy.
        mode: ecad_domain::RouteMode,
    },
    /// Invoke an immediate action or request an input/placement editor.
    #[default]
    None,
    /// Complete annotation data supplied by placement/numeric input.
    Label {
        /// Fresh annotation identity.
        id: LabelId,
        /// Nonblank literal text.
        text: String,
        /// Explicit document position, never a popup screen location.
        position: DrawingPoint,
    },
    /// Complete whole graphical-path data.
    Polyline {
        /// Interpret the two points as ellipse bounds.
        ellipse: bool,
        /// Fresh graphical-path identity.
        id: PolylineId,
        /// Ordered explicit document vertices.
        points: Vec<DrawingPoint>,
    },
    /// Reviewed complete portable drawing settings.
    DrawingSettings(DrawingSettings),
    /// Reviewed portable metadata and future-sheet template defaults; one coherent edit.
    ProjectProperties {
        /// Exact complete saved revisions to import in the same transaction as the defaults.
        imports: Vec<std::sync::Arc<ecad_domain::TemplateRevision>>,
        /// Exact literal portable fields.
        metadata: ecad_domain::ProjectMetadata,
        /// Defaults copied into future sheets only.
        templates: ecad_domain::DrawingTemplateDefaults,
    },
    /// Reviewed complete project-owned metadata.
    ProjectMetadata(ecad_domain::ProjectMetadata),
    /// Exact reviewed company/contact copy into the project.
    ProfileImport(ProfileImportPreview),
    /// Exact reviewed sheet layout.
    SheetPreview(SheetPreview),
    /// Explicit sheet removal/reordering or programmatic paper edit.
    Sheet(SheetCommand),
    /// Reviewed logical package/ownership command.
    DrawingDocument(DrawingDocumentCommand),
}
/// A single request shared by all action surfaces, with original targets and input identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionInvocation {
    /// Host input ID; each retry/reply gets a new ID.
    pub input_id: InputId,
    /// Stable registered action reference.
    pub action: ActionId,
    /// Source surface, independent of handler implementation.
    pub source: InvocationSource,
    /// Host auto-repeat flag, also checked for native accelerators bypassing key lookup.
    pub repeat: bool,
    /// Captured original document targets; revalidated against the current session.
    pub context: ActionContext,
    /// Concrete parameters or a request for them.
    pub parameters: ActionParameters,
}
/// A typed UI interaction request; actual native controls/tools remain host responsibilities.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionRequestKind {
    /// Review a captured electrical section cut before committing its closed proposal.
    RouteCut,
    /// Capture a current manufacturer BOM export through the host destination flow.
    ExportBom(BomExportKind),
    /// Review the exact selected occurrence and its retained immutable source.
    Ownership(OwnershipOperation),
    /// Reveal the exact captured target in the electrical explorer.
    FindInExplorer,
    /// Preview visible drawing candidates without committing selection or geometry.
    SelectOther,
    /// Open the exact captured drawing representation on its attached sheet.
    LocateOnDrawing {
        /// Exact representation chosen for the original captured source.
        target: ecad_domain::ObjectRef,
        /// Resolved attached sheet; ambiguous alternatives are never chosen silently.
        sheet: ecad_domain::SheetId,
    },
    /// Ask the host to choose among actual attached appearances of the captured source.
    ChooseDrawingDestination,
    /// Open host appearance preferences.
    AppearanceSettings,
    /// Open personal named camera views without editing document state.
    CameraViews,
    /// Restart the last successfully placed graphical shape in the active workspace.
    RepeatShape,
    /// Modify straight graphical linework on a sheet.
    ModifyLine(LineOperation),
    /// Open the selected rectangle’s corner controls in the active editor.
    RectangleCorners(crate::RectangleCornerTool),
    /// Apply an explicit workspace pane arrangement in the host.
    WorkspaceLayout(WorkspaceLayout),
    /// Open workspace ribbon preference controls for the drawing editor.
    RibbonSettings,
    /// Open captured live connection-label authoring.
    ConnectionLabels,
    /// Request explicit manufacturer part mapping.
    ManufacturerParts,
    /// Request explicit cable-part mapping.
    CableParts,
    /// Capture one electrical subsystem revision review.
    SubsystemAdoption,
    /// Open a captured hierarchy review.
    Hierarchy,
    /// Request transient hierarchy return navigation.
    HierarchyBack,
    /// Review real installed bridges independently of wire topology.
    TerminalBridges,
    /// Export explicit installed bridge memberships.
    ExportTerminalBridges,
    /// Request a current physical cable-structure export.
    ExportCableStructure,
    /// Review one new junction/splice and real free wire ends.
    Junction,
    /// Export explicit classified device and terminal inventory.
    ExportDeviceInventory,
    /// Choose a destination for a captured current-value wire-list report.
    ExportWireList,
    /// Export an explicitly selected extended wire list including project numbers.
    ExportNumberedWireList,
    /// Export an explicitly selected format with project numbering and physical conductor fields.
    ExportPhysicalWireList,
    /// Catalogue host operation, outside project undo.
    SymbolLibrary(crate::SymbolLibraryOperation),
    /// Operate on generic cable types through the independent host catalogue.
    CableLibrary(crate::CableLibraryOperation),
    /// Reusable manufacturer catalogue operations.
    ManufacturerLibrary(crate::ManufacturerLibraryOperation),
    /// Show or configure the transient host drawing grid.
    DrawingGrid {
        /// Open settings rather than toggle visibility.
        settings: bool,
    },
    /// Inspect/select a wire segment and edit its perpendicular coordinate.
    RouteSegment,
    /// Review explicit electrical termination changes across all views.
    Termination,
    /// Review cable grouping without changing physical terminal attachments.
    Cables,
    /// Review numbering of captured real conductor identities.
    WireNumbering,
    /// Review a symbol revision update without changing existing placements.
    SymbolAdoption,
    /// Review exact saved template revisions and affected sheet assignments.
    TemplateAdoption,
    /// Choose real pin endpoints and a whole orthogonal route.
    ConnectTerminals,
    /// Draw an overview cable using ordinary single-contact symbols.
    DrawCable,
    /// Request the connector and cable attachment editor.
    Connectors,
    /// Open the project-owned symbol definition editor.
    SymbolEditor,
    /// Collect exact placement and equipment identity through the host.
    SymbolPlacement,
    /// Navigate host editor tabs; session/history ownership remains with each editor.
    Editor(EditorOperation),
    /// Shared picture browsing and placement controls.
    Picture,
    /// Open the separate template library/editor workspace.
    TemplateLibrary,
    /// Request a typed sheet draft with captured project context.
    NewSheet(ecad_domain::SheetKind),
    /// Copy the captured paper sheet beside its source.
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
    /// Insert a previously captured sheet at the tree destination.
    PasteSheet,
    /// Toggle the host explorer pane without editing document data.
    ToggleExplorer,
    /// Toggle the host properties pane without editing document data.
    ToggleProperties,
    /// Switch the host explorer to project documents/pages without editing the project.
    ExplorerPages,
    /// Switch the host explorer to project electrical structure without editing the project.
    ExplorerElectrical,
    /// Open the logical drawing-document editor.
    DrawingDocuments,
    /// Open the sheet and paper manager.
    Sheets,
    /// Review New project without mutating the current session.
    NewProject,
    /// Apply a confirmed replacement after host lifecycle validation.
    ConfirmNewProject {
        /// Explicit permission to discard current unsaved project edits.
        discard: bool,
    },
    /// Native host should choose and open a project, protecting dirty state.
    OpenProject,
    /// Active drawing surface should fit its viewport without a document edit.
    FitDrawing,
    /// Request pivot and quarter-turn for the captured drawing selection.
    RotateSelection,
    /// Request pivot and reflection axis for the captured drawing selection.
    MirrorSelection,
    /// Request a signed drawing offset for the captured selection.
    MoveSelection,
    /// Request axis and exact numeric coordinate for origin alignment.
    AlignSelection,
    /// Request axis for origin distribution between selected extrema.
    DistributeSelection,
    /// Request an existing conductor, placed anchors, and whole route geometry.
    RoutePlacement,
    /// Request annotation text and/or explicit placement.
    LabelPlacement,
    /// Request whole-path geometry.
    PolylinePlacement,
    /// Open portable drawing settings for review/edit.
    DrawingSettings,
    /// Open project-owned company/contact and project fields.
    ProjectMetadata,
    /// Manage reusable company/contact profiles outside document history.
    CompanyProfiles,
    /// Open the registry-generated searchable palette.
    Palette,
    /// Cancel host-owned transient placement without a document edit.
    CancelPlacement,
}
/// Input/placement context preserved across transient UI; replies revalidate it.
pub struct ActionRequest {
    /// Original action identity for a subsequent parameterized invocation.
    pub action: ActionId,
    /// Requested interaction, with no hidden business logic in the host surface.
    pub kind: ActionRequestKind,
    /// Original selection/view/optional anchor and observed revision.
    pub context: ActionContext,
    /// Current settings only for the settings editor request.
    pub settings: Option<DrawingSettings>,
}
/// Observable action outcome; presentation requests are separate from document edits.
pub enum ActionOutcome {
    /// Captured session clipboard contents without editing the drawing.
    Copied,
    /// A paper sheet is available to paste in the current project.
    PageCopied,
    /// Immutable actual-device or cable-assembly inventory observation.
    Bom(Box<BomReport>),
    /// Select existing/new targets after a guarded action, without interpreting labels as IDs.
    Selection(Vec<ecad_domain::ObjectRef>),
    /// Read-only current electrical report; presentation/export does not mutate the document.
    ConnectionReport(Box<ConnectionReport>),
    /// Revision-bound physical conductor/terminal component, separate from continuity.
    PhysicalTrace(Box<PhysicalTrace>),
    /// Captured declared continuity; links, bridges and screens are not extra wires.
    ContinuityTrace(Box<ContinuityTrace>),
    /// Read-only valid draft information; invalid model references remain rejected errors.
    ProjectDiagnostics(Box<ProjectDiagnostics>),
    /// Exact transient geometry for alignment, distribution, rotation, mirroring, or movement.
    LayoutPreview(Box<LayoutPreview>),
    /// Exact transient geometry and ranked snap targets, with no document mutation.
    MovePreview(Box<MovePreview>),
    /// A command/history operation completed, indicating whether document state changed.
    Edited(bool),
    /// Guarded persistence completed; project history is unchanged.
    Saved,
    /// Read-only full union inspector projection.
    Properties(PropertySelection),
    /// Host must collect parameters or perform transient presentation interaction.
    Request(Box<ActionRequest>),
}
/// Invocation failed without bypassing normal model/history/save guarantees.
#[derive(Debug)]
pub enum ActionDispatchError<E> {
    /// Move reference, candidate selection, or original geometry preflight failure.
    MovePreview(MovePreviewError),
    /// Original layout preflight failure, with geometry/model context retained.
    Layout(LayoutError),
    /// The same or an older host input ID was already attempted.
    ReplayedInput(InputId),
    /// Text, IME, modal UI, or a control owns this keyboard input.
    ProtectedInput,
    /// This action does not permit auto-repeat, including native accelerator repeats.
    RepeatedInput,
    /// Shared availability rules rejected invocation.
    Disabled(ActionDisabled),
    /// Parameter variant does not match the handler.
    WrongParameters,
    /// Normal document command/history failure.
    Edit(EditError),
    /// Read-only projection/model validation failure.
    Model(ModelError),
    /// Normal guarded document-save failure with original source preserved.
    Store(E),
}
impl<E: fmt::Display> fmt::Display for ActionDispatchError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReplayedInput(id) => write!(
                f,
                "input {} was already attempted or is out of order",
                id.get()
            ),
            Self::RepeatedInput => f.write_str("this action ignores repeated key-downs"),
            Self::ProtectedInput => f.write_str("the focused control owns keyboard input"),
            Self::Disabled(reason) => write!(f, "action is unavailable: {reason:?}"),
            Self::WrongParameters => f.write_str("parameters do not match the action"),
            Self::MovePreview(error) => error.fmt(f),
            Self::Layout(error) => error.fmt(f),
            Self::Edit(error) => error.fmt(f),
            Self::Model(error) => error.fmt(f),
            Self::Store(error) => error.fmt(f),
        }
    }
}
impl<E: Error + 'static> Error for ActionDispatchError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::MovePreview(error) => Some(error),
            Self::Layout(error) => Some(error),
            Self::Edit(error) => Some(error),
            Self::Model(error) => Some(error),
            Self::Store(error) => Some(error),
            _ => None,
        }
    }
}
