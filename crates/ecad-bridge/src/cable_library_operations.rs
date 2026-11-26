//! Registered cable catalogue edits publish coherent complete candidates outside project undo.
use crate::{
    cable_library::{CableLibraryRequest, CablePreset, error, key, reference},
    controller::{DesktopBridge, input_id},
    dto::*,
};
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use serde::Deserialize;
use std::sync::Arc;
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Values {
    Empty {},
    Selected {
        key: String,
    },
    Category {
        id: Option<String>,
        parent: Option<String>,
        name: String,
    },
    RemoveCategory {
        id: String,
    },
    Save(Box<SaveValues>),
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SaveValues {
    base: Option<String>,
    name: String,
    cores: String,
    layers: Option<Vec<crate::cable_library::LayerRow>>,
    core_layout: Option<std::collections::BTreeMap<String, crate::cable_rows::PhysicalRow>>,
    manufacturer: String,
    part_number: String,
    reference: String,
    #[serde(default)]
    attributes: Option<std::collections::BTreeMap<String, String>>,
    #[serde(default)]
    groups: Option<Vec<Group>>,
    properties: Vec<Property>,
    photos: Vec<Photo>,
    category: Option<String>,
    description: String,
    tags: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Group {
    name: String,
    properties: Vec<Property>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Property {
    label: String,
    value: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Photo {
    data: String,
    caption: String,
}
impl DesktopBridge {
    pub(crate) fn cable_library_request(
        &mut self,
        request: CableLibraryRequest,
    ) -> Result<Response, BridgeError> {
        if matches!(request, CableLibraryRequest::Query {}) {
            return self.cable_library_projection(None);
        }
        self.cable_library.load()?;
        if let CableLibraryRequest::Pending {
            pending, expected, ..
        } = request
        {
            if expected != self.cable_library.token {
                return Err(error("The cable catalogue changed; reload before editing"));
            }
            self.cable_library.pending = pending;
            return Ok(Response::default());
        }
        let CableLibraryRequest::Mutate {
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
        if self.symbol_library.pending {
            return Err(error("Save or revert symbol library fields first"));
        }
        let context = self.context(context)?;
        let id = ActionId::new(action).map_err(error)?;
        let Some(ActionHandler::CableLibrary(op)) = self.registry.get(&id).map(|d| d.handler)
        else {
            return Err(error("Choose a registered cable catalogue action"));
        };
        self.dispatcher
            .invoke(
                &self.registry,
                ActionInvocation {
                    input_id: input_id(&input)?,
                    action: id,
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context: context.clone(),
                    parameters: ActionParameters::None,
                },
                Some(&mut self.document),
            )
            .map_err(error)?;
        if expected != self.cable_library.token {
            return Err(error(
                "The cable catalogue changed; save/revert your fields and reload",
            ));
        }
        if self.cable_library.pending
            && !matches!(
                op,
                CableLibraryOperation::Save
                    | CableLibraryOperation::Revise
                    | CableLibraryOperation::Category
            )
        {
            return Err(error("Save or revert cable library fields first"));
        }
        let values: Values = serde_json::from_value(values).map_err(error)?;
        self.edit_cable_catalog(op, values, context)
    }
    fn edit_cable_catalog(
        &mut self,
        op: CableLibraryOperation,
        values: Values,
        context: ActionContext,
    ) -> Result<Response, BridgeError> {
        use CableLibraryOperation::*;
        let publisher = self.cable_library.publisher.as_mut().expect("loaded");
        if op == Reload {
            if !matches!(values, Values::Empty {}) {
                return Err(error("Reload needs no cable fields"));
            }
            let token = RandomIds::sheet().map_err(error)?.to_string();
            publisher.reload().map_err(error)?;
            self.cable_library.token = token;
            return self.cable_library_projection(None);
        }
        if matches!(op, Browse | New) {
            return self.cable_library_open(op);
        }
        let mut catalog = publisher.catalog().clone();
        let mut selected = None;
        let mut category_selection = None;
        match (op, values) {
            (Category, Values::Category { id, parent, name }) => {
                let id = id
                    .map(|v| v.parse().map_err(error))
                    .transpose()?
                    .unwrap_or(RandomIds::cable_category().map_err(error)?);
                category_selection = Some(id.to_string());
                catalog
                    .set_category(CableCategory {
                        id,
                        parent: parent.map(|v| v.parse().map_err(error)).transpose()?,
                        name,
                    })
                    .map_err(error)?;
            }
            (RemoveCategory, Values::RemoveCategory { id }) => catalog
                .remove_category(id.parse().map_err(error)?)
                .map_err(error)?,
            (Remove | Restore, Values::Selected { key: choice }) => {
                let pin = reference(&choice)?;
                if catalog.revision(pin).is_none() {
                    return Err(error("Cable revision is unavailable"));
                }
                let mut metadata = catalog.metadata(pin.definition).expect("published").clone();
                metadata.removed = op == Remove;
                catalog
                    .set_metadata(pin.definition, metadata)
                    .map_err(error)?;
                selected = Some(choice);
            }
            (Save | Revise, Values::Save(values)) => {
                selected = Some(save_type(&mut catalog, *values, op == Revise)?)
            }
            (Duplicate, Values::Selected { key: choice }) => {
                if catalog.revision(reference(&choice)?).is_none() {
                    return Err(error("Select a saved cable type to duplicate"));
                }
                return self.cable_library_projection(Some(choice));
            }
            (Use, Values::Selected { key: choice }) => {
                let pin = reference(&choice)?;
                let body = catalog
                    .revision(pin)
                    .ok_or_else(|| error("Cable revision is unavailable"))?;
                if catalog.metadata(pin.definition).is_some_and(|m| m.removed) {
                    return Err(error("Restore the cable type before using it"));
                }
                if context.symbol_editor
                    || context.editor.is_some()
                    || context.revision != Some(self.document.session().revision())
                {
                    return Err(error(
                        "Return to the current project sheet before creating a cable",
                    ));
                }
                let spec = body.specification();
                let electrical: Vec<_> = spec.electrical_slots().collect();
                let physical: std::collections::BTreeMap<_, _> = electrical
                    .iter()
                    .enumerate()
                    .filter_map(|(index, slot)| {
                        spec.core_layout
                            .get(slot)
                            .map(|p| (index as u16 + 1, p.clone()))
                    })
                    .collect();
                let preset = CablePreset {
                    core_layout: physical.iter().map(|(k, v)| (*k, v.into())).collect(),
                    area_mm2: body
                        .specification()
                        .attributes
                        .get("area_mm2")
                        .cloned()
                        .unwrap_or_default(),
                    name: body.specification().name.clone(),
                    cores: electrical.len().to_string(),
                };
                let cable_class = body
                    .specification()
                    .attributes
                    .get("class")
                    .cloned()
                    .unwrap_or_default();
                let area = body
                    .specification()
                    .attributes
                    .get("area_mm2")
                    .map(|v| NominalArea::parse_mm2(v))
                    .transpose()
                    .map_err(error)?;
                let mut response = self.begin_cable_review(context)?;
                let review = self.cable_review.as_mut().expect("opened");
                review.preset_cores = physical;
                review.preset_class = cable_class;
                review.preset_area = area;
                if let Some(row) = &mut response.cables {
                    row.selected_id = None;
                }
                response.cable_preset = Some(preset);
                return Ok(response);
            }
            _ => {
                return Err(error(
                    "The form does not match the registered cable-library action",
                ));
            }
        }
        let token = RandomIds::sheet().map_err(error)?.to_string();
        self.cable_library
            .publisher
            .as_mut()
            .expect("loaded")
            .update(catalog)
            .map_err(error)?;
        self.cable_library.token = token;
        self.cable_library.pending = false;
        let mut response = self.cable_library_projection(selected)?;
        if let Some(row) = &mut response.cable_library {
            row.category_selection = category_selection;
        }
        Ok(response)
    }
}

/// Assemble one complete candidate type; the caller persists body and metadata atomically.
fn save_type(
    catalog: &mut CableLibrary,
    values: SaveValues,
    advance: bool,
) -> Result<String, BridgeError> {
    let SaveValues {
        base,
        name,
        cores,
        layers,
        core_layout,
        manufacturer,
        part_number,
        reference: source,
        attributes,
        groups,
        properties,
        photos,
        category,
        description,
        tags,
    } = values;
    let original = base.as_deref().map(reference).transpose()?;
    if original.is_some_and(|p| {
        catalog.revision(p).is_none() || catalog.metadata(p.definition).is_some_and(|m| m.removed)
    }) {
        return Err(error(
            "Restore or select an available cable type before editing",
        ));
    }
    if photos.len() > 4 {
        return Err(error("Attach at most four photos"));
    }
    let cores = cores.parse().map_err(error)?;
    let core_layout = match core_layout {
        Some(rows) => rows
            .into_iter()
            .map(|(key, row)| {
                let slot = key.parse::<u16>().map_err(error)?;
                if slot.to_string() != key {
                    return Err(error("Use a one-based core slot number"));
                }
                Ok((slot, row.try_into().map_err(error)?))
            })
            .collect::<Result<_, BridgeError>>()?,
        None => original
            .and_then(|pin| catalog.revision(pin))
            .map(|r| {
                r.specification()
                    .core_layout
                    .iter()
                    .filter(|(k, _)| **k <= cores)
                    .map(|(k, v)| (*k, v.clone()))
                    .collect()
            })
            .unwrap_or_default(),
    };
    let layers = layers
        .map(|rows| rows.into_iter().map(Into::into).collect())
        .unwrap_or_else(|| {
            original
                .and_then(|r| catalog.revision(r))
                .map(|r| r.specification().layers.clone())
                .unwrap_or_default()
        });
    let specification = CableSpecification {
        layers,
        name,
        cores,
        core_layout,
        manufacturer,
        part_number,
        reference: source,
        attributes: attributes.unwrap_or_else(|| {
            original
                .and_then(|pin| catalog.revision(pin))
                .map(|r| r.specification().attributes.clone())
                .unwrap_or_default()
        }),
        groups: match groups {
            None => original
                .and_then(|pin| catalog.revision(pin))
                .map(|r| r.specification().groups.clone())
                .unwrap_or_default(),
            Some(groups) => groups
                .into_iter()
                .map(|g| CablePropertyGroup {
                    name: g.name,
                    properties: g.properties.into_iter().map(CableProperty::from).collect(),
                })
                .collect(),
        },
        properties: properties
            .into_iter()
            .map(|p| CableProperty {
                label: p.label,
                value: p.value,
            })
            .collect(),
        photos: photos
            .into_iter()
            .map(|p| {
                Ok(CablePhoto {
                    asset: picture_from_base64(&p.data).map_err(error)?,
                    caption: p.caption,
                })
            })
            .collect::<Result<_, BridgeError>>()?,
    };
    let metadata = CableMetadata {
        category: category.map(|v| v.parse().map_err(error)).transpose()?,
        description,
        tags,
        removed: false,
    };
    if advance && original.is_none() {
        return Err(error("Save the new cable type before creating a revision"));
    }
    if let Some(base) = original {
        if !advance
            && catalog
                .revision(base)
                .is_some_and(|r| r.specification() == &specification)
            && catalog.metadata(base.definition) == Some(&metadata)
        {
            return Ok(key(base));
        }
        if catalog.latest(base.definition) != Some(base)
            || catalog
                .recommended(base.definition)
                .is_some_and(|current| current != base)
        {
            return Err(error(
                "Select the current cable to edit, or duplicate this saved version",
            ));
        }
    }
    let pin = CableRef {
        definition: original
            .map(|p| p.definition)
            .unwrap_or(RandomIds::cable_definition().map_err(error)?),
        revision: RandomIds::cable_revision().map_err(error)?,
    };
    catalog
        .save_working_copy(
            Arc::new(CableRevision::new(pin, specification).map_err(error)?),
            advance,
            metadata.clone(),
        )
        .map_err(error)?;
    catalog
        .set_metadata(pin.definition, metadata)
        .map_err(error)?;
    catalog
        .set_recommended(pin.definition, Some(pin))
        .map_err(error)?;
    Ok(key(pin))
}

impl From<Property> for CableProperty {
    fn from(p: Property) -> Self {
        Self {
            label: p.label,
            value: p.value,
        }
    }
}
