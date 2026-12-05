//! Reusable manufacturer library orchestration; publication and project import remain separate.
use crate::manufacturer_library_details::DetailsRow;
use crate::{BridgeError, DesktopBridge, Response, manufacturer_part_rows::PartRow};
use ecad_adapters::{
    FileVersion, ManufacturerLibraryFile, ManufacturerLibraryFileError, RandomIds,
};
use ecad_app::*;
use ecad_domain::*;
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::Arc};
#[derive(Default)]
pub(crate) struct Workspace {
    path: Option<PathBuf>,
    catalog: Option<ManufacturerLibrary>,
    version: Option<FileVersion>,
    pub pending: bool,
    pub mapping_pending: bool,
    token: String,
}
/// Strict manufacturer catalogue requests, independent of persistence DTOs.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum ManufacturerLibraryRequest {
    /// Read the observed reusable catalogue.
    Query {},
    /// Protect unfinished form values from lifecycle replacement.
    Pending {
        /// Whether the form contains unfinished values.
        pending: bool,
        /// Observed library token.
        expected: String,
        /// Monotonic shared input identity.
        input: String,
    },
    /// Protect unsaved structural mapping fields in the separate window.
    MappingPending {
        /// Whether the mapping has unsaved values.
        pending: bool,
        /// Shared monotonic input identity.
        input: String,
    },
    /// Invoke one registered operation against an exact library observation.
    Mutate {
        /// Captured project/editor context.
        context: serde_json::Value,
        /// Registered action identity.
        action: String,
        /// Observed library token.
        expected: String,
        /// Strict operation-specific values.
        values: serde_json::Value,
        /// Monotonic shared input identity.
        input: String,
    },
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct Row {
    token: String,
    pending: bool,
    mapping_pending: bool,
    mappings: Vec<crate::symbol_part_mapping::MappingRow>,
    parts: Vec<PartRow>,
    project_parts: Vec<PartRow>,
    removed: Vec<String>,
    numbers: std::collections::BTreeMap<String, String>,
    details: std::collections::BTreeMap<String, DetailsRow>,
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Values {
    Empty {},
    Mapping {
        map: crate::symbol_part_mapping::MappingRow,
    },
    Publish {
        part: Box<PartRow>,
        base: Option<String>,
        #[serde(default)]
        details: Box<DetailsRow>,
    },
    Selected {
        key: String,
    },
    PublishExisting {
        key: String,
    },
    Visibility {
        key: String,
        removed: bool,
    },
}
fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("manufacturer_library", e)
}
impl DesktopBridge {
    pub(crate) fn manufacturer_store_configured(&self) -> bool {
        self.manufacturer_library.path.is_some()
    }
    pub(crate) fn manufacturer_library_catalog(&self) -> &ManufacturerLibrary {
        self.manufacturer_library.catalog.as_ref().expect("loaded")
    }
    /// Configure reusable manufacturer storage without performing IO.
    /// # Errors
    /// Rejects changing a location that is already observed.
    pub fn configure_manufacturer_store(
        &mut self,
        path: impl Into<PathBuf>,
    ) -> Result<(), BridgeError> {
        if self.manufacturer_library.catalog.is_some() {
            return Err(error("Manufacturer library is already open"));
        }
        self.manufacturer_library.path = Some(path.into());
        Ok(())
    }
    pub(crate) fn load_manufacturer_library(&mut self, reload: bool) -> Result<(), BridgeError> {
        if self.manufacturer_library.catalog.is_some() && !reload {
            return Ok(());
        }
        let path = self
            .manufacturer_library
            .path
            .clone()
            .ok_or_else(|| error("Manufacturer library storage is not configured"))?;
        let store = ManufacturerLibraryFile::new(path);
        let (catalog, version) = match store.load_snapshot() {
            Ok(s) => (s.catalog, Some(s.version)),
            Err(ManufacturerLibraryFileError::Io(e))
                if e.kind() == std::io::ErrorKind::NotFound
                    && self.manufacturer_library.version.is_none() =>
            {
                (ManufacturerLibrary::default(), None)
            }
            Err(e) => return Err(error(e)),
        };
        let token = RandomIds::sheet().map_err(error)?.to_string();
        self.manufacturer_library.catalog = Some(catalog);
        self.manufacturer_library.version = version;
        self.manufacturer_library.token = token;
        Ok(())
    }
    pub(crate) fn manufacturer_library_projection(&mut self) -> Result<Response, BridgeError> {
        self.load_manufacturer_library(false)?;
        Ok(Response {
            manufacturer_library: self.manufacturer_library_row(),
            ..Default::default()
        })
    }
    pub(crate) fn manufacturer_library_row(&self) -> Option<Row> {
        let catalog = self.manufacturer_library.catalog.as_ref()?;
        Some(Row {
            token: self.manufacturer_library.token.clone(),
            mappings: crate::symbol_part_mapping::rows(&catalog.mappings),
            pending: self.manufacturer_library.pending,
            mapping_pending: self.manufacturer_library.mapping_pending,
            parts: catalog.parts().map(|p| PartRow::from(p.as_ref())).collect(),
            project_parts: self
                .document
                .session()
                .project()
                .manufacturer_parts()
                .map(|p| PartRow::from(p.as_ref()))
                .collect(),
            removed: catalog.removed().map(|id| id.to_string()).collect(),
            details: catalog
                .parts()
                .map(|p| {
                    (
                        crate::manufacturer_part_values::key(p.reference()),
                        catalog
                            .details(p.reference())
                            .expect("published details")
                            .into(),
                    )
                })
                .collect(),
            numbers: catalog
                .parts()
                .map(|p| {
                    (
                        crate::manufacturer_part_values::key(p.reference()),
                        catalog
                            .revision_number(p.reference())
                            .expect("published")
                            .to_string(),
                    )
                })
                .collect(),
        })
    }

    /// Capture advisory catalogue choices once for a part review; unavailable storage never removes bundled choices.
    pub(crate) fn manufacturer_review_sources(
        &mut self,
    ) -> crate::manufacturer_part_rows::CatalogueSources {
        let mut result = crate::manufacturer_part_rows::CatalogueSources::default();
        if self.manufacturer_library.path.is_none() {
            return result;
        }
        if let Err(e) = self.load_manufacturer_library(false) {
            result.warning = Some(format!(
                "Manufacturer library is unavailable; bundled project parts remain available. {}",
                e.message
            ));
            return result;
        }
        let project = self.document.session().project();
        let catalogue = self.manufacturer_library.catalog.as_ref().expect("loaded");
        for body in catalogue
            .parts()
            .filter(|p| !catalogue.is_removed(p.reference().definition))
        {
            if let Some(existing) = project.manufacturer_part(body.reference()) {
                if existing != body {
                    result.warning = Some("Some library declarations conflict with bundled revisions. Existing project declarations remain unchanged.".into());
                    continue;
                }
            } else {
                result.bodies.push(body.clone());
            }
            result.catalogue_series.insert(
                crate::manufacturer_part_values::key(body.reference()),
                catalogue
                    .details(body.reference())
                    .expect("published details")
                    .series
                    .clone(),
            );
            if let Some(number) = catalogue.revision_number(body.reference()) {
                result.catalogue_numbers.insert(
                    crate::manufacturer_part_values::key(body.reference()),
                    number.to_string(),
                );
            }
            if let Some(picture) = crate::manufacturer_library_details::DetailsRow::from(
                catalogue
                    .details(body.reference())
                    .expect("published details"),
            )
            .picture
            {
                result.pictures.insert(
                    crate::manufacturer_part_values::key(body.reference()),
                    picture,
                );
            }
            result.records.insert(
                crate::manufacturer_part_values::key(body.reference()),
                (&catalogue
                    .details(body.reference())
                    .expect("published details")
                    .record)
                    .into(),
            );
        }
        result.mappings = crate::symbol_part_mapping::rows(&catalogue.mappings)
            .into_iter()
            .filter(|m| m.current && result.records.contains_key(&m.part))
            .collect();
        result
    }

    pub(crate) fn open_manufacturer_library(
        &mut self,
        op: ManufacturerLibraryOperation,
    ) -> Result<Response, BridgeError> {
        self.require_symbol_library_ready()?;
        if op == ManufacturerLibraryOperation::MapSymbol {
            let mut response = self.manufacturer_library_projection()?;
            response.request = Some("symbol_part_mapping".into());
            return Ok(response);
        }
        if op != ManufacturerLibraryOperation::Browse {
            return Err(error("Choose a part in the manufacturer library first"));
        }

        let mut response = self.manufacturer_library_projection()?;
        response.request = Some("manufacturer_library".into());
        Ok(response)
    }
    pub(crate) fn manufacturer_library_request(
        &mut self,
        request: ManufacturerLibraryRequest,
    ) -> Result<Response, BridgeError> {
        self.load_manufacturer_library(false)?;
        if matches!(request, ManufacturerLibraryRequest::Query {}) {
            return self.manufacturer_library_projection();
        }
        if let ManufacturerLibraryRequest::MappingPending { pending, .. } = request {
            if pending
                && (self.manufacturer_library.pending
                    || self.symbol_library.pending
                    || self.cable_library.pending)
            {
                return Err(error(
                    "Save or revert source library fields before editing mappings",
                ));
            }
            self.manufacturer_library.mapping_pending = pending;
            return Ok(Response::default());
        }
        if let ManufacturerLibraryRequest::Pending {
            pending, expected, ..
        } = request
        {
            if pending && self.manufacturer_library.mapping_pending {
                return Err(error(
                    "Save or revert symbol mapping fields before editing manufacturer parts",
                ));
            }
            if expected != self.manufacturer_library.token {
                return Err(error(
                    "Manufacturer catalogue changed; reload before editing",
                ));
            }
            self.manufacturer_library.pending = pending;
            return Ok(Response::default());
        }
        let ManufacturerLibraryRequest::Mutate {
            context,
            action,
            expected,
            values,
            input,
        } = request
        else {
            unreachable!()
        };
        self.require_symbol_library_ready()?;
        if self.cable_library.pending || self.symbol_library.pending {
            return Err(error("Save or revert other library fields first"));
        }
        let context = self.context(context)?;
        let action = ActionId::new(action).map_err(error)?;
        let Some(ActionHandler::ManufacturerLibrary(op)) =
            self.registry.get(&action).map(|d| d.handler)
        else {
            return Err(error("Choose a registered manufacturer library action"));
        };
        self.dispatcher
            .invoke(
                &self.registry,
                ActionInvocation {
                    input_id: crate::controller::input_id(&input)?,
                    action,
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context: context.clone(),
                    parameters: ActionParameters::None,
                },
                Some(&mut self.document),
            )
            .map_err(error)?;
        if expected != self.manufacturer_library.token {
            return Err(error(
                "Manufacturer catalogue changed; revert fields and reload",
            ));
        }
        if self.manufacturer_library.mapping_pending
            && op != ManufacturerLibraryOperation::SaveMapping
        {
            return Err(error("Save or revert symbol mapping fields first"));
        }
        if self.manufacturer_library.pending && op != ManufacturerLibraryOperation::Publish {
            return Err(error("Publish or revert manufacturer library fields first"));
        }
        let values: Values = serde_json::from_value(values).map_err(error)?;
        let mut candidate = self
            .manufacturer_library
            .catalog
            .as_ref()
            .expect("loaded")
            .clone();
        use ManufacturerLibraryOperation::*;
        match (op, values) {
            (SaveMapping, Values::Mapping { map }) => {
                self.publish_symbol_mapping(&mut candidate, map)?
            }
            (Reload, Values::Empty {}) => {
                self.load_manufacturer_library(true)?;
                return self.manufacturer_library_projection();
            }
            (
                Publish,
                Values::Publish {
                    part,
                    base,
                    details,
                },
            ) => {
                let parsed = part.parse()?;
                let mut content = parsed.content().clone();
                if let Some(base) = base {
                    let pin = crate::manufacturer_part_values::reference(&base)?;
                    if candidate.part(pin).is_none() || candidate.is_removed(pin.definition) {
                        return Err(error("Choose an available base revision"));
                    }
                    content.reference.definition = pin.definition;
                } else {
                    content.reference.definition = RandomIds::manufacturer_part().map_err(error)?;
                }
                content.reference.revision =
                    RandomIds::manufacturer_part_revision().map_err(error)?;
                candidate
                    .publish_with_details(
                        Arc::new(ManufacturerPart::new(content).map_err(error)?),
                        details.parse()?,
                    )
                    .map_err(error)?;
            }
            (Publish, Values::PublishExisting { key }) => {
                let pin = crate::manufacturer_part_values::reference(&key)?;
                let body = self
                    .document
                    .session()
                    .project()
                    .manufacturer_part(pin)
                    .ok_or_else(|| error("Choose a bundled project declaration"))?
                    .clone();
                candidate.publish(body).map_err(error)?;
            }
            (Visibility, Values::Visibility { key, removed }) => {
                let pin = crate::manufacturer_part_values::reference(&key)?;
                if candidate.part(pin).is_none() {
                    return Err(error("Part revision is unavailable"));
                }
                candidate
                    .set_removed(pin.definition, removed)
                    .map_err(error)?;
            }
            (Import, Values::Selected { key }) => {
                if context.editor.is_some() || self.templates.active || self.symbols.active {
                    return Err(error("Return to a project sheet before adding a part"));
                }
                let pin = crate::manufacturer_part_values::reference(&key)?;
                if candidate.is_removed(pin.definition) {
                    return Err(error("Restore this part before adding it to the project"));
                }
                let body = candidate
                    .part(pin)
                    .ok_or_else(|| error("Part revision is unavailable"))?
                    .clone();
                let revision = context
                    .revision
                    .ok_or_else(|| error("Capture the project revision first"))?;
                self.document
                    .execute_batch(revision, vec![Command::InsertManufacturerPart(body)])
                    .map_err(|e| match e {
                        EditError::Model(ModelError::Part(PartError::Conflict(_))) => error("This part revision conflicts with a declaration already bundled in the project. Publish a new revision before importing it"),
                        EditError::StaleRevision { .. } => error("The project changed. Reopen the manufacturer library before adding this part"),
                        other => error(other),
                    })?;
                let mut r = self.snapshot();
                r.message = Some(
                    "Part revision added to project; use Manufacturer part mapping to assign it"
                        .into(),
                );
                return Ok(r);
            }
            _ => return Err(error("Choose the matching manufacturer library operation")),
        }
        let token = RandomIds::sheet().map_err(error)?.to_string();
        let store = ManufacturerLibraryFile::new(
            self.manufacturer_library.path.as_ref().expect("configured"),
        );
        let version = store
            .save_if_unchanged(&candidate, self.manufacturer_library.version.as_ref())
            .map_err(error)?;
        self.manufacturer_library.catalog = Some(candidate);
        self.manufacturer_library.version = Some(version);
        self.manufacturer_library.token = token;
        self.manufacturer_library.pending = false;
        self.manufacturer_library.mapping_pending = false;
        self.manufacturer_library_projection()
    }
}
