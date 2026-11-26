//! Cable catalogue organisation and append-only numbered revisions, independent of project ownership.
use crate::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
    sync::Arc,
};
/// One stable category, independent of paths and cable identities.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CableCategory {
    /// Category identity.
    pub id: CableCategoryId,
    /// Optional parent; cycles and missing parents are invalid.
    pub parent: Option<CableCategoryId>,
    /// Nonblank sibling-unique display name.
    pub name: String,
}
/// Mutable catalogue metadata; Specifications and published names remain revision-owned.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CableMetadata {
    /// Optional category membership.
    pub category: Option<CableCategoryId>,
    /// Searchable description.
    pub description: String,
    /// Unique nonblank searchable tags.
    pub tags: Vec<String>,
    /// Hide from normal browsing/new library placements without deleting history.
    pub removed: bool,
}
impl CableMetadata {
    /// Validate field sizes and tag uniqueness independently of current category membership.
    /// # Errors
    /// Returns invalid metadata for out-of-range fields or repeated tags.
    pub fn validate_fields(&self) -> Result<(), CableLibraryError> {
        if self.description.len() > 16384
            || self.tags.len() > 64
            || self.tags.iter().any(|t| t.len() > 128)
        {
            return Err(CableLibraryError::InvalidMetadata);
        }
        let mut tags = BTreeSet::new();
        if self
            .tags
            .iter()
            .any(|t| t.trim().is_empty() || !tags.insert(t.trim().to_lowercase()))
        {
            return Err(CableLibraryError::InvalidMetadata);
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct SavedCable {
    revision: u32,
    metadata: Option<CableMetadata>,
    body: Arc<CableRevision>,
}
/// Complete library content with validated category relationships and immutable revision numbers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CableLibrary {
    categories: BTreeMap<CableCategoryId, CableCategory>,
    revisions: BTreeMap<CableRef, SavedCable>,
    metadata: BTreeMap<CableDefinitionId, CableMetadata>,
    recommended: BTreeMap<CableDefinitionId, CableRef>,
}
impl CableLibrary {
    /// Categories in stable identity order.
    pub fn categories(&self) -> impl Iterator<Item = &CableCategory> {
        self.categories.values()
    }
    /// Definitions and metadata in stable identity order.
    pub fn definitions(&self) -> impl Iterator<Item = (CableDefinitionId, &CableMetadata)> {
        self.metadata.iter().map(|(id, m)| (*id, m))
    }
    /// Exact published bodies in stable identity order.
    pub fn revisions(&self) -> impl Iterator<Item = &CableRevision> {
        self.revisions.values().map(|entry| entry.body.as_ref())
    }
    /// Exact published body.
    pub fn revision(&self, pin: CableRef) -> Option<&CableRevision> {
        self.revisions.get(&pin).map(|entry| entry.body.as_ref())
    }
    /// Stable authored revision number; never inferred from random IDs.
    pub fn revision_number(&self, pin: CableRef) -> Option<u32> {
        self.revisions.get(&pin).map(|entry| entry.revision)
    }
    /// Catalogue fields captured at save time, where available.
    pub fn saved_metadata(&self, pin: CableRef) -> Option<&CableMetadata> {
        self.revisions.get(&pin)?.metadata.as_ref()
    }
    /// Closed revisions must survive exactly. Only the latest numbered working copy may
    /// be replaced, using a fresh identity and retaining its revision number.
    pub fn retains_save(&self, old: &Self, pin: CableRef) -> bool {
        if let Some(entry) = self.revisions.get(&pin) {
            let Some(previous) = old.revisions.get(&pin) else {
                return false;
            };
            if previous == entry {
                return true;
            }
            // Old catalogues stored description, tags and category only at definition level.
            return previous.metadata.is_none()
                && previous.revision == entry.revision
                && previous.body == entry.body
                && entry.metadata.as_ref() == old.metadata(pin.definition);
        }
        let Some(replacement) = self.recommended(pin.definition) else {
            return false;
        };
        self.latest(pin.definition) == Some(replacement)
            && old.latest(pin.definition) == Some(pin)
            && old.revision(replacement).is_none()
            && self.revision_number(replacement) == old.revision_number(pin)
    }
    /// Most recently numbered working copy, independent of catalogue recommendations.
    pub fn latest(&self, definition: CableDefinitionId) -> Option<CableRef> {
        self.revisions
            .iter()
            .filter(|(p, _)| p.definition == definition)
            .max_by_key(|(_, e)| e.revision)
            .map(|(p, _)| *p)
    }
    /// Save a working copy under a fresh identity, or freeze the previous copy and
    /// advance its number when the user explicitly requests a revision.
    /// # Errors
    /// Invalid bodies, reused identities and exhausted numbering leave the library intact.
    pub fn save_working_copy(
        &mut self,
        body: Arc<CableRevision>,
        advance: bool,
        fields: CableMetadata,
    ) -> Result<(), CableLibraryError> {
        let id = body.reference().definition;
        self.record(body, advance, Some(fields))?;
        if let Some(legacy) = self.metadata.get(&id) {
            for (pin, entry) in &mut self.revisions {
                if pin.definition == id && entry.metadata.is_none() {
                    entry.metadata = Some(legacy.clone());
                }
            }
        }
        Ok(())
    }
    /// Explicit recommendation, including for a removed definition.
    pub fn recommended(&self, id: CableDefinitionId) -> Option<CableRef> {
        self.recommended.get(&id).copied()
    }
    /// Catalogue metadata for a definition.
    pub fn metadata(&self, id: CableDefinitionId) -> Option<&CableMetadata> {
        self.metadata.get(&id)
    }
    /// Create/rename/move a category atomically.
    /// # Errors
    /// Rejects blank names, missing parents, cycles and case-insensitive sibling conflicts.
    pub fn set_category(&mut self, mut category: CableCategory) -> Result<bool, CableLibraryError> {
        category.name = category.name.trim().into();
        if category.name.is_empty() || category.name.len() > 128 {
            return Err(CableLibraryError::InvalidCategory(category.id));
        }
        let mut parent = category.parent;
        let mut seen = BTreeSet::from([category.id]);
        while let Some(id) = parent {
            if !seen.insert(id) {
                return Err(CableLibraryError::InvalidCategory(category.id));
            }
            parent = self
                .categories
                .get(&id)
                .ok_or(CableLibraryError::InvalidCategory(id))?
                .parent;
        }
        if self.categories.values().any(|c| {
            c.id != category.id
                && c.parent == category.parent
                && c.name.to_lowercase() == category.name.to_lowercase()
        }) {
            return Err(CableLibraryError::CategoryConflict(category.id));
        }
        if self.categories.get(&category.id) == Some(&category) {
            return Ok(false);
        }
        self.categories.insert(category.id, category);
        Ok(true)
    }
    /// Remove an empty category; definitions and child categories are never removed implicitly.
    /// # Errors
    /// Rejects unavailable or nonempty categories.
    pub fn remove_category(&mut self, id: CableCategoryId) -> Result<(), CableLibraryError> {
        if !self.categories.contains_key(&id) {
            return Err(CableLibraryError::InvalidCategory(id));
        }
        if self.categories.values().any(|c| c.parent == Some(id))
            || self.metadata.values().any(|m| m.category == Some(id))
        {
            return Err(CableLibraryError::CategoryInUse(id));
        }
        self.categories.remove(&id);
        Ok(())
    }
    /// Publish an immutable complete body, assigning its next definition-local number once.
    /// # Errors
    /// Conflicting existing bodies or revision-number exhaustion preserve all state.
    pub fn publish(&mut self, body: Arc<CableRevision>) -> Result<bool, CableLibraryError> {
        if let Some(old) = self.revision(body.reference()) {
            return if old == body.as_ref() {
                Ok(false)
            } else {
                Err(CableLibraryError::RevisionConflict(body.reference()))
            };
        }
        self.record(body, true, None)
    }
    /// Restore a numbered snapshot with its original optional metadata.
    /// # Errors
    /// Duplicate identities, invalid fields or exhausted numbering leave the catalogue unchanged.
    pub fn restore_revision(
        &mut self,
        body: Arc<CableRevision>,
        fields: Option<CableMetadata>,
    ) -> Result<(), CableLibraryError> {
        self.record(body, true, fields)?;
        Ok(())
    }
    fn record(
        &mut self,
        body: Arc<CableRevision>,
        new_revision: bool,
        metadata: Option<CableMetadata>,
    ) -> Result<bool, CableLibraryError> {
        let pin = body.reference();
        if self.revisions.contains_key(&pin) {
            return Err(CableLibraryError::RevisionConflict(pin));
        }
        if let Some(fields) = &metadata {
            fields.validate_fields()?;
            if fields.removed {
                return Err(CableLibraryError::InvalidMetadata);
            }
        }
        let previous = self.latest(pin.definition);
        let revision = match previous.and_then(|p| self.revision_number(p)) {
            None => 1,
            Some(n) if new_revision => n.checked_add(1).ok_or(CableLibraryError::RevisionNumber)?,
            Some(n) => n,
        };
        if !new_revision && let Some(previous) = previous {
            self.revisions.remove(&previous);
            if self.recommended(pin.definition) == Some(previous) {
                self.recommended.insert(pin.definition, pin);
            }
        }
        self.revisions.insert(
            pin,
            SavedCable {
                revision,
                metadata,
                body,
            },
        );
        self.metadata.entry(pin.definition).or_default();
        Ok(true)
    }
    /// Change organisation/description/tags or soft removal without changing any published body.
    /// # Errors
    /// Rejects unavailable definitions/categories and blank or duplicate tags atomically.
    pub fn set_metadata(
        &mut self,
        id: CableDefinitionId,
        metadata: CableMetadata,
    ) -> Result<bool, CableLibraryError> {
        let old = self
            .metadata
            .get(&id)
            .ok_or(CableLibraryError::MissingDefinition(id))?;
        if metadata
            .category
            .is_some_and(|c| !self.categories.contains_key(&c))
        {
            return Err(CableLibraryError::InvalidMetadata);
        }
        metadata.validate_fields()?;
        if old == &metadata {
            return Ok(false);
        }
        self.metadata.insert(id, metadata);
        Ok(true)
    }
    /// Explicitly recommend/clear an exact revision; consuming projects remain unchanged.
    /// # Errors
    /// Rejects missing or foreign-definition references.
    pub fn set_recommended(
        &mut self,
        id: CableDefinitionId,
        pin: Option<CableRef>,
    ) -> Result<bool, CableLibraryError> {
        if !self.metadata.contains_key(&id) {
            return Err(CableLibraryError::MissingDefinition(id));
        }
        if let Some(pin) = pin
            && (pin.definition != id || !self.revisions.contains_key(&pin))
        {
            return Err(CableLibraryError::MissingRevision(pin));
        }
        if self.recommended(id) == pin {
            return Ok(false);
        }
        match pin {
            Some(pin) => {
                self.recommended.insert(id, pin);
            }
            None => {
                self.recommended.remove(&id);
            }
        }
        Ok(true)
    }
}
/// Cable catalogue invariants failed; no partial mutation is implied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CableLibraryError {
    /// Missing category, blank name, unavailable parent or cycle.
    InvalidCategory(CableCategoryId),
    /// A sibling already has this name.
    CategoryConflict(CableCategoryId),
    /// Move children and definitions before removing this category.
    CategoryInUse(CableCategoryId),
    /// Exact immutable identity has different content.
    RevisionConflict(CableRef),
    /// Missing/foreign recommendation or body.
    MissingRevision(CableRef),
    /// Metadata addresses an unavailable definition.
    MissingDefinition(CableDefinitionId),
    /// Invalid category membership or tags.
    InvalidMetadata,
    /// A descriptive cable body is invalid.
    InvalidSpecification(&'static str),
    /// Revision numbers must be contiguous positive u32 values.
    RevisionNumber,
}
impl fmt::Display for CableLibraryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSpecification(message) => f.write_str(message),
            Self::InvalidCategory(id) => write!(f, "Category {id} is missing, blank or cyclic"),
            Self::CategoryConflict(_) => f.write_str("A sibling category already has this name"),
            Self::CategoryInUse(_) => {
                f.write_str("Move child categories and cables before removing this category")
            }
            Self::RevisionConflict(_) => {
                f.write_str("Published cable revisions cannot be rewritten")
            }
            Self::MissingRevision(_) => f.write_str(
                "The exact cable revision is unavailable or belongs to another definition",
            ),
            Self::MissingDefinition(_) => f.write_str("The cable definition is unavailable"),
            Self::InvalidMetadata => {
                f.write_str("Choose an existing category and unique nonblank tags")
            }
            Self::RevisionNumber => {
                f.write_str("Cable revision numbers must be contiguous positive u32 values")
            }
        }
    }
}
impl Error for CableLibraryError {}
