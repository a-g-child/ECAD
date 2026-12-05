//! Cooperatively locked, observed-version publication of complete symbol catalogues.
use crate::library_lock::{LibraryWriterLock, canonical_library_path, library_lock_path};
use crate::{
    FileVersion, JsonFile, SymbolLibraryFileError, decode_symbol_library, encode_symbol_library,
};
use ecad_app::{SymbolLibrarySnapshot, VersionedSymbolLibraryStore};
use ecad_domain::{SymbolDefinitionId, SymbolLibrary};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// A single-file symbol catalogue with canonical-parent location/version tokens.
/// Cooperating writers hold an exclusive create-new sidecar through read/check/stage/replace.
/// Reads see complete old/new files. Destination symlinks are rejected; hard-link aliases,
/// uncooperative writers and filesystems lacking exclusive creation/atomic replacement are
/// outside this guarantee. Staged contents are synced; directory durability and permission
/// preservation are unspecified. Retained locks are reported, never automatically stolen.
#[derive(Clone, Debug)]
pub struct SymbolLibraryFile {
    path: PathBuf,
    create_parent: bool,
}
impl SymbolLibraryFile {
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
    pub fn lock_path(&self) -> Result<PathBuf, SymbolLibraryFileError> {
        Ok(library_lock_path(&canonical_library_path(&self.path)?))
    }
}
fn decode_bytes(bytes: &[u8]) -> Result<SymbolLibrary, SymbolLibraryFileError> {
    let text = std::str::from_utf8(bytes)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    decode_symbol_library(text)
}
impl VersionedSymbolLibraryStore for SymbolLibraryFile {
    type Version = FileVersion;
    type Error = SymbolLibraryFileError;
    fn load_snapshot(&self) -> Result<SymbolLibrarySnapshot<FileVersion>, Self::Error> {
        let path = canonical_library_path(&self.path)?;
        let bytes = fs::read(&path)?;
        Ok(SymbolLibrarySnapshot {
            catalog: decode_bytes(&bytes)?,
            version: FileVersion::for_path(&path, &bytes)?,
        })
    }
    fn save_if_unchanged(
        &self,
        catalog: &SymbolLibrary,
        expected: Option<&FileVersion>,
    ) -> Result<FileVersion, Self::Error> {
        self.write_catalog(catalog, expected, None)
    }
    fn save_deletion(
        &self,
        catalog: &SymbolLibrary,
        expected: Option<&FileVersion>,
        id: SymbolDefinitionId,
    ) -> Result<FileVersion, Self::Error> {
        self.write_catalog(catalog, expected, Some(id))
    }
}
impl SymbolLibraryFile {
    fn write_catalog(
        &self,
        catalog: &SymbolLibrary,
        expected: Option<&FileVersion>,
        deletion: Option<SymbolDefinitionId>,
    ) -> Result<FileVersion, SymbolLibraryFileError> {
        if self.create_parent
            && let Some(parent) = self.path.parent().filter(|p| !p.as_os_str().is_empty())
        {
            fs::create_dir_all(parent)?;
        }
        let path = canonical_library_path(&self.path)?;
        let lock = library_lock_path(&path);
        let _lock = LibraryWriterLock::acquire(lock.clone()).map_err(|error| {
            if error.kind() == io::ErrorKind::AlreadyExists {
                SymbolLibraryFileError::Busy(lock)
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
            return Err(SymbolLibraryFileError::ExternalChange(path));
        }
        if let Some(bytes) = &bytes {
            let old = decode_bytes(bytes)?;
            for previous in old.revisions() {
                if deletion == Some(previous.reference().definition)
                    && catalog.metadata(previous.reference().definition).is_none()
                {
                    continue;
                }
                if catalog.revision(previous.reference()) != Some(previous)
                    || catalog.revision_number(previous.reference())
                        != old.revision_number(previous.reference())
                {
                    return Err(SymbolLibraryFileError::HistoryRewrite(previous.reference()));
                }
            }
        }
        let text = encode_symbol_library(catalog)?;
        let version = FileVersion::for_path(&path, text.as_bytes())?;
        if bytes.as_deref() == Some(text.as_bytes()) {
            return Ok(version);
        }
        let staged = JsonFile::new(&path).stage(&text)?;
        if expected.is_some() {
            staged
                .persist(&path)
                .map_err(|error| SymbolLibraryFileError::Io(error.error))?;
        } else {
            staged.persist_noclobber(&path).map_err(|error| {
                if error.error.kind() == io::ErrorKind::AlreadyExists {
                    SymbolLibraryFileError::ExternalChange(path)
                } else {
                    SymbolLibraryFileError::Io(error.error)
                }
            })?;
        }
        Ok(version)
    }
}
