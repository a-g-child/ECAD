//! Canonical subsystem libraries through v8, with strict nested electrical body capabilities.

use crate::{
    LibraryFileError, ProjectFileError, schema::VersionEnvelope, schema_definition::DefinitionData,
};
use ecad_domain::{DefinitionRef, LibraryError, SubsystemLibrary, SubsystemRevision};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, sync::Arc};

#[derive(Serialize, Deserialize)]
enum Kind {
    #[serde(rename = "ecad-subsystem-library")]
    SubsystemLibrary,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LibraryData {
    kind: Kind,
    schema_version: u32,
    revisions: Vec<DefinitionData>,
    recommended: Vec<RecommendedData>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RecommendedData {
    definition: String,
    revision: String,
}
fn json_error(error: serde_json::Error) -> LibraryFileError {
    ProjectFileError::from(error).into()
}

/// Encode a canonical library catalog, in identity order with final LF.
/// Project versions are independent. Earlier catalogues retain their compatible envelopes;
/// v7 adds part-bearing electrical bodies (body v9), requirements and explicit maps.
/// # Errors
/// Returns a structured encoding failure without changing the catalog.
pub fn encode_library(catalog: &SubsystemLibrary) -> Result<String, LibraryFileError> {
    let data = LibraryData {
        kind: Kind::SubsystemLibrary,
        schema_version: if catalog
            .revisions()
            .any(|r| crate::connector_data::has_content(r.content()))
        {
            9
        } else if catalog
            .revisions()
            .any(|r| r.content().cables().any(|c| !c.class().is_empty()))
        {
            8
        } else if catalog
            .revisions()
            .any(|r| crate::reusable_part_data::has_parts(r.content()))
        {
            7
        } else if catalog
            .revisions()
            .any(|r| crate::cable_structure_data::project_has_structure(r.content()))
        {
            6
        } else if catalog
            .revisions()
            .any(|r| crate::terminal_bridge_data::project_has_bridges(r.content()))
        {
            5
        } else if catalog
            .revisions()
            .any(|r| crate::device_kind_data::project_has_kinds(r.content()))
        {
            4
        } else if catalog
            .revisions()
            .any(|r| crate::internal_link_data::project_has_links(r.content()))
        {
            3
        } else if catalog
            .revisions()
            .any(|r| crate::conductor_physical_data::project_has_physical(r.content()))
        {
            2
        } else {
            1
        },
        revisions: catalog.revisions().map(DefinitionData::from).collect(),
        recommended: catalog
            .recommendations()
            .map(|(id, source)| RecommendedData {
                definition: id.to_string(),
                revision: source.revision().to_string(),
            })
            .collect(),
    };
    Ok(serde_json::to_string_pretty(&data).map_err(json_error)? + "\n")
}

/// Decode all bodies and resolve recommendations before exposing a catalog.
/// # Errors
/// Rejects unsupported schemas, wrong document kind, unknown fields, duplicates,
/// malformed identities, invalid bodies, or recommendations to missing revisions.
pub fn decode_library(text: &str) -> Result<SubsystemLibrary, LibraryFileError> {
    let envelope: VersionEnvelope = serde_json::from_str(text).map_err(json_error)?;
    if ![1, 2, 3, 4, 5, 6, 7, 8, 9].contains(&envelope.schema_version) {
        return Err(ProjectFileError::UnsupportedVersion(envelope.schema_version).into());
    }
    let raw: serde_json::Value = serde_json::from_str(text).map_err(json_error)?;
    let class_body = raw["revisions"].as_array().is_some_and(|rows| {
        rows.iter()
            .any(crate::schema_structure::definition_requires_class)
    });
    if (envelope.schema_version >= 8) != class_body
        || (envelope.schema_version < 9 && crate::connector_data::fields(&raw))
    {
        return Err(ProjectFileError::UnsupportedVersion(envelope.schema_version).into());
    }
    if envelope.schema_version < 7 {
        let raw: serde_json::Value = serde_json::from_str(text).map_err(json_error)?;
        if raw["revisions"].as_array().is_some_and(|rows| {
            rows.iter()
                .any(crate::reusable_part_data::definition_requires_parts)
        }) {
            return Err(ProjectFileError::UnsupportedVersion(envelope.schema_version).into());
        }
    }
    if envelope.schema_version < 6 {
        let raw: serde_json::Value = serde_json::from_str(text).map_err(json_error)?;
        if raw["revisions"].as_array().is_some_and(|rows| {
            rows.iter()
                .any(|r| crate::cable_structure_data::body_requires_structure(&r["body"]))
        }) {
            return Err(ProjectFileError::UnsupportedVersion(envelope.schema_version).into());
        }
    }
    if envelope.schema_version < 5 {
        let raw: serde_json::Value = serde_json::from_str(text).map_err(json_error)?;
        if raw["revisions"].as_array().is_some_and(|rows| {
            rows.iter()
                .any(crate::terminal_bridge_data::definition_requires_bridges)
        }) {
            return Err(ProjectFileError::UnsupportedVersion(envelope.schema_version).into());
        }
    }
    if envelope.schema_version < 4 {
        let raw: serde_json::Value = serde_json::from_str(text).map_err(json_error)?;
        if raw["revisions"].as_array().is_some_and(|rows| {
            rows.iter()
                .any(crate::device_kind_data::definition_requires_kinds)
        }) {
            return Err(ProjectFileError::UnsupportedVersion(envelope.schema_version).into());
        }
    }
    if envelope.schema_version < 3 {
        let raw: serde_json::Value = serde_json::from_str(text).map_err(json_error)?;
        if raw["revisions"].as_array().is_some_and(|rows| {
            rows.iter()
                .any(crate::internal_link_data::definition_requires_links)
        }) {
            return Err(ProjectFileError::UnsupportedVersion(envelope.schema_version).into());
        }
    }
    if envelope.schema_version == 1 {
        let raw: serde_json::Value = serde_json::from_str(text).map_err(json_error)?;
        if raw["revisions"].as_array().is_some_and(|rows| {
            rows.iter()
                .any(crate::conductor_physical_data::definition_requires_physical)
        }) {
            return Err(ProjectFileError::UnsupportedVersion(1).into());
        }
    }
    let data: LibraryData = serde_json::from_str(text).map_err(json_error)?;
    let mut catalog = SubsystemLibrary::default();
    for data in data.revisions {
        let revision = SubsystemRevision::try_from(data)?;
        let source = revision.source();
        if catalog.revision(source).is_some() {
            return Err(LibraryError::DuplicateRevision(source).into());
        }
        catalog.publish(Arc::new(revision))?;
    }
    let mut seen = BTreeSet::new();
    for data in data.recommended {
        let id = data.definition.parse().map_err(ProjectFileError::from)?;
        let revision = data.revision.parse().map_err(ProjectFileError::from)?;
        if !seen.insert(id) {
            return Err(LibraryError::DuplicateRecommendation(id).into());
        }
        catalog.set_recommended(id, Some(DefinitionRef::new(id, revision)))?;
    }
    Ok(catalog)
}
