//! Versioned manufacturer catalogue envelopes; reference information never alters project declarations.
use crate::{
    ManufacturerLibraryFileError as Error, manufacturer_part_data::PartData, picture_base64,
    picture_key,
};
use ecad_domain::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DetailsData {
    definition: String,
    revision: String,
    series: String,
    picture: Option<String>,
    #[serde(
        default,
        deserialize_with = "optional_record",
        skip_serializing_if = "Option::is_none"
    )]
    record: Option<crate::manufacturer_catalogue_data::RecordRow>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Data {
    schema_version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mappings: Option<Vec<crate::symbol_part_mapping_data::MappingData>>,
    parts: Vec<PartData>,
    removed: Vec<String>,
    #[serde(
        default,
        deserialize_with = "optional_details",
        skip_serializing_if = "Option::is_none"
    )]
    details: Option<Vec<DetailsData>>,
    #[serde(
        default,
        deserialize_with = "crate::picture_data::optional_assets",
        skip_serializing_if = "Option::is_none"
    )]
    assets: Option<BTreeMap<String, String>>,
}
fn invalid(text: &str) -> Error {
    Error::Invalid(text.into())
}
/// Encode v1 for plain catalogues, v2 for immutable series and embedded reference pictures.
/// # Errors
/// Invalid or excessive picture assets and encoding failures reject before writing.
pub fn encode_manufacturer_library(c: &ManufacturerLibrary) -> Result<String, Error> {
    crate::symbol_part_mapping_data::validate_sources(c)?;
    let mut details = vec![];
    let mut assets = BTreeMap::new();
    for p in c.parts() {
        let d = c.details(p.reference()).expect("published details");
        d.validate()?;
        if *d == ManufacturerLibraryDetails::default() {
            continue;
        }
        let picture = d.picture.as_ref().map(|p| {
            let key = picture_key(p);
            assets
                .entry(key.clone())
                .or_insert_with(|| picture_base64(p));
            key
        });
        details.push(DetailsData {
            definition: p.reference().definition.to_string(),
            revision: p.reference().revision.to_string(),
            series: d.series.clone(),
            record: (d.record != ManufacturerCatalogueRecord::default())
                .then(|| (&d.record).into()),
            picture,
        });
    }
    // Reuse full codec validation, content addressing and aggregate image budgets.
    crate::picture_data::decode_assets(assets.clone()).map_err(|_| {
        invalid("Reference pictures must be valid PNG/JPEG assets within the library image budget")
    })?;
    let extended = !details.is_empty();
    let structured = details.iter().any(|d| d.record.is_some());
    serde_json::to_string_pretty(&Data {
        mappings: (!c.mappings.maps().is_empty())
            .then(|| crate::symbol_part_mapping_data::encode(&c.mappings)),
        schema_version: if c
            .mappings
            .maps()
            .iter()
            .any(|m| m.mode == ecad_domain::MappingMode::Selection)
        {
            6
        } else if c
            .mappings
            .maps()
            .iter()
            .any(|m| m.mode == MappingMode::Automatic)
        {
            5
        } else if !c.mappings.maps().is_empty() {
            4
        } else if structured {
            3
        } else if extended {
            2
        } else {
            1
        },
        parts: c.parts().map(|p| PartData::from(p.as_ref())).collect(),
        removed: c.removed().map(|id| id.to_string()).collect(),
        details: extended.then_some(details),
        assets: extended.then_some(assets),
    })
    .map_err(|e| Error::Data(e.into()))
}
/// Decode strict v1/v2 catalogues while retaining exact bodies, revision order and reference assets.
/// # Errors
/// Unknown/downgraded envelopes, duplicate/foreign references and invalid assets reject.
pub fn decode_manufacturer_library(text: &str) -> Result<ManufacturerLibrary, Error> {
    let data: Data = serde_json::from_str(text).map_err(|e| Error::Data(e.into()))?;
    if !matches!(data.schema_version, 1..=6) {
        return Err(invalid("Unsupported manufacturer library schema"));
    }
    if (data.schema_version == 1 && (data.details.is_some() || data.assets.is_some()))
        || (matches!(data.schema_version, 2 | 3)
            && (data.details.as_ref().is_none_or(Vec::is_empty) || data.assets.is_none()))
    {
        return Err(invalid(
            "Manufacturer reference information requires the complete v2 envelope",
        ));
    }
    if (data.schema_version < 3
        && data
            .details
            .as_ref()
            .is_some_and(|ds| ds.iter().any(|d| d.record.is_some())))
        || (data.schema_version == 3
            && data
                .details
                .as_ref()
                .is_none_or(|ds| ds.iter().all(|d| d.record.is_none())))
    {
        return Err(invalid(
            "Structured manufacturer information requires the complete v3 envelope",
        ));
    }
    if data.schema_version < 6
        && data
            .mappings
            .as_ref()
            .is_some_and(|rows| crate::symbol_part_mapping_data::has_selection(rows))
    {
        return Err(invalid(
            "Part-only symbol assignment requires manufacturer library v6",
        ));
    }
    if data.schema_version < 5
        && data
            .mappings
            .as_ref()
            .is_some_and(|r| crate::symbol_part_mapping_data::has_mode(r))
    {
        return Err(invalid("Mapping mode requires manufacturer library v5"));
    }
    if (data.schema_version < 4 && data.mappings.is_some())
        || (data.schema_version >= 4 && data.mappings.as_ref().is_none_or(Vec::is_empty))
    {
        return Err(invalid("Symbol mappings require the complete v4 envelope"));
    }
    if data.schema_version >= 4
        && (data.details.is_some() != data.assets.is_some()
            || data.details.as_ref().is_some_and(Vec::is_empty))
    {
        return Err(invalid(
            "Manufacturer reference information requires complete details and assets",
        ));
    }
    let assets =
        crate::picture_data::decode_assets(data.assets.unwrap_or_default()).map_err(|_| {
            invalid("Reference picture assets are invalid or exceed the library image budget")
        })?;
    let mut details = BTreeMap::new();
    let mut used = BTreeSet::new();
    for d in data.details.unwrap_or_default() {
        let pin = ManufacturerPartRef {
            definition: d
                .definition
                .parse()
                .map_err(|e: IdError| invalid(&e.to_string()))?,
            revision: d
                .revision
                .parse()
                .map_err(|e: IdError| invalid(&e.to_string()))?,
        };
        let picture = d
            .picture
            .map(|key| {
                used.insert(key.clone());
                assets.get(&key).cloned().ok_or_else(|| {
                    invalid("A part reference picture is missing from the embedded assets")
                })
            })
            .transpose()?;
        let d = ManufacturerLibraryDetails {
            series: d.series,
            record: d.record.map(|r| r.parse()).transpose()?.unwrap_or_default(),
            picture,
        };
        d.validate()?;
        if d == ManufacturerLibraryDetails::default() || details.insert(pin, d).is_some() {
            return Err(invalid(
                "Duplicate or empty manufacturer reference information",
            ));
        }
    }
    if used.len() != assets.len() {
        return Err(invalid(
            "Manufacturer picture assets must be referenced by a published part",
        ));
    }
    let mut c = ManufacturerLibrary::default();
    for p in data.parts {
        let p = p.parse()?;
        if c.part(p.reference()).is_some() {
            return Err(invalid("Duplicate manufacturer revision"));
        }
        let d = details.remove(&p.reference()).unwrap_or_default();
        c.publish_with_details(p, d)?;
    }
    if !details.is_empty() {
        return Err(invalid(
            "Reference information names an unavailable part revision",
        ));
    }
    for id in data.removed {
        let id = id.parse().map_err(|e: IdError| invalid(&e.to_string()))?;
        if c.is_removed(id) {
            return Err(invalid("Duplicate removed lineage"));
        }
        c.set_removed(id, true)?;
    }
    crate::symbol_part_mapping_data::decode(data.mappings.unwrap_or_default(), &mut c)?;
    Ok(c)
}

fn optional_details<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<Vec<DetailsData>>, D::Error> {
    Vec::<DetailsData>::deserialize(d).map(Some)
}

fn optional_record<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<crate::manufacturer_catalogue_data::RecordRow>, D::Error> {
    crate::manufacturer_catalogue_data::RecordRow::deserialize(d).map(Some)
}
