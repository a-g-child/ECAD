//! Independent cable catalogue owner and bounded read projections; no project objects are stored here.
use crate::{controller::DesktopBridge, dto::*};
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf};
#[derive(Default)]
pub(crate) struct CableWorkspace {
    pub path: Option<PathBuf>,
    pub publisher: Option<CablePublisher<CableLibraryFile>>,
    pub pending: bool,
    pub token: String,
}
impl CableWorkspace {
    pub fn load(&mut self) -> Result<(), BridgeError> {
        if self.publisher.is_some() {
            return Ok(());
        }
        let path = self
            .path
            .clone()
            .ok_or_else(|| error("Cable library storage is not configured"))?;
        let store = CableLibraryFile::new(path).with_parent_creation();
        let publisher = match CablePublisher::open(store.clone()) {
            Ok(p) => p,
            Err(CableLibraryFileError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {
                CablePublisher::new(store)
            }
            Err(e) => return Err(error(e)),
        };
        self.token = RandomIds::sheet().map_err(error)?.to_string();
        self.publisher = Some(publisher);
        Ok(())
    }
}
pub(crate) fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("cable_library", e)
}
/// Strict cable catalogue requests; saved DTOs are deliberately different.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum CableLibraryRequest {
    /// Read the observed catalogue without writing or editing the project.
    Query {},
    /// Retain/release unsaved browser-field protection.
    Pending {
        /// Whether the current library form has unfinished input.
        pending: bool,
        /// Observed catalogue identity; stale windows cannot clear another edit.
        expected: String,
        /// Shared monotonic input identity.
        input: String,
    },
    /// Execute one registered operation against an exact observed catalogue.
    Mutate {
        /// Captured project/editor context for registry and project handoff checks.
        context: serde_json::Value,
        /// Registered cable-library action ID.
        action: String,
        /// Observed catalogue token.
        expected: String,
        /// Strict action-specific form payload.
        values: serde_json::Value,
        /// Shared monotonic input identity.
        input: String,
    },
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct CategoryRow {
    pub id: String,
    pub parent: Option<String>,
    pub name: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct GroupRow {
    pub name: String,
    pub properties: Vec<PropertyRow>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct PropertyRow {
    pub label: String,
    pub value: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct PhotoRow {
    pub asset: String,
    pub caption: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct AssetRow {
    pub data: String,
    pub mime: &'static str,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct CableRow {
    pub key: String,
    pub definition: String,
    pub number: String,
    pub sequence: String,
    pub recommended: bool,
    pub removed: bool,
    pub category: Option<String>,
    pub description: String,
    pub tags: Vec<String>,
    pub name: String,
    pub cores: String,
    pub layers: Vec<LayerRow>,
    pub core_layout: BTreeMap<u16, crate::cable_rows::PhysicalRow>,
    pub manufacturer: String,
    pub part_number: String,
    pub reference: String,
    pub attributes: BTreeMap<String, String>,
    pub groups: Vec<GroupRow>,
    pub properties: Vec<PropertyRow>,
    pub photos: Vec<PhotoRow>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct LibraryRow {
    pub token: String,
    pub path: String,
    pub pending: bool,
    pub categories: Vec<CategoryRow>,
    pub revisions: Vec<CableRow>,
    pub assets: BTreeMap<String, AssetRow>,
    pub selected: Option<String>,
    pub category_selection: Option<String>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct CablePreset {
    pub core_layout: BTreeMap<u16, crate::cable_rows::PhysicalRow>,
    pub area_mm2: String,
    pub name: String,
    pub cores: String,
}
pub(crate) fn key(p: CableRef) -> String {
    format!("{}:{}", p.definition, p.revision)
}
pub(crate) fn reference(s: &str) -> Result<CableRef, BridgeError> {
    let (d, r) = s
        .split_once(':')
        .ok_or_else(|| error("Select an exact cable type revision"))?;
    Ok(CableRef {
        definition: d.parse().map_err(error)?,
        revision: r.parse().map_err(error)?,
    })
}
impl DesktopBridge {
    /// Configure independent local cable storage without performing IO.
    /// # Errors
    /// Rejects changing an already observed library location.
    pub fn configure_cable_store(&mut self, path: impl Into<PathBuf>) -> Result<(), BridgeError> {
        if self.cable_library.publisher.is_some() {
            return Err(error("Cable library is already open"));
        }
        self.cable_library.path = Some(path.into());
        Ok(())
    }
    pub(crate) fn cable_library_projection(
        &mut self,
        selected: Option<String>,
    ) -> Result<Response, BridgeError> {
        self.cable_library.load()?;
        let catalog = self
            .cable_library
            .publisher
            .as_ref()
            .expect("loaded")
            .catalog();
        let mut assets = BTreeMap::new();
        let revisions = catalog
            .revisions()
            .map(|r| {
                let p = r.reference();
                let s = r.specification();
                let current = catalog.metadata(p.definition).expect("published");
                let m = catalog.saved_metadata(p).unwrap_or(current);
                for photo in &s.photos {
                    assets
                        .entry(picture_key(&photo.asset))
                        .or_insert_with(|| AssetRow {
                            data: picture_base64(&photo.asset),
                            mime: if photo.asset.format() == PictureFormat::Png {
                                "image/png"
                            } else {
                                "image/jpeg"
                            },
                        });
                }
                CableRow {
                    key: key(p),
                    definition: p.definition.to_string(),
                    number: catalog.revision_number(p).expect("published").to_string(),
                    sequence: catalog.revision_number(p).expect("published").to_string(),
                    recommended: catalog.recommended(p.definition) == Some(p),
                    removed: current.removed,
                    category: m.category.map(|c| c.to_string()),
                    description: m.description.clone(),
                    tags: m.tags.clone(),
                    name: s.name.clone(),
                    layers: s.layers.iter().map(Into::into).collect(),
                    core_layout: s.core_layout.iter().map(|(k, v)| (*k, v.into())).collect(),
                    cores: s.cores.to_string(),
                    manufacturer: s.manufacturer.clone(),
                    part_number: s.part_number.clone(),
                    reference: s.reference.clone(),
                    attributes: s.attributes.clone(),
                    groups: s
                        .groups
                        .iter()
                        .map(|g| GroupRow {
                            name: g.name.clone(),
                            properties: g.properties.iter().map(PropertyRow::from).collect(),
                        })
                        .collect(),
                    properties: s
                        .properties
                        .iter()
                        .map(|p| PropertyRow {
                            label: p.label.clone(),
                            value: p.value.clone(),
                        })
                        .collect(),
                    photos: s
                        .photos
                        .iter()
                        .map(|p| PhotoRow {
                            asset: picture_key(&p.asset),
                            caption: p.caption.clone(),
                        })
                        .collect(),
                }
            })
            .collect();
        Ok(Response {
            cable_library: Some(LibraryRow {
                token: self.cable_library.token.clone(),
                path: self
                    .cable_library
                    .path
                    .as_ref()
                    .expect("configured")
                    .display()
                    .to_string(),
                pending: self.cable_library.pending,
                categories: catalog
                    .categories()
                    .map(|c| CategoryRow {
                        id: c.id.to_string(),
                        parent: c.parent.map(|p| p.to_string()),
                        name: c.name.clone(),
                    })
                    .collect(),
                revisions,
                assets,
                selected,
                category_selection: None,
            }),
            ..Response::default()
        })
    }
    pub(crate) fn cable_library_action(
        &mut self,
        invocation: ActionInvocation,
    ) -> Result<Response, BridgeError> {
        self.require_symbol_library_ready()?;
        let op = match self.registry.get(&invocation.action).map(|d| d.handler) {
            Some(ActionHandler::CableLibrary(op)) => op,
            _ => return Err(error("Choose a cable-library action")),
        };
        self.dispatcher
            .invoke(&self.registry, invocation, Some(&mut self.document))
            .map_err(error)?;
        self.cable_library_open(op)
    }
    pub(crate) fn cable_library_open(
        &mut self,
        op: CableLibraryOperation,
    ) -> Result<Response, BridgeError> {
        if self.cable_library.pending {
            return Err(error("Save or revert cable library fields first"));
        }
        if !matches!(
            op,
            CableLibraryOperation::Browse | CableLibraryOperation::New
        ) {
            return Err(error(
                "Select the cable or category in the cable library first",
            ));
        }
        let mut response = self.cable_library_projection(None)?;
        response.request = Some(
            if op == CableLibraryOperation::New {
                "cable_library_new"
            } else {
                "cable_library"
            }
            .into(),
        );
        Ok(response)
    }
}

impl From<&CableProperty> for PropertyRow {
    fn from(p: &CableProperty) -> Self {
        Self {
            label: p.label.clone(),
            value: p.value.clone(),
        }
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LayerRow {
    id: String,
    parent: Option<String>,
    kind: String,
    name: String,
    slot: Option<u16>,
    fields: BTreeMap<String, String>,
}
impl From<&CableLayer> for LayerRow {
    fn from(l: &CableLayer) -> Self {
        Self {
            id: l.id.clone(),
            parent: l.parent.clone(),
            kind: l.kind.clone(),
            name: l.name.clone(),
            slot: l.slot,
            fields: l.fields.clone(),
        }
    }
}
impl From<LayerRow> for CableLayer {
    fn from(l: LayerRow) -> Self {
        Self {
            id: l.id,
            parent: l.parent,
            kind: l.kind,
            name: l.name,
            slot: l.slot,
            fields: l.fields,
        }
    }
}
