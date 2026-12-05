//! Desktop transport/projection boundary. The Rust document remains authoritative.
//! Tauri and the local browser harness both use this crate; the core depends on neither.
mod annotation;
mod connection_label_review;
mod connection_label_rows;
mod connection_label_scene;
mod controller;
mod defaults;
mod diagnostics;
mod document_rows;
mod drawing_list_rows;
mod dto;
mod net_labels;
mod requests;
mod user_defaults;
pub use connection_label_rows::ConnectionLabelRequest;
mod continuity_trace;
mod design_search;
mod drawing_navigation;
mod editor_navigation;
mod frame_rows;
mod layout_tool;
mod line_dimensions;
mod line_snap;
mod line_tool;
mod metadata;
mod movement;
mod object_caption;
mod object_links;
mod path;
mod physical_trace;
mod placement;
mod preview_scene;
mod profiles;
mod project_templates;
mod projection;
mod properties;
mod property_scope;
mod rectangle;
mod saved_template_choices;
mod sheet_creation;
mod sheet_folders;
mod sheets;
mod text_geometry;
pub use controller::DesktopBridge;
pub use dto::{BridgeError, Request, Response};
mod editor_target;
pub use editor_target::EditorTarget;

mod template_artwork_edit;
mod template_graphic_rows;
mod template_rows;
mod template_table_edit;
mod template_table_preview;
mod template_workspace;

mod captured_context;

mod template_selection;

mod template_text_styles;

mod connector_edits;
mod picture_rows;
mod symbol_edits;
mod symbol_placement;
mod symbol_pointer;
mod symbol_reflection_rows;
mod symbol_rows;
mod symbol_workspace;

mod text_format_rows;

mod inspector;
mod ownership_review;

pub use symbol_placement::PinBinding;
mod cable_path_draft;
mod path_edit_draft;
mod route_segment_draft;
mod route_segment_requests;
mod wire_connector;
pub use route_segment_requests::RouteSegmentRequest;
mod route_choices;
mod wire_draft;
mod wire_feedback;
mod wire_requests;
pub use wire_requests::WireRequest;

mod grid;
pub use grid::GridInput;
mod grid_edit;

mod symbol_library;
mod symbol_library_operations;
pub use symbol_library::SymbolLibraryRequest;

mod window_bridge;
pub use window_bridge::{LibraryWindowState, WindowBridge, WindowReply, WindowRole};

mod symbol_sessions;

mod symbol_actions;

mod symbol_artwork;

mod symbol_save_as_new;
mod template_adoption;
mod template_adoption_rows;
mod template_copy;
pub use template_adoption_rows::{
    TemplateAdoptionRequest, TemplateDocumentMapping, TemplateFieldMapping, TemplateSheetMapping,
};

mod symbol_adoption;
pub use symbol_adoption::{AdoptionMapping, SymbolAdoptionRequest};

mod bom_rows;
mod report_export;
mod report_export_snapshot;

mod sheet_fields;

mod sheet_entry_pending;

mod termination_review;
mod termination_rows;
pub use termination_rows::{TerminationMapping, TerminationRequest};

mod cable_review;
mod cable_rows;
pub use cable_rows::CableRequest;

mod wire_numbering_review;
mod wire_numbering_rows;
pub use wire_numbering_rows::WireNumberingRequest;

mod junction_review;
mod junction_rows;
pub use junction_rows::JunctionRequest;

mod snapshot_rows;

mod terminal_bridge_review;
mod terminal_bridge_rows;
pub use terminal_bridge_rows::TerminalBridgeRequest;

mod cable_structure_rows;

mod hierarchy_navigation;
mod hierarchy_review;
mod hierarchy_rows;
mod hierarchy_scene;
pub use hierarchy_rows::HierarchyRequest;
mod connector_profile_rows;

mod manufacturer_part_graph;
mod manufacturer_part_review;
mod manufacturer_part_rows;
mod manufacturer_part_values;
mod part_reference_review;
mod part_review_request;
pub use part_review_request::PartReviewRequest;
pub use part_review_request::PartReviewRequest as ManufacturerPartRequest;
pub use part_review_request::PartReviewRequest as CablePartRequest;
mod cable_part_review;
mod cable_part_rows;
mod cable_part_values;

mod subsystem_adoption_parts;
mod subsystem_adoption_review;
mod subsystem_adoption_rows;
mod subsystem_adoption_values;
pub use part_review_request::PartReviewRequest as SubsystemAdoptionRequest;

mod subsystem_adoption_observations;

mod route_cut;

mod wire_join_target;

mod cable_library;
mod cable_library_operations;
pub use cable_library::CableLibraryRequest;

mod manufacturer_library;
pub use manufacturer_library::ManufacturerLibraryRequest;

mod manufacturer_library_details;

mod manufacturer_catalogue_rows;

mod symbol_part_mapping;

mod builtin_symbols;

mod connection_group_draft;

mod object_label_rows;
