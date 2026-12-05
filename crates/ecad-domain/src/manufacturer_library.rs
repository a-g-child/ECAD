//! Reusable immutable manufacturer declarations, independent of project occurrence state.
use crate::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// Informational catalogue fields for one exact revision, independent of electrical declarations.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ManufacturerLibraryDetails {
    /// Optional manufacturer series, retaining printed spelling.
    pub series: String,
    /// Optional embedded PNG/JPEG reference picture; never a drawing or checked property.
    pub picture: Option<PictureAsset>,
    /// Identification, sourcing and reference connections/assets for this exact revision.
    pub record: ManufacturerCatalogueRecord,
}
impl ManufacturerLibraryDetails {
    /// Validate optional text and the supported reference-image envelope.
    /// # Errors
    /// Excessive/control text and unsupported image formats reject.
    pub fn validate(&self) -> Result<(), ModelError> {
        if self.series.chars().count() > 2000 || self.series.chars().any(char::is_control) {
            return Err(PartError::Invalid(
                "Series must contain at most 2000 printable characters".into(),
            )
            .into());
        }
        if self
            .picture
            .as_ref()
            .is_some_and(|p| !matches!(p.format(), PictureFormat::Png | PictureFormat::Jpeg))
        {
            return Err(PartError::Invalid("Choose a PNG or JPEG reference picture".into()).into());
        }
        self.record.validate()
    }
}

/// Offline reusable device/connector catalogue. Removal hides a lineage without deleting history.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ManufacturerLibrary {
    /// Structural symbol links and defaults, independent of immutable part revisions.
    pub mappings: SymbolPartMappings,
    parts: BTreeMap<ManufacturerPartRef, Arc<ManufacturerPart>>,
    removed: BTreeSet<ManufacturerPartId>,
    order: Vec<ManufacturerPartRef>,
    details: BTreeMap<ManufacturerPartRef, ManufacturerLibraryDetails>,
}
impl ManufacturerLibrary {
    /// Published bodies in retained publication order.
    pub fn parts(&self) -> impl ExactSizeIterator<Item = &Arc<ManufacturerPart>> {
        self.order.iter().map(|pin| &self.parts[pin])
    }
    /// Read an exact revision; hidden bodies remain available.
    pub fn part(&self, pin: ManufacturerPartRef) -> Option<&Arc<ManufacturerPart>> {
        self.parts.get(&pin)
    }
    /// Informational fields captured with an exact published revision.
    pub fn details(&self, pin: ManufacturerPartRef) -> Option<&ManufacturerLibraryDetails> {
        self.details.get(&pin)
    }
    /// Stable one-based revision number within a lineage, in publication order.
    pub fn revision_number(&self, pin: ManufacturerPartRef) -> Option<usize> {
        self.order
            .iter()
            .filter(|p| p.definition == pin.definition)
            .position(|p| *p == pin)
            .map(|n| n + 1)
    }
    /// Whether a lineage is hidden from new selections.
    pub fn is_removed(&self, id: ManufacturerPartId) -> bool {
        self.removed.contains(&id)
    }
    /// Hidden lineages in stable order.
    pub fn removed(&self) -> impl Iterator<Item = ManufacturerPartId> + '_ {
        self.removed.iter().copied()
    }
    /// Publish an immutable revision. Repeating identical content is idempotent.
    /// # Errors
    /// An existing reference with different content rejects without mutation.
    pub fn publish(&mut self, part: Arc<ManufacturerPart>) -> Result<bool, ModelError> {
        if let Some(old) = self.parts.get(&part.reference()) {
            if old != &part {
                return Err(PartError::Invalid(
                    "Published manufacturer revisions cannot be rewritten".into(),
                )
                .into());
            }
            return Ok(false);
        }
        self.publish_with_details(part, ManufacturerLibraryDetails::default())
    }
    /// Publish a declaration and its reference information atomically.
    /// # Errors
    /// Invalid information or any rewrite of an existing revision rejects without mutation.
    pub fn publish_with_details(
        &mut self,
        part: Arc<ManufacturerPart>,
        details: ManufacturerLibraryDetails,
    ) -> Result<bool, ModelError> {
        details.validate()?;
        if let Some(old) = self.parts.get(&part.reference()) {
            if old != &part || self.details.get(&part.reference()) != Some(&details) {
                return Err(PartError::Invalid(
                    "Published manufacturer revisions cannot be rewritten; create a new revision"
                        .into(),
                )
                .into());
            }
            return Ok(false);
        }
        self.order.push(part.reference());
        self.details.insert(part.reference(), details);
        self.parts.insert(part.reference(), part);
        Ok(true)
    }
    /// Hide or restore a known lineage, preserving every body and existing project pin.
    /// # Errors
    /// Unknown lineages reject.
    pub fn set_removed(&mut self, id: ManufacturerPartId, removed: bool) -> Result<(), ModelError> {
        if !self.parts.keys().any(|p| p.definition == id) {
            return Err(PartError::Invalid("Manufacturer part is unavailable".into()).into());
        }
        if removed {
            self.removed.insert(id);
        } else {
            self.removed.remove(&id);
        }
        Ok(())
    }
    /// Whether all previously published bodies survive unchanged.
    pub fn retains(&self, previous: &Self) -> bool {
        self.mappings.retains(&previous.mappings)
            && self.order.starts_with(&previous.order)
            && previous.parts.iter().all(|(pin, body)| {
                self.parts.get(pin) == Some(body)
                    && self.details.get(pin) == previous.details.get(pin)
            })
    }
}
