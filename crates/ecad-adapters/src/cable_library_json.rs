//! Strict versioned cable catalogue schema; portable photos are content-addressed and validated.
use crate::{CableLibraryFileError, picture_base64, picture_key};
use ecad_domain::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
#[derive(Serialize, Deserialize)]
enum Kind {
    #[serde(rename = "ecad-cable-library")]
    Cables,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Data {
    kind: Kind,
    schema_version: u32,
    categories: Vec<Category>,
    revisions: Vec<Revision>,
    definitions: Vec<Definition>,
    #[serde(deserialize_with = "crate::picture_data::unique_assets")]
    assets: BTreeMap<String, String>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Category {
    id: String,
    parent: Option<String>,
    name: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Revision {
    definition: String,
    revision: String,
    number: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    authored_revision: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    saved_fields: Option<SavedFields>,
    name: String,
    cores: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    layers: Vec<LayerData>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    core_layout: BTreeMap<u16, crate::conductor_physical_data::PhysicalData>,
    manufacturer: String,
    part_number: String,
    reference: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    attributes: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    groups: Vec<Group>,
    properties: Vec<Property>,
    photos: Vec<Photo>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedFields {
    category: Option<String>,
    description: String,
    tags: Vec<String>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Group {
    name: String,
    properties: Vec<Property>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Property {
    label: String,
    value: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Photo {
    asset: String,
    caption: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Definition {
    id: String,
    category: Option<String>,
    description: String,
    tags: Vec<String>,
    removed: bool,
    recommended: Option<String>,
}
/// Encode immutable types and mutable catalogue organisation deterministically with a final LF.
/// # Errors
/// Rejects excessive embedded assets or JSON encoding failures without writing a file.
pub fn encode_cable_library(catalog: &CableLibrary) -> Result<String, CableLibraryFileError> {
    let assets: BTreeMap<_, _> = catalog
        .revisions()
        .flat_map(|r| &r.specification().photos)
        .map(|p| (picture_key(&p.asset), picture_base64(&p.asset)))
        .collect();
    if assets.len() > 64 || assets.values().map(String::len).sum::<usize>() > 24 * 1024 * 1024 {
        return Err(CableLibraryError::InvalidSpecification(
            "Library photo budget exceeded (64 unique photos / 24 MiB encoded)",
        )
        .into());
    }
    let data = Data {
        kind: Kind::Cables,
        schema_version: if catalog
            .revisions()
            .any(|r| r.specification().layers.iter().any(|l| l.kind == "fibre"))
        {
            6
        } else if catalog
            .revisions()
            .any(|r| !r.specification().layers.is_empty())
        {
            5
        } else if catalog
            .revisions()
            .any(|r| !r.specification().core_layout.is_empty())
        {
            4
        } else if catalog
            .revisions()
            .any(|r| catalog.saved_metadata(r.reference()).is_some())
        {
            3
        } else if catalog.revisions().any(|r| {
            !r.specification().attributes.is_empty() || !r.specification().groups.is_empty()
        }) {
            2
        } else {
            1
        },
        categories: catalog
            .categories()
            .map(|c| Category {
                id: c.id.to_string(),
                parent: c.parent.map(|p| p.to_string()),
                name: c.name.clone(),
            })
            .collect(),
        revisions: catalog
            .revisions()
            .map(|r| {
                let s = r.specification();
                Revision {
                    definition: r.reference().definition.to_string(),
                    revision: r.reference().revision.to_string(),
                    number: catalog.revision_number(r.reference()).expect("published"),
                    authored_revision: None,
                    saved_fields: catalog.saved_metadata(r.reference()).map(|m| SavedFields {
                        category: m.category.map(|id| id.to_string()),
                        description: m.description.clone(),
                        tags: m.tags.clone(),
                    }),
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
                        .map(|g| Group {
                            name: g.name.clone(),
                            properties: g.properties.iter().map(Property::from).collect(),
                        })
                        .collect(),
                    properties: s
                        .properties
                        .iter()
                        .map(|p| Property {
                            label: p.label.clone(),
                            value: p.value.clone(),
                        })
                        .collect(),
                    photos: s
                        .photos
                        .iter()
                        .map(|p| Photo {
                            asset: picture_key(&p.asset),
                            caption: p.caption.clone(),
                        })
                        .collect(),
                }
            })
            .collect(),
        definitions: catalog
            .definitions()
            .map(|(id, m)| Definition {
                id: id.to_string(),
                category: m.category.map(|v| v.to_string()),
                description: m.description.clone(),
                tags: m.tags.clone(),
                removed: m.removed,
                recommended: catalog.recommended(id).map(|p| p.revision.to_string()),
            })
            .collect(),
        assets,
    };
    Ok(serde_json::to_string_pretty(&data)? + "\n")
}
/// Decode the complete catalogue before exposing any state; no guessed identities or mappings.
/// # Errors
/// Rejects wrong/future/unknown schemas, cycles, duplicate identities, invalid counts/properties/photos and dangling references.
pub fn decode_cable_library(text: &str) -> Result<CableLibrary, CableLibraryFileError> {
    let version: crate::schema::VersionEnvelope = serde_json::from_str(text)?;
    if !(1..=6).contains(&version.schema_version) {
        return Err(CableLibraryFileError::Version(version.schema_version));
    }
    let data: Data = serde_json::from_str(text)?;
    if version.schema_version < 6
        && data
            .revisions
            .iter()
            .any(|r| r.layers.iter().any(|l| l.kind == "fibre"))
    {
        return Err(CableLibraryFileError::Version(version.schema_version));
    }
    if version.schema_version < 5 && data.revisions.iter().any(|r| !r.layers.is_empty()) {
        return Err(CableLibraryFileError::Version(version.schema_version));
    }
    if version.schema_version < 4 && data.revisions.iter().any(|r| !r.core_layout.is_empty()) {
        return Err(CableLibraryFileError::Version(version.schema_version));
    }
    if version.schema_version < 3
        && data
            .revisions
            .iter()
            .any(|r| r.saved_fields.is_some() || r.authored_revision.is_some())
    {
        return Err(CableLibraryFileError::Version(version.schema_version));
    }
    if version.schema_version == 1
        && data
            .revisions
            .iter()
            .any(|r| !r.attributes.is_empty() || !r.groups.is_empty())
    {
        return Err(CableLibraryFileError::Version(1));
    }
    let assets = crate::picture_data::decode_assets(data.assets).map_err(|_| {
        CableLibraryError::InvalidSpecification("Invalid or excessive cable photos")
    })?;
    let mut catalog = CableLibrary::default();
    let mut pending = data.categories;
    let mut seen = BTreeSet::new();
    while !pending.is_empty() {
        let before = pending.len();
        let mut next = Vec::new();
        for c in pending {
            let id = c.id.parse()?;
            let parent = c.parent.as_deref().map(str::parse).transpose()?;
            if parent.is_some_and(|p| !catalog.categories().any(|c| c.id == p)) {
                next.push(c);
                continue;
            }
            if !seen.insert(id) {
                return Err(CableLibraryError::InvalidCategory(id).into());
            }
            catalog.set_category(CableCategory {
                id,
                parent,
                name: c.name,
            })?;
        }
        if next.len() == before {
            return Err(CableLibraryError::InvalidMetadata.into());
        }
        pending = next;
    }
    let mut revisions = data.revisions;
    revisions.sort_by_key(|r| r.number);
    let mut used = BTreeSet::new();
    // Validate every legacy save before retaining one entry per authored revision.
    let recommendations = data
        .definitions
        .iter()
        .filter_map(|d| d.recommended.as_ref().map(|r| (d, r)))
        .map(|(d, r)| {
            Ok(CableRef {
                definition: d.id.parse()?,
                revision: r.parse()?,
            })
        })
        .collect::<Result<BTreeSet<_>, CableLibraryFileError>>()?;
    let mut order = BTreeMap::new();
    let mut identities = BTreeSet::new();
    let mut heads: BTreeMap<_, (CableRevision, Option<CableMetadata>)> = BTreeMap::new();
    for r in revisions {
        let reference = CableRef {
            definition: r.definition.parse()?,
            revision: r.revision.parse()?,
        };
        if !identities.insert(reference) {
            return Err(CableLibraryError::RevisionConflict(reference).into());
        }
        let mut photos = Vec::new();
        for p in r.photos {
            let asset = assets
                .get(&p.asset)
                .ok_or(CableLibraryError::InvalidSpecification(
                    "Missing cable photo",
                ))?;
            used.insert(p.asset);
            photos.push(CablePhoto {
                asset: asset.clone(),
                caption: p.caption,
            });
        }
        let body = CableRevision::new(
            reference,
            CableSpecification {
                name: r.name,
                layers: r.layers.into_iter().map(Into::into).collect(),
                core_layout: r
                    .core_layout
                    .into_iter()
                    .map(|(k, v)| Ok((k, v.try_into()?)))
                    .collect::<Result<_, crate::ProjectFileError>>()?,
                cores: r
                    .cores
                    .parse()
                    .map_err(|_| CableLibraryError::InvalidSpecification("Invalid core count"))?,
                manufacturer: r.manufacturer,
                part_number: r.part_number,
                reference: r.reference,
                attributes: r.attributes,
                groups: r
                    .groups
                    .into_iter()
                    .map(|g| CablePropertyGroup {
                        name: g.name,
                        properties: g.properties.into_iter().map(CableProperty::from).collect(),
                    })
                    .collect(),
                properties: r
                    .properties
                    .into_iter()
                    .map(|p| CableProperty {
                        label: p.label,
                        value: p.value,
                    })
                    .collect(),
                photos,
            },
        )?;
        let number = r.authored_revision.unwrap_or(r.number);
        let (sequence, previous) = order.entry(reference.definition).or_insert((0_u32, 0_u32));
        if sequence.checked_add(1) != Some(r.number)
            || number == 0
            || (number != *previous && previous.checked_add(1) != Some(number))
        {
            return Err(CableLibraryError::RevisionNumber.into());
        }
        *sequence = r.number;
        *previous = number;
        let metadata = match r.saved_fields {
            Some(m) => Some(CableMetadata {
                category: m.category.as_deref().map(str::parse).transpose()?,
                description: m.description,
                tags: m.tags,
                removed: false,
            }),
            None => None,
        };
        if let Some(m) = &metadata {
            m.validate_fields()?;
        }
        let slot = (reference.definition, number);
        if !heads
            .get(&slot)
            .is_some_and(|(body, _)| recommendations.contains(&body.reference()))
        {
            heads.insert(slot, (body, metadata));
        }
    }
    for (body, metadata) in heads.into_values() {
        catalog.restore_revision(Arc::new(body), metadata)?;
    }
    if used.len() != assets.len() {
        return Err(
            CableLibraryError::InvalidSpecification("Unreferenced cable photo assets").into(),
        );
    }
    let mut seen = BTreeSet::new();
    for d in data.definitions {
        let id = d.id.parse()?;
        if !seen.insert(id) {
            return Err(CableLibraryError::InvalidMetadata.into());
        }
        catalog.set_metadata(
            id,
            CableMetadata {
                category: d.category.as_deref().map(str::parse).transpose()?,
                description: d.description,
                tags: d.tags,
                removed: d.removed,
            },
        )?;
        catalog.set_recommended(
            id,
            d.recommended
                .as_deref()
                .map(|r| {
                    Ok::<_, CableLibraryFileError>(CableRef {
                        definition: id,
                        revision: r.parse()?,
                    })
                })
                .transpose()?,
        )?;
    }
    if seen.len() != catalog.definitions().count() {
        return Err(CableLibraryError::InvalidMetadata.into());
    }
    Ok(catalog)
}

impl From<&CableProperty> for Property {
    fn from(p: &CableProperty) -> Self {
        Self {
            label: p.label.clone(),
            value: p.value.clone(),
        }
    }
}

impl From<Property> for CableProperty {
    fn from(p: Property) -> Self {
        Self {
            label: p.label,
            value: p.value,
        }
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LayerData {
    id: String,
    parent: Option<String>,
    kind: String,
    name: String,
    slot: Option<u16>,
    fields: BTreeMap<String, String>,
}
impl From<&CableLayer> for LayerData {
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
impl From<LayerData> for CableLayer {
    fn from(l: LayerData) -> Self {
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
