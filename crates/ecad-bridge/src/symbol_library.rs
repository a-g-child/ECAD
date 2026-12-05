//! Lazy external symbol catalogue ownership, distinct from project history and editor drafts.
use crate::{controller::DesktopBridge, dto::*, symbol_workspace::SymbolBodyRow};
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::Arc};
#[derive(Default)]
pub(crate) struct LibraryWorkspace {
    pub pending: bool,
    pub path: Option<PathBuf>,
    pub publisher: Option<SymbolPublisher<SymbolLibraryFile>>,
}
impl LibraryWorkspace {
    pub fn load(&mut self) -> Result<(), BridgeError> {
        if self.publisher.is_some() {
            return Ok(());
        }
        let path = self.path.clone().ok_or_else(|| {
            BridgeError::new("symbol_library", "Symbol library storage is not configured")
        })?;
        let store = SymbolLibraryFile::new(path).with_parent_creation();
        self.publisher = Some(match SymbolPublisher::open(store.clone()) {
            Ok(p) => p,
            Err(SymbolLibraryFileError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {
                SymbolPublisher::new(store)
            }
            Err(e) => return Err(BridgeError::new("symbol_library", e)),
        });
        Ok(())
    }
    pub fn catalog(&self) -> &SymbolLibrary {
        self.publisher.as_ref().expect("loaded library").catalog()
    }
}
/// Read-only query or centrally registered mutation of the symbol catalogue.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum SymbolLibraryRequest {
    /// Protect/revert pending browser fields without changing persisted catalogue contents.
    Pending {
        /// Whether unsaved browser fields need a lifecycle guard.
        pending: bool,
        /// Shared monotonic input identity.
        input: String,
    },
    /// Load/read complete catalogue projections without changing document state.
    Query {},
    /// Execute one captured catalogue/editor handoff operation.
    Mutate {
        /// Original project and active editor revision.
        context: serde_json::Value,
        /// Registered symbol-library action identity.
        action: String,
        /// Strict operation fields with exact identities.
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
pub(crate) struct LibraryBodyRow {
    pub source: &'static str,
    pub definition: String,
    pub number: Option<String>,
    pub recommended: bool,
    pub category: Option<String>,
    pub description: String,
    pub tags: Vec<String>,
    pub removed: bool,
    pub body: SymbolBodyRow,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct LibraryRow {
    pub pending: bool,
    pub assignments: Vec<AssignmentRow>,
    pub path: String,
    pub categories: Vec<CategoryRow>,
    pub revisions: Vec<LibraryBodyRow>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct AssignmentRow {
    pub symbol: String,
    pub part: String,
    pub label: String,
    pub default: bool,
}
pub(crate) fn reference(key: &str) -> Result<SymbolRef, BridgeError> {
    let (d, r) = key
        .split_once(':')
        .ok_or_else(|| BridgeError::new("symbol_library", "Choose an exact symbol revision"))?;
    Ok(SymbolRef {
        definition: d.parse().map_err(|e| BridgeError::new("identity", e))?,
        revision: r.parse().map_err(|e| BridgeError::new("identity", e))?,
    })
}
pub(crate) fn builtin() -> SymbolRevision {
    SymbolRevision::generic_two_pin(
        SymbolRef {
            definition: SymbolDefinitionId::new(u128::MAX - 100).expect("constant"),
            revision: SymbolRevisionId::new(u128::MAX - 101).expect("constant"),
        },
        [
            SymbolPinId::new(u128::MAX - 102).expect("constant"),
            SymbolPinId::new(u128::MAX - 103).expect("constant"),
        ],
    )
    .expect("valid built-in")
}
pub(crate) fn presets() -> impl Iterator<Item = SymbolRevision> {
    std::iter::once(builtin()).chain(crate::builtin_symbols::connectors())
}
pub(crate) fn body_row(body: &SymbolRevision) -> SymbolBodyRow {
    SymbolBodyRow {
        connector_contacts: body.connector_contacts(),
        key: crate::symbol_workspace::key(body.reference()),
        name: body.name().into(),
        preset: false,
        library: true,
        pins: crate::symbol_artwork::pins(body.content()),
        artwork: crate::symbol_artwork::rows(body.content()),
        strokes: body
            .strokes()
            .iter()
            .map(|s| {
                s.iter()
                    .map(|p| [p.x.to_string(), p.y.to_string()])
                    .collect()
            })
            .collect(),
    }
}
impl DesktopBridge {
    /// Configure external symbol storage without reading or writing it.
    /// # Errors
    /// Rejects replacing an already observed catalogue binding.
    pub fn configure_symbol_store(&mut self, path: impl Into<PathBuf>) -> Result<(), BridgeError> {
        if self.symbol_library.publisher.is_some() {
            return Err(BridgeError::new(
                "symbol_library",
                "Symbol library is already open",
            ));
        }
        self.symbol_library.path = Some(path.into());
        Ok(())
    }
    pub(crate) fn symbol_library_projection(&mut self) -> Result<Response, BridgeError> {
        self.symbol_library.load()?;
        let sources = self.manufacturer_review_sources();
        let mut assignments = Vec::new();
        if self.manufacturer_store_configured() && sources.warning.is_none() {
            let parts = self.manufacturer_library_catalog();
            for map in parts
                .mappings
                .maps()
                .iter()
                .filter(|m| parts.mappings.for_pair(m.symbol, m.part) == Some(*m))
            {
                if let Some(part) = parts
                    .part(map.part)
                    .filter(|_| !parts.is_removed(map.part.definition))
                {
                    assignments.push(AssignmentRow {
                        symbol: crate::symbol_workspace::key(map.symbol),
                        part: crate::manufacturer_part_values::key(map.part),
                        label: format!(
                            "{} {}",
                            part.content().manufacturer,
                            part.content().order_code
                        ),
                        default: parts
                            .mappings
                            .for_symbol(map.symbol)
                            .is_some_and(|default| default.part == map.part),
                    });
                }
            }
        }
        let catalog = self.symbol_library.catalog();
        self.validate_library_project(catalog)?;
        let mut revisions = Vec::new();
        let mut push = |body: &SymbolRevision, source, metadata: Option<&SymbolMetadata>| {
            revisions.push(LibraryBodyRow {
                source,
                definition: body.reference().definition.to_string(),
                number: if source == "builtin" {
                    Some("1".into())
                } else {
                    catalog
                        .revision_number(body.reference())
                        .map(|n| n.to_string())
                },
                recommended: source == "builtin"
                    || catalog.recommended(body.reference().definition) == Some(body.reference()),
                category: metadata.and_then(|m| m.category).map(|v| v.to_string()),
                description: metadata.map(|m| m.description.clone()).unwrap_or_default(),
                tags: metadata.map(|m| m.tags.clone()).unwrap_or_default(),
                removed: metadata.is_some_and(|m| m.removed),
                body: body_row(body),
            });
        };
        for b in catalog.revisions() {
            push(b, "library", catalog.metadata(b.reference().definition));
        }
        for b in self.document.session().project().symbol_revisions() {
            push(b, "project", None);
        }
        for preset in presets() {
            let id = preset.reference().definition;
            if catalog.metadata(id).is_none() && !catalog.excluded_presets().contains(&id) {
                push(&preset, "builtin", None);
            }
        }
        Ok(Response {
            symbol_library: Some(LibraryRow {
                assignments,
                pending: self.symbol_library.pending,
                path: self
                    .symbol_library
                    .path
                    .as_ref()
                    .expect("loaded")
                    .display()
                    .to_string(),
                categories: catalog
                    .categories()
                    .map(|c| CategoryRow {
                        id: c.id.to_string(),
                        parent: c.parent.map(|v| v.to_string()),
                        name: c.name.clone(),
                    })
                    .collect(),
                revisions,
            }),
            ..Default::default()
        })
    }
    pub(crate) fn validate_library_project(
        &self,
        catalog: &SymbolLibrary,
    ) -> Result<(), BridgeError> {
        for b in catalog.revisions() {
            if self
                .document
                .session()
                .project()
                .symbol_revision(b.reference())
                .is_some_and(|p| p != b)
            {
                return Err(BridgeError::new(
                    "symbol_library",
                    "Project and library contain conflicting immutable symbol bodies",
                ));
            }
        }
        Ok(())
    }
    pub(crate) fn library_body(
        &self,
        key: &str,
        source: &str,
    ) -> Result<Arc<SymbolRevision>, BridgeError> {
        let pin = reference(key)?;
        let body = match source {
            "builtin" => presets().find(|b| {
                b.reference() == pin
                    && self
                        .symbol_library
                        .catalog()
                        .metadata(pin.definition)
                        .is_none()
                    && !self
                        .symbol_library
                        .catalog()
                        .excluded_presets()
                        .contains(&pin.definition)
            }),
            "project" => self
                .document
                .session()
                .project()
                .symbol_revision(pin)
                .cloned(),
            "library" => self.symbol_library.catalog().revision(pin).cloned(),
            _ => None,
        }
        .ok_or_else(|| {
            BridgeError::new(
                "symbol_library",
                "The selected exact revision is unavailable",
            )
        })?;
        Ok(Arc::new(body))
    }
    pub(crate) fn symbol_library_action(
        &mut self,
        invocation: ActionInvocation,
    ) -> Result<Response, BridgeError> {
        self.require_symbol_library_ready()?;
        let outcome = self
            .dispatcher
            .invoke(&self.registry, invocation, Some(&mut self.document))
            .map_err(|e| BridgeError::new("symbol_library", e))?;
        self.outcome(outcome)
    }
    pub(crate) fn require_symbol_library_ready(&self) -> Result<(), BridgeError> {
        self.require_no_inspector()?;
        if self.has_active_tools()
            || self.templates.gesture.is_some()
            || self.templates.pending
            || self.symbols.current.pending
        {
            return Err(BridgeError::new(
                "symbol_library",
                "Finish or cancel the current editor operation first",
            ));
        }
        Ok(())
    }
}
