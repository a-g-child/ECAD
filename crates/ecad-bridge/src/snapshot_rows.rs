//! Revisioned project/tree/scene projections, separate from request envelope tags.
use crate::dto::{Target, Token};
use serde::Serialize;
#[derive(Clone, Debug, Serialize)]
pub(crate) struct Snapshot {
    pub global_labels: Vec<crate::net_labels::LabelRow>,
    pub cable_cores: std::collections::BTreeMap<String, Vec<(String, String)>>,
    pub named_nets: Vec<(String, String)>,
    pub project_id: String,
    pub connectors: Vec<crate::connector_edits::ConnectorRow>,
    pub hierarchy_trail: Vec<crate::hierarchy_navigation::TrailStep>,
    pub design_search: Vec<crate::design_search::DesignSearchRow>,
    pub connection_labels: Vec<crate::connection_label_scene::LabelScene>,
    pub hierarchy: Vec<crate::hierarchy_scene::HierarchyScene>,
    pub symbol_editor: Option<crate::symbol_workspace::SymbolEditorRow>,
    pub symbol_tab: Option<crate::symbol_workspace::SymbolTabRow>,
    pub symbol_tabs: Vec<crate::symbol_workspace::SymbolTabRow>,
    pub symbol_choices: Vec<(String, String)>,
    pub symbol_bodies: Vec<crate::symbol_workspace::SymbolBodyRow>,
    pub template_editor: Option<crate::template_rows::TemplateView>,
    pub template_tab: Option<crate::editor_navigation::TemplateTabRow>,
    /// Original context of an uncommitted inspector draft; allows explicit recovery/discard after UI reload.
    pub inspector_pending: Option<serde_json::Value>,
    pub project_handle: String,
    pub template_choices: Vec<crate::project_templates::SavedTemplateRow>,
    pub drawing_documents: Vec<crate::document_rows::DrawingDocumentRow>,
    pub sheets: Vec<crate::sheets::SheetRow>,
    pub drawing_lists: Vec<crate::drawing_list_rows::DrawingListRow>,
    pub sheet_frames: Vec<crate::frame_rows::FrameRow>,
    pub bridge_version: u8,
    pub next_input: String,
    pub revision: Token,
    pub name: String,
    pub path: Option<String>,
    pub dirty: bool,
    pub can_undo_sheet_deletion: bool,
    pub views: Vec<ViewRow>,
    pub objects: Vec<TreeRow>,
    pub scene: Vec<SceneRow>,
    pub object_links: Vec<crate::object_links::ObjectLinkRow>,
    pub actions: Vec<ActionRow>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ViewRow {
    pub id: String,
    pub name: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct TreeRow {
    pub target: Target,
    pub label: String,
    pub parent: Option<Target>,
    pub view: Option<String>,
}
/// Electrical attachments to one junction or splice terminal, across all drawing views.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct JunctionAttachment {
    pub terminal: String,
    pub attached_ends: usize,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct SceneRow {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rectangle_vertices: Option<Vec<[String; 2]>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corner_radii: Option<[String; 4]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route_mode: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route_free_ends: Option<[bool; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route_terminals: Option<[Option<String>; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route_cable: Option<String>,
    pub cable_symbols: Option<[String; 2]>,
    pub terminal_unused: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route_wire_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route_core_mark: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub junction_attached_ends: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route_junctions: Option<[Option<JunctionAttachment>; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route_conductor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<crate::symbol_rows::SymbolRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol_pin: Option<crate::symbol_workspace::SymbolPinRow>,
    #[serde(skip_serializing_if = "crate::text_format_rows::TextFormatRow::is_empty")]
    pub text_format: crate::text_format_rows::TextFormatRow,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub picture: Option<crate::picture_rows::PlacementRow>,
    pub target: Target,
    pub view: String,
    pub label: String,
    pub shape: String,
    pub points: Vec<[f64; 2]>,
    pub colour: String,
    pub width: f64,
    pub line_pattern: &'static str,
    pub text_height: f64,
    pub font: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ActionRow {
    pub id: String,
    pub label: String,
    pub description: String,
    pub category: String,
    pub search_terms: Vec<String>,
    pub enabled: bool,
    pub reason: Option<String>,
    pub shortcuts: Vec<String>,
}
