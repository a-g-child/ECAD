//! Symbol catalogue organisation and append-only numbered revisions, independent of project ownership.
use crate::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
    sync::Arc,
};
/// One stable category, independent of paths and symbol identities.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolCategory {
    /// Category identity.
    pub id: SymbolCategoryId,
    /// Optional parent; cycles and missing parents are invalid.
    pub parent: Option<SymbolCategoryId>,
    /// Nonblank sibling-unique display name.
    pub name: String,
}
/// Mutable catalogue metadata; geometry and published names remain revision-owned.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SymbolMetadata {
    /// Optional category membership.
    pub category: Option<SymbolCategoryId>,
    /// Searchable description.
    pub description: String,
    /// Unique nonblank searchable tags.
    pub tags: Vec<String>,
    /// Hide from normal browsing/new library placements without deleting history.
    pub removed: bool,
}
/// Complete library content with validated category relationships and immutable revision numbers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SymbolLibrary {
    excluded_presets: BTreeSet<SymbolDefinitionId>,
    categories: BTreeMap<SymbolCategoryId, SymbolCategory>,
    revisions: BTreeMap<SymbolRef, (u32, Arc<SymbolRevision>)>,
    metadata: BTreeMap<SymbolDefinitionId, SymbolMetadata>,
    recommended: BTreeMap<SymbolDefinitionId, SymbolRef>,
}
impl SymbolLibrary {
    /// Shipped definitions explicitly deleted from this catalogue.
    pub fn excluded_presets(&self) -> &BTreeSet<SymbolDefinitionId> {
        &self.excluded_presets
    }
    /// Suppress a shipped default when composing the catalogue with installed presets.
    pub fn exclude_preset(&mut self, id: SymbolDefinitionId) {
        self.excluded_presets.insert(id);
    }
    /// Delete all catalogue-owned revisions and metadata for one definition.
    pub fn delete_definition(&mut self, id: SymbolDefinitionId) {
        self.revisions.retain(|pin, _| pin.definition != id);
        self.metadata.remove(&id);
        self.recommended.remove(&id);
    }
    /// Categories in stable identity order.
    pub fn categories(&self) -> impl Iterator<Item = &SymbolCategory> {
        self.categories.values()
    }
    /// Definitions and metadata in stable identity order.
    pub fn definitions(&self) -> impl Iterator<Item = (SymbolDefinitionId, &SymbolMetadata)> {
        self.metadata.iter().map(|(id, m)| (*id, m))
    }
    /// Exact published bodies in stable identity order.
    pub fn revisions(&self) -> impl Iterator<Item = &SymbolRevision> {
        self.revisions.values().map(|(_, b)| b.as_ref())
    }
    /// Exact published body.
    pub fn revision(&self, pin: SymbolRef) -> Option<&SymbolRevision> {
        self.revisions.get(&pin).map(|(_, b)| b.as_ref())
    }
    /// Stable authored revision number; never inferred from random IDs.
    pub fn revision_number(&self, pin: SymbolRef) -> Option<u32> {
        self.revisions.get(&pin).map(|(n, _)| *n)
    }
    /// Explicit recommendation, including for a removed definition.
    pub fn recommended(&self, id: SymbolDefinitionId) -> Option<SymbolRef> {
        self.recommended.get(&id).copied()
    }
    /// Catalogue metadata for a definition.
    pub fn metadata(&self, id: SymbolDefinitionId) -> Option<&SymbolMetadata> {
        self.metadata.get(&id)
    }
    /// Create/rename/move a category atomically.
    /// # Errors
    /// Rejects blank names, missing parents, cycles and case-insensitive sibling conflicts.
    pub fn set_category(
        &mut self,
        mut category: SymbolCategory,
    ) -> Result<bool, SymbolLibraryError> {
        category.name = category.name.trim().into();
        if category.name.is_empty() {
            return Err(SymbolLibraryError::InvalidCategory(category.id));
        }
        let mut parent = category.parent;
        let mut seen = BTreeSet::from([category.id]);
        while let Some(id) = parent {
            if !seen.insert(id) {
                return Err(SymbolLibraryError::InvalidCategory(category.id));
            }
            parent = self
                .categories
                .get(&id)
                .ok_or(SymbolLibraryError::InvalidCategory(id))?
                .parent;
        }
        if self.categories.values().any(|c| {
            c.id != category.id
                && c.parent == category.parent
                && c.name.to_lowercase() == category.name.to_lowercase()
        }) {
            return Err(SymbolLibraryError::CategoryConflict(category.id));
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
    pub fn remove_category(&mut self, id: SymbolCategoryId) -> Result<(), SymbolLibraryError> {
        if !self.categories.contains_key(&id) {
            return Err(SymbolLibraryError::InvalidCategory(id));
        }
        if self.categories.values().any(|c| c.parent == Some(id))
            || self.metadata.values().any(|m| m.category == Some(id))
        {
            return Err(SymbolLibraryError::CategoryInUse(id));
        }
        self.categories.remove(&id);
        Ok(())
    }
    /// Publish an immutable complete body, assigning its next definition-local number once.
    /// # Errors
    /// Conflicting existing bodies or revision-number exhaustion preserve all state.
    pub fn publish(&mut self, body: Arc<SymbolRevision>) -> Result<bool, SymbolLibraryError> {
        let pin = body.reference();
        if let Some((_, old)) = self.revisions.get(&pin) {
            return if old == &body {
                Ok(false)
            } else {
                Err(SymbolLibraryError::RevisionConflict(pin))
            };
        }
        let number = self
            .revisions
            .iter()
            .filter(|(p, _)| p.definition == pin.definition)
            .map(|(_, (n, _))| *n)
            .max()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(SymbolLibraryError::RevisionNumber)?;
        self.revisions.insert(pin, (number, body));
        self.metadata.entry(pin.definition).or_default();
        Ok(true)
    }
    /// Change organisation/description/tags or soft removal without changing any published body.
    /// # Errors
    /// Rejects unavailable definitions/categories and blank or duplicate tags atomically.
    pub fn set_metadata(
        &mut self,
        id: SymbolDefinitionId,
        metadata: SymbolMetadata,
    ) -> Result<bool, SymbolLibraryError> {
        let old = self
            .metadata
            .get(&id)
            .ok_or(SymbolLibraryError::MissingDefinition(id))?;
        if metadata
            .category
            .is_some_and(|c| !self.categories.contains_key(&c))
        {
            return Err(SymbolLibraryError::InvalidMetadata);
        }
        let mut tags = BTreeSet::new();
        if metadata
            .tags
            .iter()
            .any(|t| t.trim().is_empty() || !tags.insert(t.trim().to_lowercase()))
        {
            return Err(SymbolLibraryError::InvalidMetadata);
        }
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
        id: SymbolDefinitionId,
        pin: Option<SymbolRef>,
    ) -> Result<bool, SymbolLibraryError> {
        if !self.metadata.contains_key(&id) {
            return Err(SymbolLibraryError::MissingDefinition(id));
        }
        if let Some(pin) = pin
            && (pin.definition != id || !self.revisions.contains_key(&pin))
        {
            return Err(SymbolLibraryError::MissingRevision(pin));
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
/// Symbol catalogue invariants failed; no partial mutation is implied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SymbolLibraryError {
    /// Missing category, blank name, unavailable parent or cycle.
    InvalidCategory(SymbolCategoryId),
    /// A sibling already has this name.
    CategoryConflict(SymbolCategoryId),
    /// Move children and definitions before removing this category.
    CategoryInUse(SymbolCategoryId),
    /// Exact immutable identity has different content.
    RevisionConflict(SymbolRef),
    /// Missing/foreign recommendation or body.
    MissingRevision(SymbolRef),
    /// Metadata addresses an unavailable definition.
    MissingDefinition(SymbolDefinitionId),
    /// Invalid category membership or tags.
    InvalidMetadata,
    /// Revision numbers must be contiguous positive u32 values.
    RevisionNumber,
}
impl fmt::Display for SymbolLibraryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCategory(id) => write!(f, "Category {id} is missing, blank or cyclic"),
            Self::CategoryConflict(_) => f.write_str("A sibling category already has this name"),
            Self::CategoryInUse(_) => {
                f.write_str("Move child categories and symbols before removing this category")
            }
            Self::RevisionConflict(_) => {
                f.write_str("Published symbol revisions cannot be rewritten")
            }
            Self::MissingRevision(_) => f.write_str(
                "The exact symbol revision is unavailable or belongs to another definition",
            ),
            Self::MissingDefinition(_) => f.write_str("The symbol definition is unavailable"),
            Self::InvalidMetadata => {
                f.write_str("Choose an existing category and unique nonblank tags")
            }
            Self::RevisionNumber => {
                f.write_str("Symbol revision numbers must be contiguous positive u32 values")
            }
        }
    }
}
impl Error for SymbolLibraryError {}
