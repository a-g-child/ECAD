//! Strict mapping persistence rows, distinct from domain objects and desktop requests.
use crate::ManufacturerLibraryFileError as Error;
use ecad_domain::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MappingData {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mode: Option<String>,
    symbol_definition: String,
    symbol_revision: String,
    part_definition: String,
    part_revision: String,
    links: Vec<LinkData>,
    current: bool,
    symbol_default: bool,
    part_default: bool,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LinkData {
    pin: String,
    terminal: Option<String>,
    connection: Option<String>,
}
pub(crate) fn has_mode(rows: &[MappingData]) -> bool {
    rows.iter().any(|r| r.mode.is_some())
}
fn invalid(message: impl ToString) -> Error {
    Error::Invalid(message.to_string())
}
pub(crate) fn encode(maps: &SymbolPartMappings) -> Vec<MappingData> {
    maps.maps()
        .iter()
        .map(|m| MappingData {
            mode: (m.mode != MappingMode::Custom).then(|| m.mode.key().into()),
            symbol_definition: m.symbol.definition.to_string(),
            symbol_revision: m.symbol.revision.to_string(),
            part_definition: m.part.definition.to_string(),
            part_revision: m.part.revision.to_string(),
            links: m
                .links
                .iter()
                .map(|(pin, target)| LinkData {
                    pin: pin.to_string(),
                    terminal: if let PartConnectionRef::Terminal(id) = target {
                        Some(id.to_string())
                    } else {
                        None
                    },
                    connection: if let PartConnectionRef::Catalogue(id) = target {
                        Some(id.to_string())
                    } else {
                        None
                    },
                })
                .collect(),
            current: maps.for_pair(m.symbol, m.part) == Some(m),
            symbol_default: maps.for_symbol(m.symbol) == Some(m),
            part_default: maps.for_part(m.part) == Some(m),
        })
        .collect()
}
pub(crate) fn decode(
    rows: Vec<MappingData>,
    library: &mut ManufacturerLibrary,
) -> Result<(), Error> {
    let mut symbols = std::collections::BTreeSet::new();
    let mut parts = std::collections::BTreeSet::new();
    let mut current = BTreeMap::new();
    for row in rows {
        let symbol = SymbolRef {
            definition: row.symbol_definition.parse().map_err(invalid)?,
            revision: row.symbol_revision.parse().map_err(invalid)?,
        };
        let part = ManufacturerPartRef {
            definition: row.part_definition.parse().map_err(invalid)?,
            revision: row.part_revision.parse().map_err(invalid)?,
        };
        let body = library
            .part(part)
            .ok_or_else(|| invalid("Mapping part revision is missing"))?;
        let endpoints: std::collections::BTreeSet<_> =
            part_mapping_connections(body, &library.details(part).expect("published").record)
                .into_iter()
                .map(|(id, _)| id)
                .collect();
        let mut links = BTreeMap::new();
        for link in row.links {
            let pin = link.pin.parse().map_err(invalid)?;
            let target = match (link.terminal, link.connection) {
                (Some(id), None) => PartConnectionRef::Terminal(id.parse().map_err(invalid)?),
                (None, Some(id)) => PartConnectionRef::Catalogue(id.parse().map_err(invalid)?),
                _ => return Err(invalid("Choose exactly one part connection kind")),
            };
            if !endpoints.contains(&target) || links.insert(pin, target).is_some() {
                return Err(invalid(
                    "Duplicate pin or unknown part connection in mapping",
                ));
            }
        }
        let map = SymbolPartMapping {
            mode: row
                .mode
                .as_deref()
                .map(MappingMode::parse)
                .transpose()
                .map_err(invalid)?
                .unwrap_or_default(),
            symbol,
            part,
            links,
        };
        if library.mappings.maps().contains(&map)
            || (row.symbol_default && !symbols.insert(symbol))
            || (row.part_default && !parts.insert(part))
        {
            return Err(invalid("Duplicate mapping or default recommendation"));
        }
        if row.current
            && current
                .insert((map.symbol, map.part), map.clone())
                .is_some()
        {
            return Err(invalid("Duplicate selected mapping for an exact pair"));
        }
        library
            .mappings
            .restore(map, row.symbol_default, row.part_default)?;
    }
    for map in library.mappings.maps() {
        if !current.contains_key(&(map.symbol, map.part)) {
            return Err(invalid("Each mapped pair needs one selected profile"));
        }
    }
    for map in current.values() {
        library.mappings.select_pair(map)?;
    }
    Ok(())
}

/// Check adapter-facing restored maps against the catalogue before any bytes are staged.
pub(crate) fn validate_sources(library: &ManufacturerLibrary) -> Result<(), Error> {
    for map in library.mappings.maps() {
        let part = library
            .part(map.part)
            .ok_or_else(|| invalid("Mapping part revision is missing"))?;
        let endpoints: std::collections::BTreeSet<_> =
            part_mapping_connections(part, &library.details(map.part).expect("published").record)
                .into_iter()
                .map(|(id, _)| id)
                .collect();
        if map.links.values().any(|id| !endpoints.contains(id)) {
            return Err(invalid("A mapping names an unavailable part connection"));
        }
    }
    Ok(())
}

pub(crate) fn has_selection(data: &[MappingData]) -> bool {
    data.iter().any(|m| m.mode.as_deref() == Some("selection"))
}
