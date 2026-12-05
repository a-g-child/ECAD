//! Explicit definition copies retain shape intent and require complete fresh local identities.
use ecad_domain::*;
use std::collections::{BTreeMap, BTreeSet};
/// Copy editable content into a separate validated definition without changing the source.
/// Callers allocate identities; no storage, history or recommendation is changed here.
/// # Errors
/// Rejects reused definition/local identities, incomplete maps and invalid publication content.
pub fn copy_symbol(
    source: &SymbolContent,
    reference: SymbolRef,
    name: String,
    pins: BTreeMap<SymbolPinId, SymbolPinId>,
    artwork: BTreeMap<SymbolArtworkId, SymbolArtworkId>,
) -> Result<SymbolRevision, ModelError> {
    let old_pins = source.pins().map(|p| p.id).collect::<BTreeSet<_>>();
    let old_art = source
        .artwork()
        .iter()
        .map(|a| a.id)
        .collect::<BTreeSet<_>>();
    if reference.definition == source.reference().definition
        || pins.keys().copied().collect::<BTreeSet<_>>() != old_pins
        || artwork.keys().copied().collect::<BTreeSet<_>>() != old_art
        || pins.values().any(|id| old_pins.contains(id))
        || artwork.values().any(|id| old_art.contains(id))
    {
        return Err(SymbolError::InvalidArtwork.into());
    }
    let new_pins = source
        .pins()
        .map(|p| SymbolPin {
            id: pins[&p.id],
            label: p.label.clone(),
            position: p.position,
        })
        .collect();
    let new_art = source
        .artwork()
        .iter()
        .map(|a| SymbolArtwork {
            corner_radii: a.corner_radii,
            line_pattern: a.line_pattern,
            id: artwork[&a.id],
            shape: a.shape.clone(),
        })
        .collect();
    let presentation = source
        .presentation()
        .iter()
        .map(|(id, p)| (pins[id], *p))
        .collect();
    SymbolRevision::from_content(
        SymbolContent::from_artwork(reference, name, new_art, new_pins, presentation)?
            .with_connector_contacts(source.connector_contacts())?,
    )
}
/// Explicit owning destination for a new immutable symbol definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolSaveTarget {
    /// Bundle in the current project through its normal command/history.
    Project,
    /// Publish to the independent symbol library outside project undo.
    Library,
}
