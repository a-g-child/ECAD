//! Symbol library failures preserve storage and catalogue causes.
use crate::ProjectFileError;
use ecad_domain::{SymbolLibraryError, SymbolRef};
use std::{error::Error, fmt, io, path::PathBuf};
/// A symbol library read/publication failed without implying a successful save.
#[derive(Debug)]
pub enum SymbolLibraryFileError {
    /// Filesystem failure.
    Io(io::Error),
    /// Strict persistence/body validation failure.
    Format(ProjectFileError),
    /// Catalogue invariant failure.
    Catalog(SymbolLibraryError),
    /// JSON shape or future schema failure.
    Json(serde_json::Error),
    /// Unsupported schema version.
    Version(u32),
    /// Malformed stable identity.
    Identity(ecad_domain::IdError),
    /// Destination differs from the observed version.
    ExternalChange(PathBuf),
    /// Another writer or retained lock blocks publication.
    Busy(PathBuf),
    /// Removing/rewriting a published body or its revision number is forbidden.
    HistoryRewrite(SymbolRef),
}
impl fmt::Display for SymbolLibraryFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "Symbol library IO failed: {e}"),
            Self::Format(e) => e.fmt(f),
            Self::Catalog(e) => e.fmt(f),
            Self::Json(e) => e.fmt(f),
            Self::Identity(e) => e.fmt(f),
            Self::Version(v) => write!(f, "Unsupported symbol library schema {v}"),
            Self::ExternalChange(p) => write!(
                f,
                "Symbol library changed or was not observed: {}",
                p.display()
            ),
            Self::Busy(p) => write!(f, "Symbol library writer lock exists: {}", p.display()),
            Self::HistoryRewrite(p) => write!(
                f,
                "Cannot remove or rewrite published symbol revision {p:?}"
            ),
        }
    }
}
impl Error for SymbolLibraryFileError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            Self::Format(e) => Some(e),
            Self::Catalog(e) => Some(e),
            Self::Json(e) => Some(e),
            Self::Identity(e) => Some(e),
            _ => None,
        }
    }
}
impl From<io::Error> for SymbolLibraryFileError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<ProjectFileError> for SymbolLibraryFileError {
    fn from(e: ProjectFileError) -> Self {
        Self::Format(e)
    }
}
impl From<SymbolLibraryError> for SymbolLibraryFileError {
    fn from(e: SymbolLibraryError) -> Self {
        Self::Catalog(e)
    }
}
impl From<serde_json::Error> for SymbolLibraryFileError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e)
    }
}
impl From<ecad_domain::IdError> for SymbolLibraryFileError {
    fn from(e: ecad_domain::IdError) -> Self {
        Self::Identity(e)
    }
}
