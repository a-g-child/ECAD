//! Strict standalone symbol catalogue schema with explicit authored revision order.
use crate::{SymbolLibraryFileError, symbol_data::RevisionData};
use ecad_domain::*;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, sync::Arc};
#[derive(Serialize, Deserialize)]
enum Kind {
    #[serde(rename = "ecad-symbol-library")]
    Symbols,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Data {
    kind: Kind,
    schema_version: u32,
    categories: Vec<Category>,
    revisions: Vec<Revision>,
    definitions: Vec<Definition>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    excluded_presets: Vec<String>,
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
    number: u32,
    body: RevisionData,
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
/// Encode exact bodies, categories and metadata in stable identity order with a final LF.
/// # Errors
/// Reports JSON serialization failures without writing files.
pub fn encode_symbol_library(catalog: &SymbolLibrary) -> Result<String, SymbolLibraryFileError> {
    let data = Data {
        kind: Kind::Symbols,
        excluded_presets: catalog
            .excluded_presets()
            .iter()
            .map(ToString::to_string)
            .collect(),
        schema_version: if !catalog.excluded_presets().is_empty() {
            7
        } else if catalog
            .revisions()
            .any(|r| r.artwork().iter().any(|a| a.corner_radii != [0; 4]))
        {
            6
        } else if catalog
            .revisions()
            .any(|b| b.connector_contacts().is_some())
        {
            5
        } else if catalog
            .revisions()
            .any(crate::line_pattern_data::symbol_has_patterns)
        {
            4
        } else if catalog
            .revisions()
            .any(crate::symbol_data::has_pin_graphics)
        {
            3
        } else if catalog
            .revisions()
            .any(crate::symbol_data::has_rich_artwork)
        {
            2
        } else {
            1
        },
        categories: catalog
            .categories()
            .map(|c| Category {
                id: c.id.to_string(),
                parent: c.parent.map(|v| v.to_string()),
                name: c.name.clone(),
            })
            .collect(),
        revisions: catalog
            .revisions()
            .map(|b| Revision {
                number: catalog.revision_number(b.reference()).expect("published"),
                body: b.into(),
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
    };
    Ok(serde_json::to_string_pretty(&data)? + "\n")
}
/// Validate the entire catalogue before exposing it; duplicate entries and cyclic categories reject.
/// # Errors
/// Rejects wrong/future/unknown schemas, malformed bodies, revision order and dangling metadata.
pub fn decode_symbol_library(text: &str) -> Result<SymbolLibrary, SymbolLibraryFileError> {
    let envelope: crate::schema::VersionEnvelope = serde_json::from_str(text)?;
    if ![1, 2, 3, 4, 5, 6, 7].contains(&envelope.schema_version) {
        return Err(SymbolLibraryFileError::Version(envelope.schema_version));
    }
    let data: Data = serde_json::from_str(text)?;
    if data.schema_version < 6 && data.revisions.iter().any(|r| r.body.has_rounding()) {
        return Err(SymbolLibraryFileError::Version(data.schema_version));
    }
    if data.schema_version < 5 && data.revisions.iter().any(|r| r.body.has_connector()) {
        return Err(SymbolLibraryFileError::Version(data.schema_version));
    }
    if data.schema_version < 4 && data.revisions.iter().any(|r| r.body.has_patterns()) {
        return Err(SymbolLibraryFileError::Version(data.schema_version));
    }
    if data.schema_version < 3 && data.revisions.iter().any(|r| r.body.has_graphics()) {
        return Err(SymbolLibraryFileError::Version(data.schema_version));
    }
    if data.schema_version == 3 && !data.revisions.iter().any(|r| r.body.has_graphics()) {
        return Err(SymbolLibraryFileError::Version(3));
    }
    if data.schema_version == 1 && data.revisions.iter().any(|r| r.body.is_rich()) {
        return Err(SymbolLibraryFileError::Version(1));
    }
    if data.schema_version == 2 && !data.revisions.iter().any(|r| r.body.is_rich()) {
        return Err(SymbolLibraryFileError::Version(2));
    }
    let mut catalog = SymbolLibrary::default();
    if data.schema_version < 7 && !data.excluded_presets.is_empty() {
        return Err(SymbolLibraryFileError::Version(data.schema_version));
    }
    for preset in data.excluded_presets {
        catalog.exclude_preset(preset.parse()?);
    }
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
                return Err(SymbolLibraryError::InvalidCategory(id).into());
            }
            catalog.set_category(SymbolCategory {
                id,
                parent,
                name: c.name,
            })?;
        }
        if next.len() == before {
            return Err(SymbolLibraryError::InvalidMetadata.into());
        }
        pending = next;
    }
    let mut revisions = data.revisions;
    revisions.sort_by_key(|r| r.number);
    for r in revisions {
        let body = SymbolRevision::try_from(r.body)?;
        let pin = body.reference();
        if catalog.revision(pin).is_some() {
            return Err(SymbolLibraryError::RevisionConflict(pin).into());
        }
        catalog.publish(Arc::new(body))?;
        if catalog.revision_number(pin) != Some(r.number) {
            return Err(SymbolLibraryError::RevisionNumber.into());
        }
    }
    let mut seen = BTreeSet::new();
    for d in data.definitions {
        let id = d.id.parse()?;
        if !seen.insert(id) {
            return Err(SymbolLibraryError::InvalidMetadata.into());
        }
        catalog.set_metadata(
            id,
            SymbolMetadata {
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
                    Ok::<_, SymbolLibraryFileError>(SymbolRef {
                        definition: id,
                        revision: r.parse()?,
                    })
                })
                .transpose()?,
        )?;
    }
    if seen.len() != catalog.definitions().count() {
        return Err(SymbolLibraryError::InvalidMetadata.into());
    }
    Ok(catalog)
}
