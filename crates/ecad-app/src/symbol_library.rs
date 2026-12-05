//! Durable symbol publication, separate from electrical project history and draft editors.
use crate::Recommendation;
use ecad_domain::{
    SymbolDefinitionId, SymbolLibrary, SymbolLibraryError, SymbolRef, SymbolRevision,
};
use std::sync::Arc;

/// Validated complete catalogue and its adapter-owned observed destination/version token.
pub struct SymbolLibrarySnapshot<V> {
    /// Published immutable revisions and explicit recommendations.
    pub catalog: SymbolLibrary,
    /// Exact observed location/content version.
    pub version: V,
}
/// IO boundary for coherent symbol publication, independent of project document saves.
pub trait VersionedSymbolLibraryStore {
    /// Opaque destination/version token.
    type Version: Clone + Eq;
    /// Storage/format/catalogue error, preserving its source.
    type Error: std::error::Error + Send + Sync + From<SymbolLibraryError> + 'static;
    /// Load a complete validated catalogue and observe its version.
    /// # Errors
    /// Reports missing/unreadable/invalid stores without exposing partial state.
    fn load_snapshot(&self) -> Result<SymbolLibrarySnapshot<Self::Version>, Self::Error>;
    /// Persist an explicit whole-definition deletion under the same writer/version checks.
    /// # Errors
    /// All unrelated published revisions retain their history protection.
    fn save_deletion(
        &self,
        catalog: &SymbolLibrary,
        expected: Option<&Self::Version>,
        definition: SymbolDefinitionId,
    ) -> Result<Self::Version, Self::Error>;
    /// Save only against the observed version; None permits creation only. Implementations
    /// retain all published bodies and document writer coordination/durability guarantees.
    /// # Errors
    /// Reports external changes, history rewrites, invalid catalogues and IO failures.
    fn save_if_unchanged(
        &self,
        catalog: &SymbolLibrary,
        expected: Option<&Self::Version>,
    ) -> Result<Self::Version, Self::Error>;
}
/// Publishes complete symbol revisions outside project undo. In-memory state and its
/// observed version change only after successful storage, including recommendation updates.
pub struct SymbolPublisher<S: VersionedSymbolLibraryStore> {
    catalog: SymbolLibrary,
    store: S,
    version: Option<S::Version>,
}
impl<S: VersionedSymbolLibraryStore> SymbolPublisher<S> {
    /// Prepare an empty catalogue for a missing destination without IO.
    pub fn new(store: S) -> Self {
        Self {
            catalog: SymbolLibrary::default(),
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
    pub fn catalog(&self) -> &SymbolLibrary {
        &self.catalog
    }
    /// Publish one complete revision, optionally recommending it in the same save.
    /// Even identical re-publication checks the observed storage version.
    /// # Errors
    /// Failed/conflicting saves or immutable-key conflicts retain the previous state/version.
    pub fn publish(
        &mut self,
        revision: Arc<SymbolRevision>,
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
        definition: SymbolDefinitionId,
        pin: Option<SymbolRef>,
    ) -> Result<bool, S::Error> {
        let mut candidate = self.catalog.clone();
        let changed = candidate.set_recommended(definition, pin)?;
        self.persist(candidate)?;
        Ok(changed)
    }
    /// Commit catalogue-only changes outside project undo.
    /// # Errors
    /// Rejects removed/rewritten history and failed storage without replacing live state.
    pub fn update(&mut self, candidate: SymbolLibrary) -> Result<(), S::Error> {
        for previous in self.catalog.revisions() {
            if candidate.revision(previous.reference()) != Some(previous)
                || candidate.revision_number(previous.reference())
                    != self.catalog.revision_number(previous.reference())
            {
                return Err(ecad_domain::SymbolLibraryError::RevisionConflict(
                    previous.reference(),
                )
                .into());
            }
        }
        self.persist(candidate)
    }
    /// Permanently delete a selected definition, optionally suppressing its installed preset.
    /// # Errors
    /// A stale observation or failed write preserves the complete previous catalogue.
    pub fn delete_definition(
        &mut self,
        id: SymbolDefinitionId,
        preset: bool,
    ) -> Result<(), S::Error> {
        let mut candidate = self.catalog.clone();
        candidate.delete_definition(id);
        if preset {
            candidate.exclude_preset(id);
        }
        let version = self
            .store
            .save_deletion(&candidate, self.version.as_ref(), id)?;
        self.catalog = candidate;
        self.version = Some(version);
        Ok(())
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
    fn persist(&mut self, candidate: SymbolLibrary) -> Result<(), S::Error> {
        let version = self
            .store
            .save_if_unchanged(&candidate, self.version.as_ref())?;
        self.catalog = candidate;
        self.version = Some(version);
        Ok(())
    }
}
