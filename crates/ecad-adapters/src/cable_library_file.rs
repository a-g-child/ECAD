//! Cooperatively locked, observed-version publication of complete cable catalogues.
use crate::library_lock::{LibraryWriterLock, canonical_library_path, library_lock_path};
use crate::{
    CableLibraryFileError, FileVersion, JsonFile, decode_cable_library, encode_cable_library,
};
use ecad_app::{CableLibrarySnapshot, VersionedCableLibraryStore};
use ecad_domain::CableLibrary;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// A single-file cable catalogue with canonical-parent location/version tokens.
/// Cooperating writers hold an exclusive create-new sidecar through read/check/stage/replace.
/// Reads see complete old/new files. Destination symlinks are rejected; hard-link aliases,
/// uncooperative writers and filesystems lacking exclusive creation/atomic replacement are
/// outside this guarantee. Staged contents are synced; directory durability and permission
/// preservation are unspecified. Retained locks are reported, never automatically stolen.
#[derive(Clone, Debug)]
pub struct CableLibraryFile {
    path: PathBuf,
    create_parent: bool,
}
impl CableLibraryFile {
    /// Target an explicit path. The parent must exist when IO is performed; no IO occurs here.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            create_parent: false,
        }
    }
    /// Allow explicit publication to create the configured parent directory. Construction
    /// and reads remain side-effect free; the default adapter still requires an existing parent.
    pub fn with_parent_creation(mut self) -> Self {
        self.create_parent = true;
        self
    }
    /// Configured destination, independent of project paths.
    pub fn path(&self) -> &Path {
        &self.path
    }
    /// Reserved writer-lock path for diagnostics; this does not acquire/remove a lock.
    /// # Errors
    /// Rejects invalid destinations or missing/inaccessible parents.
    pub fn lock_path(&self) -> Result<PathBuf, CableLibraryFileError> {
        Ok(library_lock_path(&canonical_library_path(&self.path)?))
    }
}
fn decode_bytes(bytes: &[u8]) -> Result<CableLibrary, CableLibraryFileError> {
    let text = std::str::from_utf8(bytes)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    decode_cable_library(text)
}
impl VersionedCableLibraryStore for CableLibraryFile {
    type Version = FileVersion;
    type Error = CableLibraryFileError;
    fn load_snapshot(&self) -> Result<CableLibrarySnapshot<FileVersion>, Self::Error> {
        let path = canonical_library_path(&self.path)?;
        let bytes = fs::read(&path)?;
        Ok(CableLibrarySnapshot {
            catalog: decode_bytes(&bytes)?,
            version: FileVersion::for_path(&path, &bytes)?,
        })
    }
    fn save_if_unchanged(
        &self,
        catalog: &CableLibrary,
        expected: Option<&FileVersion>,
    ) -> Result<FileVersion, Self::Error> {
        if self.create_parent
            && let Some(parent) = self.path.parent().filter(|p| !p.as_os_str().is_empty())
        {
            fs::create_dir_all(parent)?;
        }
        let path = canonical_library_path(&self.path)?;
        let lock = library_lock_path(&path);
        let _lock = LibraryWriterLock::acquire(lock.clone()).map_err(|error| {
            if error.kind() == io::ErrorKind::AlreadyExists {
                CableLibraryFileError::Busy(lock)
            } else {
                error.into()
            }
        })?;
        let bytes = match fs::read(&path) {
            Ok(bytes) => Some(bytes),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => return Err(error.into()),
        };
        let current = bytes
            .as_ref()
            .map(|bytes| FileVersion::for_path(&path, bytes))
            .transpose()?;
        if current.as_ref() != expected {
            return Err(CableLibraryFileError::ExternalChange(path));
        }
        if let Some(bytes) = &bytes {
            let old = decode_bytes(bytes)?;
            for previous in old.revisions() {
                if !catalog.retains_save(&old, previous.reference()) {
                    return Err(CableLibraryFileError::HistoryRewrite(previous.reference()));
                }
            }
        }
        let text = encode_cable_library(catalog)?;
        let version = FileVersion::for_path(&path, text.as_bytes())?;
        if bytes.as_deref() == Some(text.as_bytes()) {
            return Ok(version);
        }
        let staged = JsonFile::new(&path).stage(&text)?;
        if expected.is_some() {
            staged
                .persist(&path)
                .map_err(|error| CableLibraryFileError::Io(error.error))?;
        } else {
            staged.persist_noclobber(&path).map_err(|error| {
                if error.error.kind() == io::ErrorKind::AlreadyExists {
                    CableLibraryFileError::ExternalChange(path)
                } else {
                    CableLibraryFileError::Io(error.error)
                }
            })?;
        }
        Ok(version)
    }
}
