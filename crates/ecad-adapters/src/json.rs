//! Canonical JSON encoding and same-directory temporary-file replacement.

use crate::schema_documents::{DocumentProjectData, TemplatedDocumentData};
use crate::schema_metadata::MetadataProjectData;
use crate::schema_project_templates::CurrentProjectData;
use crate::schema_reuse::ReusableProjectData;
use crate::schema_sheets::SheetProjectData;
use crate::schema_styled_project::{RoutedProjectData, StyledProjectData};
use crate::{
    ProjectFileError,
    schema::{FlatProjectData, LegacyProjectData, ProjectData, VersionEnvelope},
};
use ecad_app::ProjectStore;
use ecad_domain::{Project, ProjectId};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

/// Encode canonical JSON using the earliest compatible project envelope.
/// Current readers support through v46 (placed global labels); local device/cable parts require v29/v30,
/// and bundled part-bearing electrical bodies require v31.
/// Records use identity order, two-space indentation and a final LF.
///
/// No timestamps, session history, or platform line endings are embedded.
/// # Errors
/// Returns a structured model or JSON encoding error without changing the project.
pub fn encode_project(project: &Project) -> Result<String, ProjectFileError> {
    project.validate()?;
    Ok(serde_json::to_string_pretty(
        &crate::schema_template_assignments::AssignedProjectData::from(project),
    )? + "\n")
}

/// Decode and validate a complete project without exposing intermediate objects.
///
/// Free conductor ends are valid. Unknown fields are rejected so loading and
/// resaving cannot silently discard data that this implementation does not know.
/// # Errors
/// Rejects invalid syntax, unsupported versions, unknown fields, duplicate objects,
/// malformed identities, or dangling terminal references.
pub fn decode_project(text: &str) -> Result<Project, ProjectFileError> {
    let envelope: VersionEnvelope = serde_json::from_str(text)?;
    if envelope.schema_version == 1 {
        return Err(ProjectFileError::MigrationRequired(1));
    }
    let raw: serde_json::Value = serde_json::from_str(text)?;
    if envelope.schema_version < 46 && raw.get("global_labels").is_some() {
        return Err(ProjectFileError::UnsupportedVersion(
            envelope.schema_version,
        ));
    }
    if envelope.schema_version < 45 && raw.get("named_nets").is_some() {
        return Err(ProjectFileError::UnsupportedVersion(
            envelope.schema_version,
        ));
    }
    if envelope.schema_version < 44
        && raw["drawing"]["polylines"]
            .as_array()
            .is_some_and(|paths| paths.iter().any(|p| p.get("arc").is_some()))
    {
        return Err(ProjectFileError::UnsupportedVersion(
            envelope.schema_version,
        ));
    }
    if envelope.schema_version < 42
        && (raw["drawing"]["polylines"]
            .as_array()
            .is_some_and(|rows| rows.iter().any(|r| r.get("corner_radii_um").is_some()))
            || raw["template_revisions"].as_array().is_some_and(|rows| {
                rows.iter().any(|r| {
                    r["variants"].as_array().is_some_and(|vs| {
                        vs.iter().any(|v| {
                            v["graphics"].as_array().is_some_and(|gs| {
                                gs.iter().any(|g| g.get("corner_radii_um").is_some())
                            })
                        })
                    })
                })
            }))
    {
        return Err(ProjectFileError::UnsupportedVersion(
            envelope.schema_version,
        ));
    }
    let captions = [
        &raw["drawing"]["anchors"],
        &raw["symbols"]["representations"],
        &raw["symbol_cables"],
    ]
    .into_iter()
    .any(|rows| {
        rows.as_array()
            .is_some_and(|rows| rows.iter().any(|r| r.get("caption_offset_um").is_some()))
    });
    if envelope.schema_version < 41
        && (raw["symbols"]["representations"]
            .as_array()
            .is_some_and(|rows| rows.iter().any(|r| r.get("overview_device").is_some()))
            || raw["symbol_cables"]
                .as_array()
                .is_some_and(|rows| rows.iter().any(|r| r.get("overview").is_some())))
    {
        return Err(ProjectFileError::UnsupportedVersion(
            envelope.schema_version,
        ));
    }
    if envelope.schema_version < 40 && captions {
        return Err(ProjectFileError::UnsupportedVersion(
            envelope.schema_version,
        ));
    }
    if envelope.schema_version < 39
        && raw["symbol_cables"]
            .as_array()
            .is_some_and(|rows| rows.iter().any(|r| r.get("appearance").is_some()))
    {
        return Err(ProjectFileError::UnsupportedVersion(
            envelope.schema_version,
        ));
    }
    if envelope.schema_version < 38
        && raw["symbol_cables"]
            .as_array()
            .is_some_and(|rows| rows.iter().any(|r| r.get("points_um").is_some()))
    {
        return Err(ProjectFileError::UnsupportedVersion(
            envelope.schema_version,
        ));
    }
    if envelope.schema_version < 37 && crate::connector_data::fields(&raw) {
        return Err(ProjectFileError::UnsupportedVersion(
            envelope.schema_version,
        ));
    }
    if envelope.schema_version < 36 && raw.get("part_mappings").is_some() {
        return Err(ProjectFileError::UnsupportedVersion(
            envelope.schema_version,
        ));
    }
    let classified = crate::schema_structure::has_class_field(&raw)
        || raw["definitions"].as_array().is_some_and(|ds| {
            ds.iter()
                .any(crate::schema_structure::definition_requires_class)
        });
    let round = raw["drawing"]["polylines"]
        .as_array()
        .is_some_and(|rows| rows.iter().any(|p| p["ellipse"] == true));
    let mirrored = raw["symbols"]["representations"]
        .as_array()
        .is_some_and(|rows| rows.iter().any(|r| r.get("mirrored").is_some()));
    if ([
        "drawing",
        "symbols",
        "template_revisions",
        "connection_labels",
    ]
    .iter()
    .any(|key| crate::line_pattern_data::contains(&raw[*key]))
        && envelope.schema_version < 35)
        || (mirrored && envelope.schema_version < 34)
        || (envelope.schema_version < 34
            && (round != (envelope.schema_version == 33)
                || (!round && classified != (envelope.schema_version == 32))))
    {
        return Err(ProjectFileError::UnsupportedVersion(
            envelope.schema_version,
        ));
    }
    if envelope.schema_version < 31
        && crate::reusable_part_data::project_requires_parts(&serde_json::from_str(text)?)
    {
        return Err(ProjectFileError::UnsupportedVersion(
            envelope.schema_version,
        ));
    }
    if envelope.schema_version < 30
        && serde_json::from_str::<serde_json::Value>(text)?
            .get("cable_parts")
            .is_some()
    {
        return Err(ProjectFileError::UnsupportedVersion(
            envelope.schema_version,
        ));
    }
    if envelope.schema_version < 29
        && serde_json::from_str::<serde_json::Value>(text)?
            .get("manufacturer_parts")
            .is_some()
    {
        return Err(ProjectFileError::UnsupportedVersion(
            envelope.schema_version,
        ));
    }
    if envelope.schema_version < 28
        && serde_json::from_str::<serde_json::Value>(text)?
            .get("connection_labels")
            .is_some()
    {
        return Err(ProjectFileError::UnsupportedVersion(
            envelope.schema_version,
        ));
    }
    if envelope.schema_version < 27
        && serde_json::from_str::<serde_json::Value>(text)?
            .get("hierarchy")
            .is_some()
    {
        return Err(ProjectFileError::UnsupportedVersion(
            envelope.schema_version,
        ));
    }
    if envelope.schema_version < 26
        && crate::cable_structure_data::project_requires_structure(&serde_json::from_str::<
            serde_json::Value,
        >(text)?)
    {
        return Err(ProjectFileError::UnsupportedVersion(
            envelope.schema_version,
        ));
    }
    if envelope.schema_version < 25
        && crate::terminal_bridge_data::project_requires_bridges(&serde_json::from_str(text)?)
    {
        return Err(ProjectFileError::UnsupportedVersion(
            envelope.schema_version,
        ));
    }
    if envelope.schema_version < 24 {
        let raw: serde_json::Value = serde_json::from_str(text)?;
        if crate::device_kind_data::body_requires_kinds(&raw)
            || raw["definitions"].as_array().is_some_and(|rows| {
                rows.iter()
                    .any(crate::device_kind_data::definition_requires_kinds)
            })
        {
            return Err(ProjectFileError::UnsupportedVersion(
                envelope.schema_version,
            ));
        }
    }
    if envelope.schema_version < 23 {
        let raw: serde_json::Value = serde_json::from_str(text)?;
        if crate::internal_link_data::body_requires_links(&raw)
            || raw["definitions"].as_array().is_some_and(|rows| {
                rows.iter()
                    .any(crate::internal_link_data::definition_requires_links)
            })
        {
            return Err(ProjectFileError::UnsupportedVersion(
                envelope.schema_version,
            ));
        }
    }
    if envelope.schema_version < 22 {
        let raw: serde_json::Value = serde_json::from_str(text)?;
        if crate::conductor_physical_data::body_requires_physical(&raw)
            || raw["definitions"].as_array().is_some_and(|rows| {
                rows.iter()
                    .any(crate::conductor_physical_data::definition_requires_physical)
            })
        {
            return Err(ProjectFileError::UnsupportedVersion(
                envelope.schema_version,
            ));
        }
    }
    if envelope.schema_version == 2 {
        return serde_json::from_str::<FlatProjectData>(text)?.upgrade();
    }
    if envelope.schema_version == 3 {
        return Project::try_from(serde_json::from_str::<ProjectData>(text)?);
    }
    if envelope.schema_version < 20
        && serde_json::from_str::<serde_json::Value>(text)?["template_revisions"]
            .as_array()
            .is_some_and(|revisions| {
                revisions.iter().any(|r| {
                    r["variants"]
                        .as_array()
                        .is_some_and(|variants| variants.iter().any(|v| v.get("fields").is_some()))
                })
            })
    {
        return Err(ProjectFileError::UnsupportedVersion(
            envelope.schema_version,
        ));
    }
    if envelope.schema_version < 16
        && crate::text_format_data::contains_text_format(&serde_json::from_str(text)?)
    {
        return Err(ProjectFileError::UnsupportedVersion(
            envelope.schema_version,
        ));
    }
    if [
        13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35,
        36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46,
    ]
    .contains(&envelope.schema_version)
    {
        return Project::try_from(serde_json::from_str::<
            crate::schema_template_assignments::AssignedProjectData,
        >(text)?);
    }
    if envelope.schema_version == 12 {
        return Project::try_from(serde_json::from_str::<
            crate::schema_template_bundles::BundledProjectData,
        >(text)?);
    }
    if envelope.schema_version == 11 {
        return Project::try_from(serde_json::from_str::<CurrentProjectData>(text)?);
    }
    if envelope.schema_version == 10 {
        return Project::try_from(serde_json::from_str::<
            DocumentProjectData<TemplatedDocumentData>,
        >(text)?);
    }
    if envelope.schema_version == 9 {
        return Project::try_from(serde_json::from_str::<DocumentProjectData>(text)?);
    }
    if envelope.schema_version == 8 {
        return Project::try_from(serde_json::from_str::<SheetProjectData>(text)?);
    }
    if envelope.schema_version == 7 {
        return Project::try_from(serde_json::from_str::<MetadataProjectData>(text)?);
    }
    if envelope.schema_version == 6 {
        return Project::try_from(serde_json::from_str::<RoutedProjectData>(text)?);
    }
    if envelope.schema_version == 5 {
        return Project::try_from(serde_json::from_str::<StyledProjectData>(text)?);
    }
    if envelope.schema_version != 4 {
        return Err(ProjectFileError::UnsupportedVersion(
            envelope.schema_version,
        ));
    }
    let data: ReusableProjectData = serde_json::from_str(text)?;
    Project::try_from(data)
}

/// Explicitly migrate a v1 project, preserving all object IDs and assigning its lineage ID.
///
/// This only converts in memory and never rewrites the source. Save the result to
/// a new destination, then use the current format normally. The caller selects the ID.
/// # Errors
/// Rejects unsupported versions, unknown fields, or invalid electrical references.
pub fn migrate_v1(text: &str, project_id: ProjectId) -> Result<Project, ProjectFileError> {
    let envelope: VersionEnvelope = serde_json::from_str(text)?;
    if envelope.schema_version != 1 {
        return Err(ProjectFileError::UnsupportedVersion(
            envelope.schema_version,
        ));
    }
    if crate::conductor_physical_data::body_requires_physical(&serde_json::from_str(text)?) {
        return Err(ProjectFileError::UnsupportedVersion(1));
    }
    let legacy: LegacyProjectData = serde_json::from_str(text)?;
    legacy.migrate(project_id)
}

/// A single-file project store, independent of editing history.
///
/// Saves encode first, write a temporary file beside the destination, synchronize
/// its contents, then replace the destination. This avoids truncating the existing
/// file before a complete replacement is available. Parent-directory durability,
/// external-change detection, permission preservation, multi-file transactions,
/// and hostile/concurrent filesystem writers are not supported by this low-level API.
/// Use the versioned store contract through `ecad_app::Document` for normal editing.
#[derive(Clone, Debug)]
pub struct JsonFile {
    path: PathBuf,
    saved_template_loading: bool,
}

impl JsonFile {
    /// Target an explicit path; the parent directory must already exist.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            saved_template_loading: false,
        }
    }

    /// Convert legacy frame assignments in memory on load before a desktop clean checkpoint.
    /// The source bytes/version remain observed exactly; only an explicit save writes v13.
    pub fn with_saved_templates(mut self) -> Self {
        self.saved_template_loading = true;
        self
    }
    pub(crate) fn decode(&self, text: &str) -> Result<Project, ProjectFileError> {
        let project = decode_project(text)?;
        if self.saved_template_loading {
            crate::migrate_template_assignments(&project)
        } else {
            Ok(project)
        }
    }
    /// Return the configured project path.
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn stage(&self, text: &str) -> Result<tempfile::NamedTempFile, ProjectFileError> {
        let parent = self
            .path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let mut staged = tempfile::NamedTempFile::new_in(parent)?;
        staged.write_all(text.as_bytes())?;
        staged.as_file().sync_all()?;
        Ok(staged)
    }
}

impl ProjectStore for JsonFile {
    type Error = ProjectFileError;

    fn load(&self) -> Result<Project, Self::Error> {
        self.decode(&fs::read_to_string(&self.path)?)
    }

    fn save(&self, project: &Project) -> Result<(), Self::Error> {
        let text = encode_project(project)?;
        let staged = self.stage(&text)?;
        staged
            .persist(&self.path)
            .map_err(|error| ProjectFileError::Io(error.error))?;
        Ok(())
    }
}
