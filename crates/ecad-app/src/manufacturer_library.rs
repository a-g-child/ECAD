//! Versioned reusable manufacturer publication outside project history.
use ecad_domain::ManufacturerLibrary;
/// Complete observed catalogue with an adapter-owned location/content version.
pub struct ManufacturerLibrarySnapshot<V> {
    /// Validated immutable bodies and visibility.
    pub catalog: ManufacturerLibrary,
    /// Exact observed destination and bytes.
    pub version: V,
}
/// IO boundary for cooperative, immutable catalogue publication.
pub trait VersionedManufacturerLibraryStore {
    /// Adapter-owned destination/version identity.
    type Version: Clone + Eq;
    /// Storage/validation error.
    type Error: std::error::Error + Send + Sync + 'static;
    /// Read a complete catalogue without side effects.
    /// # Errors
    /// Missing, malformed or unreadable stores reject.
    fn load_snapshot(&self) -> Result<ManufacturerLibrarySnapshot<Self::Version>, Self::Error>;
    /// Publish against the exact observed version; None permits creation only.
    /// # Errors
    /// Conflicts, history rewrites, retained locks and IO failures reject.
    fn save_if_unchanged(
        &self,
        catalog: &ManufacturerLibrary,
        expected: Option<&Self::Version>,
    ) -> Result<Self::Version, Self::Error>;
}
