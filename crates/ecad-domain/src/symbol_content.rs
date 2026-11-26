//! Editable symbol content keeps structural invariants separate from publication requirements.
use crate::*;
use std::collections::{BTreeMap, BTreeSet};
/// Structurally valid editable symbol content; may be empty or have unfinished names/labels.
/// Only [`SymbolRevision`] can be bundled, placed or published.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolContent {
    reference: SymbolRef,
    name: String,
    artwork: Vec<SymbolArtwork>,
    presentation: BTreeMap<SymbolPinId, SymbolPinPresentation>,
    pins: BTreeMap<SymbolPinId, SymbolPin>,
}
impl SymbolContent {
    /// Import editable stroke content with deterministic definition-local ordinal artwork IDs.
    /// Use [`Self::from_artwork`] when editing/publishing identified content to retain its IDs.
    /// # Errors
    /// Rejects duplicate identities and invalid graphical paths.
    pub fn new(
        reference: SymbolRef,
        name: String,
        strokes: Vec<Vec<DrawingPoint>>,
        pins: Vec<SymbolPin>,
    ) -> Result<Self, ModelError> {
        let artwork = strokes
            .into_iter()
            .enumerate()
            .map(|(i, points)| SymbolArtwork {
                id: SymbolArtworkId::new(i as u128 + 1).expect("nonzero legacy ordinal"),
                shape: SymbolArtworkShape::Path(points),
            })
            .collect();
        Self::from_artwork(reference, name, artwork, pins, BTreeMap::new())
    }
    /// Validate retained identified artwork and explicit pin presentation.
    /// # Errors
    /// Rejects duplicate/missing identities, invalid shapes and overflowing lead geometry.
    pub fn from_artwork(
        reference: SymbolRef,
        name: String,
        artwork: Vec<SymbolArtwork>,
        pins: Vec<SymbolPin>,
        presentation: BTreeMap<SymbolPinId, SymbolPinPresentation>,
    ) -> Result<Self, ModelError> {
        let mut identities = BTreeSet::new();
        for item in &artwork {
            if !identities.insert(item.id) {
                return Err(SymbolError::DuplicateArtwork(item.id).into());
            }
            item.validate()?;
        }
        let mut by_id = BTreeMap::new();
        for pin in pins {
            let id = pin.id;
            if by_id.insert(id, pin).is_some() {
                return Err(SymbolError::DuplicatePin(id).into());
            }
        }
        let mut presentation = presentation;
        for (id, p) in &presentation {
            let pin = by_id.get(id).ok_or(SymbolError::MissingPin(*id))?;
            p.end(pin.position)?;
            p.label_position(pin.position)?;
        }
        for pin in by_id.values() {
            let p = presentation.get(&pin.id).copied().unwrap_or_default();
            p.label_position(pin.position)?;
        }
        presentation.retain(|_, p| *p != SymbolPinPresentation::default());
        Ok(Self {
            reference,
            name,
            artwork,
            pins: by_id,
            presentation,
        })
    }
    /// Authoritative ordered artwork; object IDs survive geometry and order changes.
    pub fn artwork(&self) -> &[SymbolArtwork] {
        &self.artwork
    }
    /// Definition-owned pin presentation; absent values preserve legacy display.
    pub fn presentation(&self) -> &BTreeMap<SymbolPinId, SymbolPinPresentation> {
        &self.presentation
    }
    /// Resolve a pin's display intent independently of terminal identity.
    pub fn pin_presentation(&self, id: SymbolPinId) -> SymbolPinPresentation {
        self.presentation.get(&id).copied().unwrap_or_default()
    }
    /// Look up exact artwork identity.
    pub fn artwork_item(&self, id: SymbolArtworkId) -> Option<&SymbolArtwork> {
        self.artwork.iter().find(|a| a.id == id)
    }
    /// Exact saved reference.
    pub fn reference(&self) -> SymbolRef {
        self.reference
    }
    /// Literal reusable display name.
    pub fn name(&self) -> &str {
        &self.name
    }
    /// Compatibility projection of path artwork in paint order; excludes text and ellipses.
    /// Allocates derived vertices; use [`Self::artwork`] for retained shape intent.
    pub fn strokes(&self) -> Vec<Vec<DrawingPoint>> {
        self.artwork
            .iter()
            .filter_map(|a| match &a.shape {
                SymbolArtworkShape::Path(p) => Some(p.clone()),
                _ => None,
            })
            .collect()
    }
    /// Pins in stable definition-local identity order.
    pub fn pins(&self) -> impl ExactSizeIterator<Item = &SymbolPin> {
        self.pins.values()
    }
    /// Resolve a pin without interpreting its printed label.
    pub fn pin(&self, id: SymbolPinId) -> Option<&SymbolPin> {
        self.pins.get(&id)
    }
}
