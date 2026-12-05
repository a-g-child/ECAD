//! Strict standalone manufacturer catalogue schema and cooperative versioned file publication.
use crate::library_lock::{LibraryWriterLock, canonical_library_path, library_lock_path};
use crate::{
    FileVersion, JsonFile, ProjectFileError, decode_manufacturer_library,
    encode_manufacturer_library,
};
use ecad_app::{ManufacturerLibrarySnapshot, VersionedManufacturerLibraryStore};
use ecad_domain::*;
use std::{fs, io, path::PathBuf};

/// Failure to observe or publish a reusable manufacturer catalogue.
#[derive(Debug)]
pub enum ManufacturerLibraryFileError {
    /// Filesystem failure, including a retained writer lock (AlreadyExists).
    Io(io::Error),
    /// A cooperating writer or interrupted publication retains the sidecar lock.
    Busy(PathBuf),
    /// Invalid JSON or declaration.
    Data(ProjectFileError),
    /// Invalid envelope, duplicate identity or rewritten published body.
    Invalid(String),
    /// Destination bytes changed since observation.
    ExternalChange,
}
impl std::fmt::Display for ManufacturerLibraryFileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "Manufacturer library storage: {e}"),
            Self::Busy(_) => write!(
                f,
                "Manufacturer library publication is locked. Retry after the other writer finishes; inspect a retained lock if a writer was interrupted"
            ),
            Self::Data(e) => e.fmt(f),
            Self::Invalid(e) => e.fmt(f),
            Self::ExternalChange => write!(
                f,
                "Manufacturer library changed on disk; revert fields and reload before saving"
            ),
        }
    }
}
impl std::error::Error for ManufacturerLibraryFileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            Self::Data(e) => Some(e),
            _ => None,
        }
    }
}
impl From<io::Error> for ManufacturerLibraryFileError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<ProjectFileError> for ManufacturerLibraryFileError {
    fn from(e: ProjectFileError) -> Self {
        Self::Data(e)
    }
}
impl From<ModelError> for ManufacturerLibraryFileError {
    fn from(e: ModelError) -> Self {
        Self::Data(e.into())
    }
}
/// Versioned local catalogue. Cooperating writers use the shared create-new sidecar;
/// retained locks are never stolen. Destination symlinks are rejected. Atomic staged
/// replacement protects complete reads; uncooperative writers and directory durability
/// are outside this contract, matching the other local library adapters.
#[derive(Clone, Debug)]
pub struct ManufacturerLibraryFile {
    path: PathBuf,
}
impl ManufacturerLibraryFile {
    /// Configure a destination without IO. Explicit publication creates missing parents.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
}
impl VersionedManufacturerLibraryStore for ManufacturerLibraryFile {
    type Version = FileVersion;
    type Error = ManufacturerLibraryFileError;
    fn load_snapshot(&self) -> Result<ManufacturerLibrarySnapshot<FileVersion>, Self::Error> {
        let path = canonical_library_path(&self.path)?;
        let bytes = fs::read(&path)?;
        let text = std::str::from_utf8(&bytes)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        Ok(ManufacturerLibrarySnapshot {
            catalog: decode_manufacturer_library(text)?,
            version: FileVersion::for_path(&path, &bytes)?,
        })
    }
    fn save_if_unchanged(
        &self,
        catalog: &ManufacturerLibrary,
        expected: Option<&FileVersion>,
    ) -> Result<FileVersion, Self::Error> {
        if let Some(parent) = self.path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent)?;
        }
        let path = canonical_library_path(&self.path)?;
        let lock = library_lock_path(&path);
        let _lock = LibraryWriterLock::acquire(lock.clone()).map_err(|e| {
            if e.kind() == io::ErrorKind::AlreadyExists {
                ManufacturerLibraryFileError::Busy(lock)
            } else {
                e.into()
            }
        })?;
        let bytes = match fs::read(&path) {
            Ok(b) => Some(b),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(e.into()),
        };
        let current = bytes
            .as_ref()
            .map(|b| FileVersion::for_path(&path, b))
            .transpose()?;
        if current.as_ref() != expected {
            return Err(ManufacturerLibraryFileError::ExternalChange);
        }
        if let Some(b) = &bytes {
            let old = decode_manufacturer_library(
                std::str::from_utf8(b)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?,
            )?;
            if !catalog.retains(&old) {
                return Err(ManufacturerLibraryFileError::Invalid(
                    "Published manufacturer history cannot be removed or rewritten".into(),
                ));
            }
        }
        let text = encode_manufacturer_library(catalog)?;
        let version = FileVersion::for_path(&path, text.as_bytes())?;
        if bytes.as_deref() == Some(text.as_bytes()) {
            return Ok(version);
        }
        let staged = JsonFile::new(&path).stage(&text)?;
        if expected.is_some() {
            staged.persist(&path).map_err(|e| e.error)?;
        } else {
            staged.persist_noclobber(&path).map_err(|e| e.error)?;
        }
        Ok(version)
    }
}
