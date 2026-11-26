//! Durable cable publication, separate from electrical project history and draft editors.
use crate::Recommendation;
use ecad_domain::{CableDefinitionId, CableLibrary, CableLibraryError, CableRef, CableRevision};
use std::sync::Arc;

/// Validated complete catalogue and its adapter-owned observed destination/version token.
pub struct CableLibrarySnapshot<V> {
    /// Published immutable revisions and explicit recommendations.
    pub catalog: CableLibrary,
    /// Exact observed location/content version.
    pub version: V,
}
/// IO boundary for coherent cable publication, independent of project document saves.
pub trait VersionedCableLibraryStore {
    /// Opaque destination/version token.
    type Version: Clone + Eq;
    /// Storage/format/catalogue error, preserving its source.
    type Error: std::error::Error + Send + Sync + From<CableLibraryError> + 'static;
    /// Load a complete validated catalogue and observe its version.
    /// # Errors
    /// Reports missing/unreadable/invalid stores without exposing partial state.
    fn load_snapshot(&self) -> Result<CableLibrarySnapshot<Self::Version>, Self::Error>;
    /// Save only against the observed version; None permits creation only. Implementations
    /// retain all closed revision snapshots and document writer coordination/durability guarantees.
    /// # Errors
    /// Reports external changes, history rewrites, invalid catalogues and IO failures.
    fn save_if_unchanged(
        &self,
        catalog: &CableLibrary,
        expected: Option<&Self::Version>,
    ) -> Result<Self::Version, Self::Error>;
}
/// Publishes complete cable revisions outside project undo. In-memory state and its
/// observed version change only after successful storage, including recommendation updates.
pub struct CablePublisher<S: VersionedCableLibraryStore> {
    catalog: CableLibrary,
    store: S,
    version: Option<S::Version>,
}
impl<S: VersionedCableLibraryStore> CablePublisher<S> {
    /// Prepare an empty catalogue for a missing destination without IO.
    pub fn new(store: S) -> Self {
        Self {
            catalog: CableLibrary::default(),
            store,
            version: None,
        }
    }
    /// Observe an existing validated catalogue.
    /// # Errors
    /// Returns storage/validation errors without partial publisher state.
    pub fn open(store: S) -> Result<Self, S::Error> {
        let snapshot = store.load_snapshot()?;
        Ok(Self {
            catalog: snapshot.catalog,
            store,
            version: Some(snapshot.version),
        })
    }
    /// Inspect successfully published content; callers cannot mutate it in place.
    pub fn catalog(&self) -> &CableLibrary {
        &self.catalog
    }
    /// Publish one complete revision, optionally recommending it in the same save.
    /// Even identical re-publication checks the observed storage version.
    /// # Errors
    /// Failed/conflicting saves or immutable-key conflicts retain the previous state/version.
    pub fn publish(
        &mut self,
        revision: Arc<CableRevision>,
        recommendation: Recommendation,
    ) -> Result<bool, S::Error> {
        let pin = revision.reference();
        let mut candidate = self.catalog.clone();
        let mut changed = candidate.publish(revision)?;
        if recommendation == Recommendation::RecommendPublished {
            changed |= candidate.set_recommended(pin.definition, Some(pin))?;
        }
        self.persist(candidate)?;
        Ok(changed)
    }
    /// Explicitly change/clear a recommendation; earlier revisions remain available.
    /// # Errors
    /// Invalid targets and failed saves preserve the existing catalogue/version.
    pub fn set_recommended(
        &mut self,
        definition: CableDefinitionId,
        pin: Option<CableRef>,
    ) -> Result<bool, S::Error> {
        let mut candidate = self.catalog.clone();
        let changed = candidate.set_recommended(definition, pin)?;
        self.persist(candidate)?;
        Ok(changed)
    }
    /// Commit catalogue-only changes outside project undo.
    /// # Errors
    /// Rejects removed/rewritten history and failed storage without replacing live state.
    pub fn update(&mut self, candidate: CableLibrary) -> Result<(), S::Error> {
        for previous in self.catalog.revisions() {
            if !candidate.retains_save(&self.catalog, previous.reference()) {
                return Err(
                    ecad_domain::CableLibraryError::RevisionConflict(previous.reference()).into(),
                );
            }
        }
        self.persist(candidate)
    }
    /// Explicitly reload the complete store. Failed reloads retain previous observations.
    /// # Errors
    /// Reports missing/unreadable/invalid replacements without changing this publisher.
    pub fn reload(&mut self) -> Result<(), S::Error> {
        let snapshot = self.store.load_snapshot()?;
        self.catalog = snapshot.catalog;
        self.version = Some(snapshot.version);
        Ok(())
    }
    fn persist(&mut self, candidate: CableLibrary) -> Result<(), S::Error> {
        let version = self
            .store
            .save_if_unchanged(&candidate, self.version.as_ref())?;
        self.catalog = candidate;
        self.version = Some(version);
        Ok(())
    }
}
