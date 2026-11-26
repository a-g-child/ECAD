//! Typed symbol body, mapping and owned-layout errors; failed edits preserve project state.
use crate::*;
use std::{error::Error, fmt};
/// Invalid reusable symbol content or placed terminal ownership.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SymbolError {
    /// A draft command addressed an absent definition-local pin.
    MissingPin(SymbolPinId),
    /// A draft command addressed an absent whole graphical path.
    MissingPath(usize),
    /// A captured artwork identity is unavailable.
    MissingArtwork(SymbolArtworkId),
    /// Artwork IDs must be unique within a definition.
    DuplicateArtwork(SymbolArtworkId),
    /// Invalid retained shape, text appearance or pin presentation.
    InvalidArtwork,
    /// A draft cannot advance its runtime revision counter.
    DraftRevisionExhausted,
    /// New generic equipment must have a distinct designation in its functional scope.
    DuplicateDesignation(String),
    /// Required symbol or local pin label is blank.
    BlankName,
    /// The initial symbol contract needs graphical strokes and at least one pin.
    EmptyBody,
    /// A local pin identity occurs twice.
    DuplicatePin(SymbolPinId),
    /// Local pin labels must be distinct in the initial complete-device contract.
    DuplicatePinLabel,
    /// An exact required saved body is absent.
    MissingRevision(SymbolRef),
    /// Different content cannot replace an immutable revision.
    RevisionConflict(SymbolRef),
    /// Placed representations still pin this revision.
    RevisionInUse(SymbolRef),
    /// A representation identity is already used.
    DuplicateRepresentation(SymbolRepresentationId),
    /// A representation is unavailable.
    MissingRepresentation(SymbolRepresentationId),
    /// Pin/terminal/anchor membership, device ownership or projected positions disagree.
    InvalidMapping(SymbolRepresentationId),
    /// Generic anchor edits must use the owning representation operation instead.
    OwnedAnchor(AnchorId),
    /// Remove touching routes before removing the represented pins.
    RepresentationInUse(SymbolRepresentationId),
    /// Exact restoration cannot change ownership, mapping, styles or its affected set.
    LayoutMismatch,
    /// A revision update must stay within the same symbol definition.
    RevisionLineage,
}
impl fmt::Display for SymbolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingPin(id) => write!(f, "Symbol pin {id} is unavailable"),
            Self::MissingArtwork(id) => write!(f, "Symbol artwork {id} is unavailable"),
            Self::DuplicateArtwork(id) => write!(f, "Duplicate symbol artwork {id}"),
            Self::InvalidArtwork => f.write_str("Invalid symbol artwork, text attributes or pin direction"),
            Self::MissingPath(index) => write!(f, "Symbol path {index} is unavailable"),
            Self::DraftRevisionExhausted => f.write_str("Symbol draft revision exhausted"),
            Self::DuplicateDesignation(value) => write!(f, "Device designation {value} already exists in this scope"),
            Self::BlankName => f.write_str("Symbol and pin names cannot be blank"),
            Self::EmptyBody => f.write_str("A symbol requires graphical content and connection pins"),
            Self::DuplicatePin(id) => write!(f, "Duplicate symbol pin {id}"),
            Self::DuplicatePinLabel => f.write_str("Symbol pin labels must be distinct"),
            Self::MissingRevision(pin) => write!(f, "Symbol revision {} / {} is unavailable", pin.definition, pin.revision),
            Self::RevisionConflict(pin) => write!(f, "Immutable symbol revision {} / {} has conflicting content", pin.definition, pin.revision),
            Self::RevisionInUse(pin) => write!(f, "Symbol revision {} / {} is still represented", pin.definition, pin.revision),
            Self::DuplicateRepresentation(id) => write!(f, "Symbol representation {id} already exists"),
            Self::MissingRepresentation(id) => write!(f, "Symbol representation {id} is unavailable"),
            Self::InvalidMapping(id) => write!(f, "Symbol representation {id} has invalid pin, terminal or anchor mappings"),
            Self::OwnedAnchor(id) => write!(f, "Anchor {id} belongs to a symbol; move or remove the representation instead"),
            Self::RepresentationInUse(id) => write!(f, "Symbol representation {id} has attached routes; remove or review them first"),
            Self::RevisionLineage => f.write_str("Choose another revision of the same symbol definition"),
            Self::LayoutMismatch => f.write_str("Symbol layout must restore exactly its original identities, mappings and route set"),
        }
    }
}
impl Error for SymbolError {}
impl From<SymbolError> for ModelError {
    fn from(value: SymbolError) -> Self {
        Self::Symbol(value)
    }
}
