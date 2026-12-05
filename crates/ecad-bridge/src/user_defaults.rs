//! Per-user creation defaults, copied into a new project before its history begins.
use crate::{defaults, dto::BridgeError};
use ecad_domain::{DrawingDocument, DrawingSettings};
use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::Path};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct UserDefaultsFile {
    version: u32,
    drawing: serde_json::Value,
}

fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("user_defaults", e)
}

fn validated(drawing: serde_json::Value) -> Result<DrawingSettings, BridgeError> {
    let settings = defaults::replace(&DrawingSettings::default(), drawing)?;
    // A fresh project has no named styles to satisfy project-local references.
    DrawingDocument::default()
        .set_settings(settings.clone())
        .map_err(error)?;
    Ok(settings)
}

pub(crate) fn load(path: Option<&Path>) -> Result<DrawingSettings, BridgeError> {
    let Some(path) = path else {
        return Ok(DrawingSettings::default());
    };
    let data = match fs::read(path) {
        Ok(data) => data,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(DrawingSettings::default()),
        Err(e) => return Err(error(e)),
    };
    let saved: UserDefaultsFile = serde_json::from_slice(&data).map_err(error)?;
    if saved.version != 1 {
        return Err(error("Unsupported new-project defaults version"));
    }
    validated(saved.drawing)
}

pub(crate) fn save(
    path: Option<&Path>,
    drawing: serde_json::Value,
    expected: serde_json::Value,
) -> Result<(), BridgeError> {
    let path = path.ok_or_else(|| error("User configuration directory is unavailable"))?;
    let current = load(Some(path))?;
    if serde_json::to_value(defaults::project(&current)).map_err(error)? != expected {
        return Err(error(
            "Defaults changed. Reopen Object defaults to edit the current values.",
        ));
    }
    let next = validated(drawing)?;
    if next == current {
        return Ok(());
    }
    let directory = path
        .parent()
        .ok_or_else(|| error("Missing configuration directory"))?;
    fs::create_dir_all(directory).map_err(error)?;
    let mut file = tempfile::NamedTempFile::new_in(directory).map_err(error)?;
    serde_json::to_writer_pretty(
        &mut file,
        &UserDefaultsFile {
            version: 1,
            drawing: serde_json::to_value(defaults::project(&next)).map_err(error)?,
        },
    )
    .map_err(error)?;
    file.flush().map_err(error)?;
    file.as_file().sync_all().map_err(error)?;
    file.persist(path).map_err(error)?;
    Ok(())
}
