//! Headless electrical objects and invariant-preserving edits.
//!
//! This crate has no IO, serialization, desktop, or database dependencies.
//! Devices own terminals; conductors reference terminals independently of any
//! drawing geometry. Unassigned conductor ends are valid unfinished engineering.
//!
//! ```
//! use ecad_domain::{Device, DeviceId, Project, ProjectId};
//! let mut project = Project::new(ProjectId::new(1)?);
//! let device = Device::new(DeviceId::new(1)?, "-X1", [])?;
//! project.insert_device(device)?;
//! assert_eq!(project.devices().count(), 1);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod adoption_changes;
mod connector;
pub use connector::{Connector, ConnectorError, ConnectorRef};
mod cable;
mod cable_path;
mod cable_path_properties;
mod device_kind;
pub use device_kind::DeviceKind;
mod conductor_physical;
pub use conductor_physical::{
    ConductorPhysical, ConductorPhysicalError, CoreMark, NominalArea, PhysicalColours,
};
mod drawing_document;
mod drawing_document_info;
mod drawing_error;
mod drawing_list;

pub use project::global_label::{GlobalLabel, NetAttachment};
mod drawing_objects;
mod drawing_style;
mod line_pattern;
pub use line_pattern::LinePattern;
mod drawing_transform;
mod drawing_values;
mod error;
mod hierarchy;
mod identity;
mod internal_link;
pub use identity::{InternalLinkId, NetId};
pub use internal_link::InternalLink;
mod line_construction;
pub use line_construction::{LineCapture, LineRelation, LineTracking};
mod connection_path;
mod drafting_intersections;
mod library;
mod objects;
mod project;
mod project_documents;
mod project_metadata;
mod project_sheets;
mod property;
mod property_error;
mod property_registry;
mod reuse;
mod reuse_error;
mod route;
mod route_error;
pub use connection_path::{ConnectionPath, PathError};
mod route_geometry;
mod route_parallel_spacing;
mod route_simplification;
mod sheet;
mod sheet_defaults;
mod sheet_frame;
pub use drafting_intersections::{SnapPrimitive, visit_drafting_intersections};
mod snapping;

pub use adoption_changes::{ObjectChanges, RevisionChanges};
pub use cable::{Cable, CableEndpoint};
pub use drawing_document::DrawingDocument;
pub use drawing_error::DrawingError;
pub use drawing_objects::{DrawingLabel, DrawingPolyline, DrawingView};
pub use drawing_style::{
    Appearance, DrawingRole, DrawingSettings, DrawingStyle, DrawingValues, StylePatch,
};
pub use drawing_values::{DrawingColour, DrawingLength, DrawingPoint, FontFamily};
pub use error::ModelError;
pub use hierarchy::{InterfacePort, MAX_SUBSYSTEM_DEPTH, Subsystem};
pub use identity::{AnchorId, ConnectorId, DrawingDocumentId, ProfileId, RouteId, SheetId};
pub use identity::{
    CableId, ConductorId, DefinitionId, DefinitionRevisionId, DeviceId, IdError, InterfacePortId,
    ProjectId, SubsystemId, TerminalId,
};
pub use identity::{LabelId, PolylineId, StyleId, ViewId};
pub use library::{LibraryError, SubsystemLibrary};
pub use objects::{Conductor, Device, End, Terminal};
pub use project::{Project, SymbolCableLink, validate_wire_number_text};
pub use property::{
    ObjectRef, PropertyAccess, PropertyDescriptor, PropertyId, PropertyObservation, PropertyOrigin,
    PropertyOwnership, PropertyReferenceKind, PropertyRestriction, PropertyState, PropertyValue,
    PropertyValueKind,
};
pub use property_error::PropertyError;
pub use property_registry::PROPERTY_IDS;
pub use reuse::{
    DefinitionRef, InstanceBinding, InstanceIds, InstanceLimits, InstancePlan, InstanceState,
    MAX_INSTANCE_OBJECTS, SubsystemRevision,
};
pub use reuse_error::ReuseError;
pub use route::{AnchorLayout, DrawingRoute, RouteEdit, RouteLayout, RouteMode, TerminalAnchor};
pub use route_error::RouteError;

pub use snapping::{
    DrawingGrid, SnapCandidate, SnapEnd, SnapQuadrant, SnapQuery, SnapSettings, SnapTarget,
};

pub use drawing_transform::{DrawingTransform, MirrorAxis, QuarterTurn};

pub use project_metadata::{MetadataField, ProjectMetadata};

pub use drawing_list::{DrawingListEntry, DrawingListPage};
pub use sheet::{DrawingSheet, SheetError, SheetPaper, SheetViewPlacement};
pub use sheet_defaults::{DrawingTemplateDefaults, SheetKind};
pub use sheet_frame::{FrameCell, FrameField, FrameRect, SheetFrame, SheetTemplate};

pub use drawing_document_info::{
    DrawingDocumentError, DrawingDocumentLayout, ProjectDrawingDocument,
};

mod primitive_geometry;
mod template_border_snap;
mod template_graphic;
mod template_graphic_placement;
pub use primitive_geometry::GraphicPrimitive as TemplatePrimitive;
pub use primitive_geometry::{DrawingRectangle, GraphicPrimitive, regular_polygon};
mod template_layout;
pub use identity::TemplateGraphicId;
pub use template_graphic::{TemplateGraphic, TemplateGraphicShape};
mod template_margin_layout;
pub use template_border_snap::{
    MarginEdge, TableBorderDrag, TableBorderPlacement, table_border_placement,
};
mod template_table;
mod template_table_edit;
mod template_table_insert;
mod template_table_layout;
pub use identity::{
    TemplateCellId, TemplateDefinitionId, TemplateFieldId, TemplateRevisionId, TemplateTableId,
    TemplateVariantId,
};
pub use template_layout::{SavedTemplateVariant, TemplateLayout, TemplateVariantRef};
pub use template_table::{
    TemplateCell, TemplateError, TemplateTable, TemplateText, TemplateTextRun,
    resolve_template_text,
};
pub use template_table_edit::{MergeContents, TableAxis, TableEditError};
pub use template_table_insert::TableGrowthAnchor;

mod legacy_template_layout;

mod template_library;
pub use template_library::{
    TemplateLibrary, TemplateLibraryError, TemplateRevision, TemplateRevisionRef,
};

mod project_templates;

mod template_assignment;
pub use template_assignment::{
    SheetTemplateAssignment, TemplateAssignmentError, TemplateAssignments,
};

mod template_cell_selection;

mod template_text_style;
pub use template_text_style::{TemplateTextStyle, TemplateTextStyles};

mod picture;
pub use picture::{
    MAX_PICTURE_BYTES, MAX_PICTURE_PIXELS, Picture, PictureAsset, PictureError, PictureFit,
    PictureFormat,
};

pub use identity::PictureId;
mod drawing_pictures;
pub use drawing_pictures::DrawingPicture;

mod template_cell_text_layout;
pub use template_cell_text_layout::TemplateCellTextLayout;

mod text_format;
pub use text_format::{TextFormat, TextFormatError, TextHorizontal, TextVertical};

mod symbol;
mod symbol_content;
mod symbol_error;
mod symbol_validation;
pub use identity::{SymbolDefinitionId, SymbolPinId, SymbolRepresentationId, SymbolRevisionId};
pub use primitive_geometry::validate_graphic_path;
pub use symbol::{
    SymbolLayout, SymbolPin, SymbolRef, SymbolRepresentation, SymbolRevision, SymbolTerminal,
};
pub use symbol_content::SymbolContent;
pub use symbol_error::SymbolError;
pub use symbol_validation::{SymbolIssue, SymbolIssueKind};

mod symbol_library;
pub use symbol_library::{SymbolCategory, SymbolLibrary, SymbolLibraryError, SymbolMetadata};

pub use identity::SymbolCategoryId;

mod symbol_artwork;
pub use symbol_artwork::*;

pub use identity::SymbolArtworkId;

mod sheet_fields;
pub use sheet_fields::{SheetFieldDefinition, SheetFieldError, SheetFieldRef, SheetFieldType};

mod terminal_bridge;
pub use identity::TerminalBridgeId;
pub use terminal_bridge::{TerminalBridge, TerminalBridgeError};

mod cable_structure;
pub use cable_structure::{
    CablePair, CableShield, CableStructure, CableStructureError, ScreenBond,
};
pub use identity::{PairId, ScreenBondId, ShieldId};

mod hierarchy_drawing;
pub use hierarchy_drawing::{
    HierarchyContinuation, HierarchyDrawing, HierarchyDrawingError, HierarchyNode,
};

mod connection_label;
mod connector_profile;
pub use connection_label::{
    ConnectionLabel, ConnectionLabelComposition, ConnectionLabelError, ConnectionLabelFace,
    connection_label_point,
};
pub use connector_profile::{
    ConnectorContact, ConnectorFace, ConnectorOppositeFace, ConnectorProfile,
    ConnectorProfileContent, ConnectorProfileRef, ContactKind,
};
pub use identity::{ConnectionLabelId, ConnectorProfileId, ConnectorProfileRevisionId, ContactId};

mod manufacturer_part;
mod part_assignment;
mod part_compatibility;
pub use identity::{ManufacturerPartId, ManufacturerPartRevisionId, PartTerminalId};
pub use manufacturer_part::{
    ConnectorInterface, ManufacturerPart, ManufacturerPartContent, ManufacturerPartRef,
    PartContactGender, PartKind, PartTerminal, TerminalRole,
};
pub use part_assignment::{
    DevicePartRequirements, DevicePartState, PartAssignment, PartError, PartFinding,
    PartFindingCode, TerminalRequirement,
};

mod cable_part;
mod cable_part_assignment;
mod cable_part_compatibility;
pub use cable_part::{CablePart, CablePartConstruction, CablePartContent, CablePartCore};
pub use cable_part_assignment::{
    CablePartAssignment, CablePartError, CablePartFinding, CablePartFindingCode, CablePartState,
    CoreRequirement,
};
pub use identity::PartCoreId;

mod reusable_parts;
pub use reusable_parts::InstanceParts;

mod cable_definition;
mod cable_layers;
pub use cable_layers::CableLayer;
mod cable_library;
pub use cable_definition::{
    CablePhoto, CableProperty, CablePropertyGroup, CableRef, CableRevision, CableSpecification,
};
pub use cable_library::{CableCategory, CableLibrary, CableLibraryError, CableMetadata};
pub use identity::{CableCategoryId, CableDefinitionId, CableRevisionId};

mod manufacturer_library;
pub use manufacturer_library::*;

mod manufacturer_catalogue;
pub use manufacturer_catalogue::*;

pub use identity::ManufacturerConnectionId;

mod mapping_mode;
pub use mapping_mode::MappingMode;
mod occurrence_part_mapping;
pub use occurrence_part_mapping::{OccurrencePartMapping, PartReferenceBinding};
mod symbol_part_mapping;
pub use symbol_part_mapping::{
    PartConnectionRef, SymbolPartMapping, SymbolPartMappings, part_mapping_connections,
};

mod route_segment_group;

mod object_label;
pub use object_label::ObjectLabelOwner;
