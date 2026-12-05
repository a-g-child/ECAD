//! Replaceable project IO, separate from the editing model and session.
//!
//! The adapter saves one complete project in an experimental JSON file, using
//! the earliest compatible envelope.
//! Domain structs are not serialized directly. See [`JsonFile`] for save guarantees
//! and [`encode_project`] for deterministic text suitable for Git.

mod conductor_physical_data;
mod device_csv;
mod device_kind_data;
mod internal_link_csv;
mod internal_link_data;
pub use device_csv::{encode_current_device_inventory_csv, encode_device_inventory_csv};
pub use internal_link_csv::{encode_current_internal_links_csv, encode_internal_links_csv};
mod connection_csv;
mod error;
mod identities;
mod instance_ids;
mod json;
mod keymap_json;
mod known_projects;
mod library_error;
mod library_file;
mod library_json;
mod line_pattern_data;
mod profile_file;
mod schema;
mod schema_definition;
mod schema_documents;
mod schema_drawing;
mod schema_drawing_values;
mod schema_metadata;
mod schema_project_templates;
mod schema_reuse;
mod schema_routes;
mod schema_sheets;
mod schema_structure;
mod schema_styled_project;
mod versioned_file;

pub use error::ProjectFileError;
pub use identities::RandomIds;
pub use instance_ids::InstanceIdError;
pub use json::{JsonFile, decode_project, encode_project, migrate_v1};
pub use keymap_json::{KeymapFileError, decode_keymap, encode_keymap};
pub use known_projects::{KnownProjects, UsageScanFailure, UsageScanReport};
pub use library_error::LibraryFileError;
pub use library_file::LibraryFile;
pub use library_json::{decode_library, encode_library};
pub use versioned_file::FileVersion;

pub use connection_csv::{
    ConnectionCsvKind, encode_connection_csv, encode_current_connection_csv,
    encode_current_numbered_connection_csv, encode_current_physical_connection_csv,
    encode_numbered_connection_csv, encode_physical_connection_csv,
};

pub use profile_file::{ProfileFile, ProfileFileError, ProfileSnapshot};

mod template_graphic_data;
mod template_json;
pub use template_json::{TemplateFileError, decode_template_variant, encode_template_variant};

mod library_lock;

mod template_library_error;
mod template_library_file;
mod template_library_json;
pub use template_library_error::TemplateLibraryFileError;
pub use template_library_file::TemplateLibraryFile;
pub use template_library_json::{decode_template_library, encode_template_library};

mod schema_template_bundles;

mod legacy_template_capture;
pub use legacy_template_capture::{
    LegacySheetTemplate, LegacyTemplateCapture, capture_legacy_templates,
};

mod template_pin_data;

mod template_assignment_migration;
pub use template_assignment_migration::{
    TemplateAssignmentMigration, migrate_template_assignments,
    preview_template_assignment_migration,
};

mod schema_template_assignments;

mod template_text_style_data;

mod jpeg_picture;
mod picture_codec;
mod svg_picture;
pub use picture_codec::{
    import_picture, import_png, picture_base64, picture_from_base64, picture_key,
};

mod picture_data;

mod drawing_picture_data;

mod text_format_data;

mod connector_data;
mod symbol_data;

mod symbol_library_error;
mod symbol_library_file;
mod symbol_library_json;
pub use symbol_library_error::SymbolLibraryFileError;
pub use symbol_library_file::SymbolLibraryFile;
pub use symbol_library_json::{decode_symbol_library, encode_symbol_library};

mod csv_file;
pub use csv_file::write_connection_csv;

mod sheet_field_data;

mod terminal_bridge_data;

mod terminal_bridge_csv;
pub use terminal_bridge_csv::{encode_current_terminal_bridges_csv, encode_terminal_bridges_csv};

mod cable_structure_data;

mod cable_structure_csv;
pub use cable_structure_csv::{encode_cable_structure_csv, encode_current_cable_structure_csv};

mod connection_label_data;
mod hierarchy_data;
mod manufacturer_part_data;
mod part_reference_data;

mod connector_import;
pub use connector_import::{
    LegacyConnectorImport, LegacyContactAssignment, import_connector_document,
};

mod part_csv;
pub use part_csv::{encode_current_device_bom_csv, encode_device_bom_csv};

mod cable_part_data;

mod cable_part_csv;
pub use cable_part_csv::{
    encode_cable_bom_csv, encode_cable_part_cores_csv, encode_current_cable_bom_csv,
    encode_current_cable_part_cores_csv,
};

mod reusable_part_data;

mod cable_library_error;
mod cable_library_file;
mod cable_library_json;
pub use cable_library_error::CableLibraryFileError;
pub use cable_library_file::CableLibraryFile;
pub use cable_library_json::{decode_cable_library, encode_cable_library};

mod manufacturer_library_file;
pub use manufacturer_library_file::*;

mod manufacturer_library_data;
pub use manufacturer_library_data::{decode_manufacturer_library, encode_manufacturer_library};

mod manufacturer_catalogue_data;

mod symbol_part_mapping_data;
