//! Strict bridge request tags and payload envelopes, separate from read projections.
use crate::dto::*;
use serde::Deserialize;
/// Strict request envelope. IDs and exact document values cross JSON as strings.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Request {
    /// Place a new global label, resolving its typed net name within the captured project.
    PlaceNamedLabel {
        /// Captured revision and view.
        context: serde_json::Value,
        /// Existing or new project net name.
        name: String,
        /// Picked location and connection.
        attachment: crate::net_labels::Attachment,
        /// Monotonic input identity.
        input: String,
    },
    /// Place, reposition or remove a global net label in the captured view.
    EditGlobalLabel {
        /// Captured project, view and revision.
        context: serde_json::Value,
        /// Existing placement to move or remove.
        id: Option<String>,
        /// Net identity. Omit to remove.
        net: Option<String>,
        /// Typed destination name when editing a placement by name instead of net identity.
        name: Option<String>,
        /// Exact tip or run attachment.
        attachment: Option<crate::net_labels::Attachment>,
        /// Monotonic host input.
        input: String,
    },
    /// Edit a project-wide named net. Omit id to create, omit name to remove.
    EditNamedNet {
        /// Captured project and revision.
        context: serde_json::Value,
        /// Existing net identity for rename/removal.
        id: Option<String>,
        /// New name for insertion or rename.
        name: Option<String>,
        /// Monotonic host input identity.
        input: String,
    },
    /// Read the user's baseline independently of the active project.
    LoadUserDefaults {},
    /// Validate and replace new-project settings captured from this user's baseline.
    SaveUserDefaults {
        /// Initial baseline reviewed by this editor.
        expected: serde_json::Value,
        /// Proposed drawing settings.
        defaults: serde_json::Value,
        /// Monotonic host input identity.
        input: String,
    },
    /// Preview two ordered picks against the originally captured sheet revision.
    PreviewLineModification {
        /// Active interaction identity.
        session: String,
        /// Graphical path and point on the first side.
        first: (String, [String; 2]),
        /// Boundary path and point, or just a side point for offset.
        second: (Option<String>, [String; 2]),
        /// Radius, setback or parallel distance in micrometres.
        distance: String,
    },
    /// Commit exactly the preview identified by the token.
    CommitLineModification {
        /// Closed preview identity.
        token: String,
        /// Monotonic input identity.
        input: String,
    },
    /// Commit the captured electrical section cut through the registered Delete operation.
    CommitRouteCut {
        /// Closed original-revision proposal identity.
        token: String,
        /// Explicit review of all listed cable/numbering/other-view consequences.
        acknowledged: bool,
        /// Shared monotonic input identity.
        input: String,
    },
    /// Revoke a matching ownership review without affecting the document or a newer review.
    OwnershipCancel {
        /// Exact review to abandon.
        token: String,
        /// Monotonic shared input identity.
        input: String,
    },
    /// Confirm only the retained occurrence review, using the shared input stream.
    OwnershipCommit {
        /// Opaque captured review identity.
        token: String,
        /// Monotonic shared input identity.
        input: String,
    },
    /// Captured adoption of a bundled electrical revision for one exact pinned occurrence.
    SubsystemAdoption {
        /// Strict retained review operation.
        request: crate::SubsystemAdoptionRequest,
    },
    /// Captured cable manufacturer declaration, requirements and actual-core mapping review.
    CableParts {
        /// Strict shared protocol with cable-specific editor values.
        request: crate::CablePartRequest,
    },
    /// Captured manufacturer declaration, requirements and terminal mapping review.
    ManufacturerParts {
        /// Strict review operation, separate from persistence.
        request: crate::ManufacturerPartRequest,
    },
    /// Captured profile, mapping and live label authoring.
    ConnectionLabels {
        /// Strict operation payload.
        request: crate::ConnectionLabelRequest,
    },
    /// Captured hierarchy authoring and explicit sheet navigation.
    Hierarchy {
        /// Strict operation payload.
        request: crate::HierarchyRequest,
    },
    /// Complete or cancel a previously captured wire-list export. No filesystem paths are accepted.
    ReportExport {
        /// Opaque retained report identity.
        token: String,
        /// Explicit chooser cancellation; produces no bytes.
        cancel: bool,
        /// Monotonic shared host input identity.
        input: String,
    },
    /// Reusable cross-project manufacturer catalogue.
    ManufacturerLibrary {
        /// Strict catalogue operation.
        request: crate::ManufacturerLibraryRequest,
    },
    /// Reusable generic cable catalogue operations.
    CableLibrary {
        /// Strict operation payload, separate from persisted library data.
        request: crate::CableLibraryRequest,
    },
    /// Read or operate on the independent symbol catalogue.
    SymbolLibrary {
        /// Strict query or captured registered operation.
        request: crate::SymbolLibraryRequest,
    },
    /// Edit a captured orthogonal route segment through closed geometry proposals.
    RouteSegment {
        /// Strict transport operation, independent of persistence.
        request: crate::RouteSegmentRequest,
    },
    /// Read real drawing-selection eligibility without changing document data.
    DrawingActions {
        /// Captured selection/view/revision.
        context: serde_json::Value,
    },
    /// Captured connection placement with retained identities and closed proposals.
    Wire {
        /// Strict tool operation, separate from persistence data.
        request: crate::WireRequest,
    },
    /// Confirm a captured new-project lifecycle choice through the shared dispatcher.
    NewProject {
        /// Original project/session and focus captured by the review.
        context: serde_json::Value,
        /// Explicit user permission to discard unsaved project changes.
        discard: bool,
        /// Monotonic input identity shared with native requests.
        input: String,
    },

    /// Activate a captured live editor through the shared registered action dispatcher.
    ActivateEditor {
        /// Original active editor and document revisions.
        context: serde_json::Value,
        /// Explicit destination, never inferred from a later active tab.
        target: EditorTarget,
        /// Shared monotonic input identity.
        input: String,
    },
    /// Decode a portable PNG for review without changing document/history.
    ImportPicture {
        /// Base64 PNG content, never a file path or arbitrary URL.
        #[serde(alias = "png")]
        data: String,
    },
    /// Commit a complete picture edit through the shared registered action.
    EditPicture {
        /// Captured document/view/selection revision.
        context: serde_json::Value,
        /// Existing picture identity; None creates a new picture.
        id: Option<String>,
        /// Exact placement and asset; None removes an existing picture.
        values: Option<serde_json::Value>,
        /// Shared monotonic input identity.
        input: String,
    },
    /// Query shared Split/Merge availability for captured selection without changing state.
    TemplateActions {
        /// Original editor revision and selected identities.
        context: serde_json::Value,
    },
    /// Commit or invoke an explicitly targeted template editor operation.
    TemplateOperation {
        /// Captured project and independent editor context.
        context: serde_json::Value,
        /// Registered action identity.
        action: String,
        /// Exact saved source for Open, otherwise absent.
        source: Option<String>,
        /// Closed property values for Apply, otherwise absent.
        values: Option<serde_json::Value>,
        /// Shared monotonic host input identity.
        input: String,
    },
    /// Validate a transient table proposal at its captured editor revision.
    #[serde(alias = "template_geometry_preview")]
    TemplateTablePreview {
        /// Original editor context, retained throughout the gesture.
        context: serde_json::Value,
        /// Registered table operation.
        action: String,
        /// Exact typed table proposal.
        values: serde_json::Value,
        /// Shared monotonic host input identity; also identifies this preview.
        input: String,
    },
    /// Commit exactly the retained successful table preview, without rebuilding it.
    #[serde(alias = "template_geometry_commit")]
    TemplateTableCommit {
        /// Original editor context.
        context: serde_json::Value,
        /// Exact successful preview input identity.
        preview: String,
        /// New shared monotonic input identity.
        input: String,
    },
    /// Protect uncommitted template property fields during native close/quit.
    TemplatePending {
        /// Registered table operation owning these transient fields; absent for inspector fields.
        #[serde(default)]
        table_action: Option<String>,
        /// Captured independent editor context.
        context: serde_json::Value,
        /// Shared monotonic host input identity.
        input: String,
    },
    /// Apply one exact connector transaction through the registered action.
    ConnectorEdit {
        /// Captured project revision and drawing view.
        context: serde_json::Value,
        /// Strict semantic edit; never arbitrary commands.
        edit: crate::connector_edits::Edit,
        /// Shared host input identity.
        input: String,
    },
    /// Place reviewed equipment or an existing device representation at exact coordinates.
    PlaceSymbol {
        /// Existing device-local connector group; required when ambiguous.
        connector: Option<String>,
        /// Complete explicit pin bindings.
        mapping: Option<Vec<crate::symbol_placement::PinBinding>>,
        /// Exact bundled body; absent chooses the generic body.
        symbol: Option<String>,
        /// Captured revision/view.
        context: serde_json::Value,
        /// Existing real device; absent creates equipment.
        device: Option<String>,
        /// Label for new equipment.
        designation: String,
        /// Exact document-space origin in integer micrometres.
        position: [String; 2],
        /// Shared monotonic input identity.
        input: String,
    },
    /// Preview shared primitive geometry without changing draft history.
    SymbolPreview {
        /// Captured definition draft.
        context: serde_json::Value,
        /// Strict primitive proposal.
        edit: serde_json::Value,
    },
    /// Commit only the latest validated primitive proposal.
    CommitSymbolPrimitive {
        /// Opaque closed proposal identity.
        token: String,
        /// Shared monotonic input identity.
        input: String,
    },
    /// Captured installed terminal bridge review.
    TerminalBridges {
        /// Strict retained edit operation.
        request: crate::TerminalBridgeRequest,
    },
    /// Captured junction/splice creation over real free conductor ends.
    Junction {
        /// Strict retained authoring operation.
        request: crate::JunctionRequest,
    },
    /// Captured conductor-only project numbering review.
    WireNumbering {
        /// Captured numbering review operation, independent of persistence.
        request: crate::WireNumberingRequest,
    },
    /// Captured cable grouping operations.
    Cables {
        /// Strict nested operation.
        request: crate::CableRequest,
    },
    /// Explicit electrical endpoint review.
    Termination {
        /// Strict nested review operation.
        request: crate::TerminationRequest,
    },
    /// Review a saved symbol revision for selected occurrences.
    SymbolAdoption {
        /// Captured revision review, mapping preview or closed commit.
        request: crate::SymbolAdoptionRequest,
    },
    /// Review or commit selected sheets' exact saved template revisions.
    TemplateAdoption {
        /// Captured review operation and closed commit.
        request: crate::TemplateAdoptionRequest,
    },
    /// Read central eligibility for the captured symbol-local selection.
    SymbolActions {
        /// Exact project/draft revision and local pin/path selection.
        context: serde_json::Value,
    },
    /// Apply checked symbol-local edits at a captured draft revision.
    SymbolEdit {
        /// Exact project and independent editor revisions.
        context: serde_json::Value,
        /// Strict local geometry/name edit DTO.
        edit: serde_json::Value,
        /// Shared monotonic input identity.
        input: String,
    },
    /// Protect unsaved symbol controls and transient gestures during lifecycle operations.
    SymbolPending {
        /// Captured editor revision.
        context: serde_json::Value,
        /// Controls contain uncommitted fields.
        pending: bool,
        /// A primitive gesture is active.
        gesture: bool,
        /// Shared monotonic input identity.
        input: String,
    },
    /// Resynchronize a full revisioned read projection.
    Snapshot {},
    /// Inspect a captured selection, retaining every applicable property.
    Inspect {
        /// Captured targets and revision, validated by the controller.
        context: serde_json::Value,
    },
    /// Edit one typed property across its applicable selection as one undo operation.
    Edit {
        /// Captured original selection/revision.
        context: serde_json::Value,
        /// Stable property key from registry metadata.
        property: String,
        /// Literal editable value, never an inferred identity.
        value: String,
    },
    /// Apply supported graphical appearance overrides/defaults in one guarded undo operation.
    EditAppearance {
        /// Captured original selection/revision.
        context: serde_json::Value,
        /// Stable property keys; null removes an override instead of copying a default value.
        changes: std::collections::BTreeMap<String, Option<String>>,
    },
    /// Register or explicitly discard uncommitted sheet inspector input for lifecycle protection.
    InspectorPending {
        /// Original targets and revision; never a newly queried selection.
        context: serde_json::Value,
        /// True begins/retains a draft; false explicitly discards it.
        pending: bool,
        /// Shared monotonic native/browser input identity.
        input: String,
    },
    /// Commit the complete captured sheet inspector proposal as one undo operation.
    EditProperties {
        /// Original targets and revision, matching the registered draft.
        context: serde_json::Value,
        /// Typed registry keys; null resets only inheritable fields.
        changes: std::collections::BTreeMap<String, Option<String>>,
        /// Optional exact existing picture replacement/removal, never insertion.
        picture: Option<serde_json::Value>,
        /// Shared monotonic native/browser input identity.
        input: String,
    },
    /// Read saved template choices without opening an editor or importing bodies.
    SavedTemplates {
        /// Original project/session revision and destination context.
        context: serde_json::Value,
    },
    /// Prepare initial values for a new, uncommitted paper sheet.
    NewSheet {
        /// Optional typed creation flow; absent retains the existing sheet-manager draft behavior.
        kind: Option<String>,
        /// Captured document context.
        context: serde_json::Value,
    },
    /// Validate exact paper values and retain a closed sheet-layout proposal.
    PreviewSheet {
        /// Exact saved catalogue observation returned when opening the chooser.
        template_catalog: Option<String>,
        /// Captured document context.
        context: serde_json::Value,
        /// Strict sheet editor strings.
        sheet: serde_json::Value,
        /// Insert rather than replace existing identity.
        create: bool,
    },
    /// Commit exactly the reviewed sheet proposal.
    CommitSheet {
        /// Retained proposal identity.
        token: String,
        /// Monotonic host input identity.
        input: String,
    },
    /// Explicitly remove or reorder one sheet without changing its drawing number or source view.
    ChangeSheet {
        /// Captured document context.
        context: serde_json::Value,
        /// Existing sheet identity.
        id: String,
        /// Destination path for a folder move.
        folder: Option<String>,
        /// remove, move or folder.
        operation: String,
        /// Final ordinal for movement.
        index: usize,
        /// Monotonic host input identity.
        input: String,
    },
    /// Create a named folder in the captured document.
    CreatePageFolder {
        /// Captured destination and revision.
        context: serde_json::Value,
        /// Full document-local folder path.
        path: String,
        /// Monotonic host input identity.
        input: String,
    },
    /// Cancel the retained sheet proposal without editing the project.
    CancelSheet {
        /// Current sheet-entry draft token; required only when protected entry text exists.
        #[serde(default)]
        entries: Option<String>,
    },
    /// Protect a captured transient sheet-entry edit before Preview and invalidate old proposals.
    SheetEntryPending {
        /// Original project/session context.
        context: serde_json::Value,
        /// Exact existing or newly created sheet identity.
        sheet: String,
        /// Shared monotonic input identity.
        input: String,
    },
    /// Discard the retained profile-copy proposal without editing the project.
    CancelProfileImport {},
    /// Reload the host-configured profile file, invalidating old observations/proposals.
    LoadProfiles {},
    /// Save a new or existing company/contact profile outside document history.
    SaveProfile {
        /// Current profile-file observation token.
        token: String,
        /// Existing profile identity; None generates a new identity.
        id: Option<String>,
        /// Nonblank literal display name.
        name: String,
        /// Company/contact keys only, with literal multiline text.
        values: std::collections::BTreeMap<String, String>,
        /// Shared monotonic host input identity.
        input: String,
    },
    /// Prepare a closed project-copy proposal from saved profile values.
    PreviewProfileImport {
        /// Captured document context/revision.
        context: serde_json::Value,
        /// Current profile-file observation token.
        token: String,
        /// Saved profile identity.
        id: String,
        /// Explicit selected field keys; selecting an empty value deliberately clears it.
        fields: Vec<String>,
    },
    /// Apply exactly the reviewed profile copy as one undoable project edit.
    CommitProfileImport {
        /// Retained immutable proposal identity.
        token: String,
        /// Shared monotonic host input identity.
        input: String,
    },
    /// Replace portable project metadata as one registered document edit.
    UpdateMetadata {
        /// Exact saved catalogue observation used by creation-default pickers.
        template_catalog: Option<String>,
        /// Optional reviewed creation-template defaults, applied atomically with the metadata.
        template_defaults: Option<serde_json::Value>,
        /// Original project revision and action context.
        context: serde_json::Value,
        /// Stable catalog keys to literal text; empty values remove entries.
        values: std::collections::BTreeMap<String, String>,
        /// Shared monotonic host input identity.
        input: String,
    },
    /// Replace project fallbacks, retaining every creation preset and named style.
    UpdateDefaults {
        /// Captured document revision and action context.
        context: serde_json::Value,
        /// Strict font/text_height/stroke_width/colour string fields.
        defaults: serde_json::Value,
        /// Shared monotonic host input identity.
        input: String,
    },
    /// Choose an exact attached appearance of the original captured source.
    LocateRepresentation {
        /// Original single-source project context and revision.
        context: serde_json::Value,
        /// Exact drawing identity; must be related to the captured source.
        target: serde_json::Value,
        /// Exact attached sheet identity.
        sheet: String,
        /// Shared monotonic input identity.
        input: String,
    },
    /// Invoke a centrally registered operation through its normal shared dispatcher.
    Action {
        /// Captured original targets/revision.
        context: serde_json::Value,
        /// Stable registry action ID.
        action: String,
        /// One shared monotonic host input identity, encoded losslessly.
        input: String,
    },
    /// Start transient movement with an explicitly selected reference origin.
    BeginMove {
        /// Original view, selection and revision.
        context: serde_json::Value,
        /// Selected label, polyline or terminal anchor.
        reference: serde_json::Value,
    },
    /// Replace the held proposal. Invalid updates invalidate the previous proposal.
    PreviewMove {
        /// Captured workspace grid; omitted requests retain the legacy 5 mm default.
        #[serde(default)]
        grid: crate::GridInput,
        /// Opaque movement lifetime identity.
        session: String,
        /// Exact micrometre coordinate text.
        x: String,
        /// Exact micrometre coordinate text.
        y: String,
        /// Numeric placement bypasses snapping.
        exact: bool,
        /// Temporary pointer snap suppression.
        suppressed: bool,
        /// Explicit ranked candidate, otherwise best.
        candidate: Option<usize>,
        /// Inclusive pointer tolerance in micrometres.
        tolerance_um: u32,
    },
    /// Commit only the retained immutable proposal, through the shared dispatcher.
    CommitMove {
        /// Opaque proposal identity, superseded by every update.
        token: String,
        /// Shared monotonic host input identity.
        input: String,
    },
    /// Begin exact layout with an explicit reference-origin seed pivot/coordinate.
    BeginTransform {
        /// Captured original selection/view/revision.
        context: serde_json::Value,
        /// Selected reference whose exact origin seeds the visible pivot fields.
        reference: serde_json::Value,
        /// Registered rotate, mirror, align or distribute handler kind.
        kind: String,
    },
    /// Replace a held transform, invalidating prior proposals before validation.
    PreviewTransform {
        /// Opaque tool lifetime.
        session: String,
        /// Exact pivot x, or the alignment coordinate for either axis.
        x: String,
        /// Exact pivot y; unused by alignment/distribution.
        y: String,
        /// Explicit quarter-turn or reflection policy.
        operation: String,
    },
    /// Apply only the reviewed retained transform through its original action.
    CommitTransform {
        /// Current proposal token.
        token: String,
        /// Shared host input identity.
        input: String,
    },
    /// Allocate one transient symbol placement proposal without creating equipment.
    BeginSymbol {
        /// Existing device-local connector group.
        connector: Option<String>,
        /// Complete explicit pin bindings retained through previews.
        mapping: Option<Vec<crate::symbol_placement::PinBinding>>,
        /// Exact bundled body; absent chooses the generic body.
        symbol: Option<String>,
        /// Original revision, sheet and view.
        context: serde_json::Value,
        /// Existing equipment, or None for a new generic device.
        device: Option<String>,
        /// New equipment label.
        designation: String,
        /// Initial exact document origin.
        position: [String; 2],
    },
    /// Replace the symbol cursor proposal; invalid updates invalidate the old token.
    PreviewSymbol {
        /// Placement lifetime.
        session: String,
        /// Text and shared coordinate/snap envelope.
        placement: serde_json::Value,
    },
    /// Commit the retained symbol proposal through its registered action.
    CommitSymbol {
        /// Exact latest valid proposal.
        token: String,
        /// Shared monotonic input identity.
        input: String,
    },
    /// Begin a new annotation in the captured view, initially without text.
    BeginAnnotation {
        /// Captured view, revision and action context.
        context: serde_json::Value,
    },
    /// Replace the annotation proposal; invalid updates invalidate its previous token.
    PreviewAnnotation {
        /// Opaque placement lifetime.
        session: String,
        /// Strict text, exact coordinates and snap-choice input envelope.
        placement: serde_json::Value,
    },
    /// Create only the retained annotation proposal through the normal T action.
    CommitAnnotation {
        /// Current valid proposal token.
        token: String,
        /// Shared host input identity.
        input: String,
    },
    /// Begin one retained graphical path in the captured drawing view.
    BeginPath {
        /// Optional shared two-point primitive; omitted means an ordered polyline.
        #[serde(default)]
        primitive: Option<String>,
        /// Original view and revision, retained for normal P commit.
        context: serde_json::Value,
    },
    /// Preview the cursor without accepting a vertex or mutating the document.
    PreviewPath {
        /// Opaque draft lifetime.
        session: String,
        /// Strict exact/pointer coordinate and snap-choice envelope.
        placement: serde_json::Value,
    },
    /// Accept the current reviewed cursor as one draft vertex, consuming its token.
    AddPathVertex {
        /// Current acknowledged proposal identity.
        token: String,
    },
    /// Remove the last accepted draft vertex without touching document history.
    BackPathVertex {
        /// Current acknowledged proposal identity.
        token: String,
    },
    /// Finish only the accepted vertices as one ordinary P creation operation.
    CommitPath {
        /// Current accepted-path proposal.
        token: String,
        /// Shared host input identity.
        input: String,
    },
    /// Route one logical keyboard event using the core keymap and protected-input policy.
    Key {
        /// Captured targets/focus/revision.
        context: serde_json::Value,
        /// Logical printable character or named key.
        key: String,
        /// Explicit Control modifier.
        control: bool,
        /// Explicit Command/Meta modifier.
        meta: bool,
        /// Explicit Alt modifier.
        alt: bool,
        /// Explicit Shift modifier.
        shift: bool,
        /// Native/web key auto-repeat flag.
        repeat: bool,
        /// IME owns this event.
        composing: bool,
        /// Shared monotonic host input ID.
        input: String,
        /// Legacy caller timing hint; the host uses its own monotonic clock across reloads.
        now_ms: u64,
    },
}
