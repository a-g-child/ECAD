//! Editing sessions, reversible commands, and persistence contracts.
//!
//! Callers submit commands against the session's current revision. A rejected or
//! unchanged edit does not consume history or invalidate redo. The document is
//! exposed read-only; desktop integration is not required.
//!
//! ```
//! use ecad_app::{Command, Session};
//! use ecad_domain::{Device, DeviceId, Project, ProjectId};
//! let mut session = Session::new(Project::new(ProjectId::new(1)?));
//! let device = Device::new(DeviceId::new(1)?, "-X1", [])?;
//! session.execute(session.revision(), Command::InsertDevice(device))?;
//! session.undo(session.revision())?;
//! assert_eq!(session.project().devices().count(), 0);
//! session.redo(session.revision())?;
//! assert_eq!(session.project().devices().count(), 1);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod action_defaults;
mod action_dispatch;
mod action_invocation;
mod action_registry;
mod action_types;
mod adoption;
mod bom_actions;
mod command;
mod company_profile;
mod connection_records;
mod connection_report;
mod continuity_report;
mod continuity_trace;
mod layout_dispatch;
mod physical_trace;
mod report_actions;
pub use bom_actions::{BomExportKind, BomKind, BomReport};
pub use continuity_trace::ContinuityTrace;
pub use physical_trace::{PhysicalTrace, PhysicalTraceNode, physical_trace_seed};
mod navigation_actions;
pub use navigation_actions::{DrawingDestination, drawing_destinations};
mod ownership_actions;
mod workspace_actions;
pub use connection_records::ConnectionInternalLink;
pub use continuity_report::{ContinuityGroup, ContinuityNode, ContinuityReport};
pub use ownership_actions::{OwnershipOperation, ownership_root};
mod document;
mod document_error;
mod drawing_command;
mod drawing_document_command;
mod error;
mod input_router;
mod instantiation;
mod keymap;
mod layout;
mod layout_preview;
mod library;
mod move_preview;
mod project_diagnostics;
mod project_usage;
mod project_workspace;
mod property_edits;
mod property_selection;
mod revision;
mod route_command;
mod session;
mod sheet_command;
mod shortcut;
mod transaction;
mod usage_index;
mod versioned_store;
mod workspace_error;

pub use action_dispatch::ActionDispatcher;
pub use action_invocation::{
    ActionDispatchError, ActionInvocation, ActionOutcome, ActionParameters, ActionRequest,
    ActionRequestKind, InputId, InvocationSource,
};
pub use action_registry::{
    ActionDefinition, ActionHandler, ActionInputRequirement, ActionListing, ActionRegistry,
    ActionRepeat, ActionState, DefaultBindings, EditorOperation, RectangleCornerTool,
    WorkspaceLayout,
};
pub use action_types::{
    ActionConfigError, ActionContext, ActionDisabled, ActionFocus, ActionId, BindingScope,
};
pub use adoption::{AdoptionPlan, adoption_plan};
pub use command::Command;
pub use document::{Document, ReloadPolicy};
pub use document_error::DocumentError;
pub use drawing_command::DrawingCommand;
pub use error::EditError;
pub use input_router::{ActionInputRouter, ActionKeyEvent, InputSuppression, KeyRoute};
pub use instantiation::instance_commands;
pub use keymap::{
    EffectiveBinding, EffectiveKeymap, KeymapIssue, KeymapOverrides, ScopedShortcut, compile_keymap,
};
pub use layout::{LayoutAxis, LayoutChange, LayoutError, LayoutOperation, LayoutPlan, layout_plan};
pub use layout_preview::{LayoutPreview, PreviewObject, preview_layout};
pub use library::{
    LibraryPublisher, LibrarySnapshot, Recommendation, VersionedLibraryStore, library_import,
};
pub use move_preview::{MovePlacement, MovePreview, MovePreviewError, SnapChoice, preview_move};
pub use project_usage::{ProjectUsage, RevisionUse};
pub use property_edits::{
    PropertyChange, PropertyEdit, PropertyEditPlan, property_edit_plan, property_patch_plan,
};
pub use property_selection::{
    PropertySelection, SelectionProperty, SelectionValue, inspect_properties,
};
pub use revision::{Revision, SessionEpoch};
pub use route_command::RouteCommand;
pub use session::Session;
pub use shortcut::{
    KeySequence, NamedKey, PhysicalModifiers, ResolvedChord, ShortcutChord, ShortcutKey,
    ShortcutModifiers, ShortcutPlatform,
};
pub use usage_index::{KnownUse, KnownUseIndex, RegisteredUsage, UsageRefreshError, UsageStatus};
pub use versioned_store::{ProjectSnapshot, VersionedProjectStore};

/// Low-level, unconditional IO boundary for fixtures/imports and standalone sessions.
/// Use [`VersionedProjectStore`] through [`Document`] for normal editing with
/// external-change checks. This contract does not track observed file versions.
pub trait ProjectStore {
    /// Concrete adapter failure, preserving structured source information.
    type Error: std::error::Error + Send + Sync + 'static;

    /// Load a fully validated project; no partially loaded document escapes.
    /// # Errors
    /// Reports IO, format, schema, or model validation failures.
    fn load(&self) -> Result<ecad_domain::Project, Self::Error>;

    /// Save the complete document, without altering the editing session.
    /// # Errors
    /// Reports IO or encoding failures. Durability guarantees are adapter-specific.
    fn save(&self, project: &ecad_domain::Project) -> Result<(), Self::Error>;
}

pub use connection_records::{
    ConductorEnd, ConnectionCable, ConnectionConductor, ConnectionDevice, ConnectionState,
    ConnectionSubsystem, ConnectionTerminal,
};
pub use connection_report::ConnectionReport;
pub use project_diagnostics::{DraftDiagnostic, DraftDiagnosticKind, ProjectDiagnostics};

pub use company_profile::{
    CompanyProfile, PROFILE_FIELDS, ProfileError, ProfileFieldChange, ProfileImportPreview,
    preview_profile_import,
};

pub use sheet_command::{
    SheetCommand, SheetPreview, preview_sheet, preview_sheet_in_document,
    preview_sheet_with_template,
};

pub use project_workspace::{
    CloseProjectPolicy, OpenProject, ProjectWorkspace, WorkspaceProjectId,
};
pub use workspace_error::WorkspaceError;

pub use drawing_document_command::DrawingDocumentCommand;

mod template_library;
pub use template_library::{
    TemplateLibrarySnapshot, TemplatePublisher, VersionedTemplateLibraryStore,
    template_library_import,
};

mod template_document;
pub use template_document::{
    TemplateDocument, TemplateDocumentError, TemplateDraftVariant, TemplateEditError,
};

mod template_actions;
pub use template_actions::{
    TableOperation, TemplateActionOutcome, TemplateDispatchError, TemplateOperation,
};

mod template_selection;
pub use template_selection::TemplateSelection;

mod project_creation;
pub use project_creation::new_project;

mod symbol_command;
pub use symbol_command::SymbolCommand;

mod cable_path;
pub use cable_path::{CablePathPreview, preview_cable_path_edit};
mod overview_cable;
pub use overview_cable::{
    next_cable_name, preview_overview_assignment, preview_overview_cable, preview_overview_wire,
};
mod connector_preview;
pub use connector_preview::{
    ConnectorPreview, preview_connector_cable, preview_connector_group, preview_connector_unused,
};
mod symbol_placement;
pub use symbol_placement::{SymbolPlacementPlan, plan_symbol_placement};

mod symbol_draft;
pub use symbol_draft::{SymbolDraft, SymbolDraftCommand, SymbolDuplicate};
mod symbol_actions;
pub use symbol_actions::{
    SymbolActionOutcome, SymbolDispatchError, SymbolOperation, SymbolSelection, symbol_elements,
};

mod copied_page;
mod drawing_delete;
pub use copied_page::CopiedPage;
mod sheet_clipboard;
pub use sheet_clipboard::SheetPaste;
mod electrical_delete;
pub use drawing_delete::{DrawingDeleteError, drawing_delete_plan};
pub use electrical_delete::electrical_delete_plan;
mod connection_preview;
pub use connection_preview::{
    ConnectionChoice, ConnectionError, ConnectionPreview, WireJoinError, WireJoinIds,
    WireJoinPreview, WireJoinTarget, matching_conductors, preview_connection, preview_extend_wire,
    preview_open_wire, preview_wire_join, wire_join_point_on_segment,
};
mod drawing_actions;
mod route_segment;
pub use route_segment::{
    RouteSegmentPreview, nearest_route_segment, preview_remove_route_segment,
    preview_route_segment, preview_route_waypoint,
};

mod symbol_library;
pub use symbol_library::{SymbolLibrarySnapshot, SymbolPublisher, VersionedSymbolLibraryStore};

mod symbol_library_actions;
pub use symbol_library_actions::SymbolLibraryOperation;

mod symbol_editor_actions;

mod symbol_draft_edit;

mod symbol_copy;
pub use symbol_copy::{SymbolSaveTarget, copy_symbol};

mod symbol_adoption;
mod template_adoption;
pub use symbol_adoption::{
    SymbolAdoptionMappings, SymbolAdoptionPreview, preview_symbol_adoption,
    symbol_adoption_selection,
};
pub use template_adoption::{
    TemplateAdoptionError, TemplateAdoptionMappings, TemplateAdoptionPreview,
    preview_template_adoption, preview_template_adoption_fields, preview_template_adoption_scope,
};

mod template_field_mapping;
pub use template_field_mapping::TemplateFieldValueMapping;

mod termination_review;
pub use termination_review::{
    TerminationPreview, TerminationRouteChoice, preview_termination, termination_selection,
};

mod cable_review;
pub use cable_review::{
    CablePreview, CableReviewError, MAX_NEW_CABLE_SPARES, preview_cable_assignment,
    preview_cable_assignment_with_area, preview_cable_assignment_with_spares,
    preview_cable_removal,
};

mod wire_numbering;
pub use wire_numbering::{
    WireNumberChange, WireNumberingError, WireNumberingMode, WireNumberingOptions,
    WireNumberingPreview, numbering_selection, preview_wire_numbering,
};

mod junction_review;
pub use junction_review::{JunctionError, JunctionPreview, MAX_JUNCTION_ENDS, preview_junction};
mod electrical_actions;

mod terminal_bridge_review;
pub use connection_records::ConnectionTerminalBridge;
pub use terminal_bridge_review::{
    TerminalBridgeEdit, TerminalBridgePreview, preview_terminal_bridge,
};

pub use cable_review::preview_cable_structure;

mod connection_cable_structure;
pub use connection_cable_structure::{
    ConnectionCableStructure, ConnectionPair, ConnectionScreenBond, ConnectionShield,
};

mod connection_labels;
pub use connection_labels::{
    ConnectionLabelAttachment, ConnectionLabelContact, ConnectionLabelEdit, ConnectionLabelPreview,
    ConnectionLabelReport, connection_label_reports, preview_connection_label,
};
mod hierarchy_review;
pub use hierarchy_review::{HierarchyEdit, HierarchyPreview, preview_hierarchy};

mod manufacturer_parts;
pub use manufacturer_parts::{
    DeviceBomReport, DeviceBomRow, DevicePartPreview, DevicePartStatus, preview_connector_part,
    preview_device_part, preview_device_part_choice,
};

mod cable_parts;
pub use cable_parts::{
    CableBomReport, CableBomRow, CablePartPreview, CablePartStatus, preview_cable_part,
};

mod subsystem_adoption;
pub use subsystem_adoption::{SubsystemAdoptionPreview, preview_subsystem_adoption};

mod route_cut;
pub use route_cut::{RouteCutPreview, preview_route_cut};

mod cable_library;
pub use cable_library::{CableLibrarySnapshot, CablePublisher, VersionedCableLibraryStore};

mod cable_library_actions;
pub use cable_library_actions::CableLibraryOperation;

mod manufacturer_library;
pub use manufacturer_library::*;

mod manufacturer_library_actions;
pub use manufacturer_library_actions::ManufacturerLibraryOperation;

pub use symbol_placement::{SymbolPlacementPart, plan_mapped_symbol_placement};

mod route_segment_group;
pub use route_segment_group::{preview_route_segments, validate_route_segments};

mod connection_segments;
pub use connection_segments::{
    ConnectionSegmentsPreview, preview_connection_segments, validate_connection_segments,
};

mod line_modify;
pub use line_modify::{LineModification, LineOperation};
mod path_dispatch;
