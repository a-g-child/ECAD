//! Explicit bridge-v1 JSON DTOs, separate from domain structs and project persistence.
pub(crate) use crate::EditorTarget;
use ecad_app::*;
use ecad_domain::*;
use serde::{Deserialize, Serialize};

/// A recoverable host/projection error; rejected requests preserve the live document.
#[derive(Clone, Debug, Serialize)]
pub struct BridgeError {
    /// Stable broad category for host recovery.
    pub code: String,
    /// Context retained for user-visible diagnostics.
    pub message: String,
}
impl std::fmt::Display for BridgeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for BridgeError {}
impl BridgeError {
    pub(crate) fn new(code: &str, error: impl std::fmt::Display) -> Self {
        Self {
            code: code.into(),
            message: error.to_string(),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Token {
    pub epoch: String,
    pub sequence: String,
}
impl From<Revision> for Token {
    fn from(r: Revision) -> Self {
        Self {
            epoch: r.epoch().get().to_string(),
            sequence: r.get().to_string(),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Target {
    pub kind: String,
    pub id: String,
}
impl Target {
    pub fn object(&self) -> Result<ObjectRef, BridgeError> {
        macro_rules! parse {
            ($variant:ident) => {
                ObjectRef::$variant(
                    self.id
                        .parse()
                        .map_err(|e| BridgeError::new("invalid_target", e))?,
                )
            };
        }
        Ok(match self.kind.as_str() {
            "object_label" => parse!(ObjectLabel),
            "symbol" => parse!(Symbol),
            "device" => parse!(Device),
            "terminal" => parse!(Terminal),
            "subsystem" => parse!(Subsystem),
            "port" => parse!(Port),
            "conductor" => parse!(Conductor),
            "cable" => parse!(Cable),
            "view" => parse!(View),
            "picture" => parse!(Picture),
            "label" => parse!(Label),
            "polyline" => parse!(Polyline),
            "anchor" => parse!(Anchor),
            "route" => parse!(Route),
            _ => return Err(BridgeError::new("invalid_target", "Unknown object kind")),
        })
    }
}
impl From<ObjectRef> for Target {
    fn from(o: ObjectRef) -> Self {
        let (kind, id) = match o {
            ObjectRef::ObjectLabel(owner) => ("object_label", owner.to_string()),
            ObjectRef::Symbol(id) => ("symbol", id.to_string()),
            ObjectRef::Picture(id) => ("picture", id.to_string()),
            ObjectRef::Device(id) => ("device", id.to_string()),
            ObjectRef::Terminal(id) => ("terminal", id.to_string()),
            ObjectRef::Subsystem(id) => ("subsystem", id.to_string()),
            ObjectRef::Port(id) => ("port", id.to_string()),
            ObjectRef::Conductor(id) => ("conductor", id.to_string()),
            ObjectRef::CablePath { cable: id, .. } | ObjectRef::Cable(id) => {
                ("cable", id.to_string())
            }
            ObjectRef::View(id) => ("view", id.to_string()),
            ObjectRef::Label(id) => ("label", id.to_string()),
            ObjectRef::Polyline(id) => ("polyline", id.to_string()),
            ObjectRef::Anchor(id) => ("anchor", id.to_string()),
            ObjectRef::Route(id) => ("route", id.to_string()),
        };
        Self {
            kind: kind.into(),
            id,
        }
    }
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Context {
    #[serde(default)]
    pub symbol_selection: Option<crate::symbol_workspace::SymbolSelectionRow>,
    #[serde(default)]
    pub symbol_selections: Vec<crate::symbol_workspace::SymbolSelectionRow>,
    #[serde(default)]
    pub editor: Option<Token>,
    #[serde(default)]
    pub template_selection: Option<crate::template_selection::SelectionRow>,
    pub revision: Token,
    pub selection: Vec<Target>,
    #[serde(default)]
    pub route_segment: Option<usize>,
    #[serde(default)]
    pub route_segments: std::collections::BTreeMap<String, std::collections::BTreeSet<usize>>,
    #[serde(default)]
    pub cable_segments: std::collections::BTreeMap<String, std::collections::BTreeSet<usize>>,
    pub view: Option<String>,
    pub sheet: Option<String>,
    pub sheet_folder: Option<String>,
    /// Document branch targeted by a tree action.
    pub sheet_document: Option<String>,
    pub focus: String,
}
pub use crate::requests::Request;
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ObjectNavigationRow {
    pub revision: Token,
    pub target: Target,
    pub sheet: Option<String>,
    pub explorer: bool,
}
/// Captured drawing target for a host tool or connector dialog.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct DrawingRequestContext {
    pub revision: Token,
    pub view: String,
    pub sheet: Option<String>,
    pub selection: Vec<Target>,
    pub focus: &'static str,
}
/// One bridge-v1 response. Fields are transport data, never mutable authoritative model access.
#[derive(Clone, Debug, Serialize, Default)]
pub struct Response {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) line_session: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) line_preview: Option<crate::line_tool::LinePreview>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) drawing_context: Option<DrawingRequestContext>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) folder_target: Option<crate::sheet_folders::FolderTarget>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) route_cut: Option<crate::route_cut::RouteCutRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) bom: Option<crate::bom_rows::BomRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) ownership: Option<crate::ownership_review::OwnershipRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) object_locations: Option<crate::drawing_navigation::DrawingLocationsRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) object_pick: Option<ObjectPickRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) object_navigation: Option<ObjectNavigationRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) drawing_action_reasons: Option<std::collections::BTreeMap<String, Option<String>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) subsystem_adoption: Option<crate::subsystem_adoption_rows::ReviewRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) cable_parts: Option<crate::cable_part_rows::ReviewRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) manufacturer_parts: Option<crate::manufacturer_part_rows::ReviewRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) sheet_entry_pending: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) template_adoption: Option<crate::template_adoption_rows::TemplateAdoptionRow>,
    pub(crate) route_segment: Option<crate::route_segment_requests::RouteSegmentRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) manufacturer_library: Option<crate::manufacturer_library::Row>,
    pub(crate) cable_library: Option<crate::cable_library::LibraryRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) cable_preset: Option<crate::cable_library::CablePreset>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) symbol_library: Option<crate::symbol_library::LibraryRow>,
    pub(crate) library_selection: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) library_revision_number: Option<String>,
    pub(crate) drawing_actions: Option<std::collections::BTreeMap<String, bool>>,
    pub(crate) wire: Option<crate::wire_requests::WireRow>,
    pub(crate) select: Option<Vec<Target>>,
    pub(crate) imported_picture: Option<crate::picture_rows::ImportedPictureRow>,
    pub(crate) template_actions: Option<std::collections::BTreeMap<String, bool>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) symbol_actions: Option<std::collections::BTreeMap<String, bool>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) cables: Option<crate::cable_rows::CableReviewRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) hierarchy: Option<crate::hierarchy_rows::ReviewRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) connection_labels: Option<crate::connection_label_rows::ReviewRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) terminal_bridges: Option<crate::terminal_bridge_rows::TerminalBridgeRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) junction: Option<crate::junction_rows::JunctionRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) wire_numbering: Option<crate::wire_numbering_rows::WireNumberingRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) termination: Option<crate::termination_rows::TerminationRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) symbol_adoption: Option<crate::symbol_adoption::AdoptionRow>,
    pub(crate) table_preview: Option<crate::template_table_preview::TablePreviewRow>,
    pub(crate) snapshot: Option<Snapshot>,
    pub(crate) properties: Option<Vec<PropertyRow>>,
    pub(crate) report: Option<Vec<Vec<String>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) physical_trace: Option<crate::physical_trace::TraceRow>,
    pub(crate) diagnostics: Option<crate::diagnostics::DiagnosticsRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) wire_export: Option<crate::report_export::WireExportRow>,
    pub(crate) request: Option<String>,
    pub(crate) message: Option<String>,
    pub(crate) movement: Option<MoveRow>,
    pub(crate) transform: Option<TransformRow>,
    pub(crate) annotation: Option<TextPlacementRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) symbol_placement: Option<TextPlacementRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) symbol_primitive: Option<crate::symbol_edits::SymbolPrimitiveRow>,
    pub(crate) path: Option<PathRow>,
    pub(crate) defaults: Option<crate::defaults::DefaultsRow>,
    pub(crate) metadata: Option<Vec<crate::metadata::MetadataRow>>,
    pub(crate) project_templates: Option<crate::project_templates::TemplateCatalog>,
    pub(crate) activate_sheet: Option<String>,
    pub(crate) profiles: Option<crate::profiles::ProfileCatalog>,
    pub(crate) profile_import: Option<crate::profiles::ImportRow>,
    pub(crate) sheet_templates: Option<Vec<crate::project_templates::SavedTemplateRow>>,
    pub(crate) sheet_draft: Option<crate::sheets::SheetRow>,
    pub(crate) sheet_preview: Option<crate::sheets::SheetPreviewRow>,
}
pub(crate) use crate::snapshot_rows::*;
#[derive(Clone, Debug, Serialize)]
pub(crate) struct PropertyRow {
    /// Exact document-space coordinates for unit-aware read-only presentation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coordinates: Option<Vec<[String; 2]>>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub ellipse: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub arc: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub sampled_fillet: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artwork_vertices: Option<Vec<[String; 2]>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corner_radii: Option<[String; 4]>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<(String, String)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub axes: Option<[Option<String>; 2]>,
    pub scope: String,
    pub key: String,
    pub label: String,
    pub kind: String,
    pub display: String,
    pub value: Option<String>,
    pub mixed: bool,
    pub editable: bool,
    pub applicable: usize,
    pub unsupported: usize,
    pub restricted: usize,
    pub origin: String,
    pub reason: String,
}

/// Transient read projection; commit accepts its token rather than client geometry.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct MoveRow {
    pub session: String,
    pub token: String,
    pub x: String,
    pub y: String,
    pub scene: Vec<SceneRow>,
    pub candidates: usize,
    pub chosen: Option<usize>,
    pub snap: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub snap_sources: Vec<Target>,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct TransformRow {
    pub session: String,
    pub token: String,
    pub x: String,
    pub y: String,
    pub operation: String,
    pub scene: Vec<SceneRow>,
    pub valid: bool,
    pub changed: bool,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct TextPlacementRow {
    #[serde(flatten)]
    pub placement: MoveRow,
    pub text: String,
    pub valid: bool,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TextPlacementInput {
    #[serde(default)]
    pub grid: crate::GridInput,
    pub text: String,
    pub x: String,
    pub y: String,
    pub exact: bool,
    pub suppressed: bool,
    pub candidate: Option<usize>,
    pub tolerance_um: u32,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct PathRow {
    #[serde(flatten)]
    pub placement: MoveRow,
    pub vertices: Vec<[String; 2]>,
    pub rubber: Option<SceneRow>,
    pub can_add: bool,
    pub can_finish: bool,
}

/// Captured host picking context; candidates and hit geometry remain renderer-local.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ObjectPickRow {
    pub revision: Token,
    pub view: String,
    pub sheet: Option<String>,
}
