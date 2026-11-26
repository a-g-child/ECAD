//! Immutable schematic connector geometry; contact identity is independent of its printed identifier.
use crate::*;
use std::collections::{BTreeMap, BTreeSet};
/// Exact project-bundled immutable profile reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConnectorProfileRef {
    /// Reusable profile lineage.
    pub definition: ConnectorProfileId,
    /// Immutable complete body revision.
    pub revision: ConnectorProfileRevisionId,
}
/// Declared reference face; legacy front/rear do not assert verified mating orientation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectorFace {
    /// Explicit mating-face schematic.
    Mating,
    /// Explicit wiring-side schematic.
    Wiring,
    /// Legacy front view, without a manufacturer verification claim.
    Front,
    /// Legacy rear view, without a manufacturer verification claim.
    Rear,
}
/// Contact artwork type; changing a view never changes gender.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContactKind {
    /// Project-neutral contact.
    Generic,
    /// Male pin artwork.
    Pin,
    /// Female socket artwork.
    Socket,
}
/// One profile-local contact, never an electrical project terminal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectorContact {
    /// Stable local identity, scoped by the profile reference.
    pub id: ContactId,
    /// Printed identifier, independent of terminal mapping.
    pub identifier: String,
    /// Reference-face schematic position in integer micrometres.
    pub position: DrawingPoint,
    /// Positive schematic contact radius.
    pub radius: DrawingLength,
    /// Explicit contact artwork type.
    pub kind: ContactKind,
}
/// An explicitly supplied opposite-face body, not a universal mirror operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectorOppositeFace {
    /// Complete same-contact identity map in schematic micrometres.
    pub positions: BTreeMap<ContactId, DrawingPoint>,
    /// Explicit outline/keying paths for this face.
    pub outlines: Vec<Vec<DrawingPoint>>,
}
/// Editable candidate content; publication validates and freezes the complete value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectorProfileContent {
    /// Exact immutable identity.
    pub reference: ConnectorProfileRef,
    /// Human-readable profile name.
    pub name: String,
    /// Provenance and schematic-unit declaration; no verified accuracy is inferred.
    pub source: String,
    /// Declared reference face.
    pub reference_face: ConnectorFace,
    /// Identified contacts; all remain available even when unmapped.
    pub contacts: Vec<ConnectorContact>,
    /// Schematic reference-face outline/keying paths.
    pub outlines: Vec<Vec<DrawingPoint>>,
    /// Optional explicitly defined alternate view.
    pub opposite: Option<ConnectorOppositeFace>,
}
/// Validated immutable schematic profile, bundled offline without a library lookup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectorProfile {
    content: ConnectorProfileContent,
}
impl ConnectorProfile {
    /// Freeze complete identified geometry in canonical contact identity order.
    /// # Errors
    /// Blank metadata, duplicate IDs/identifiers/positions, incomplete opposite faces,
    /// more than 128 contacts, or out-of-bounds/invalid geometry reject.
    pub fn new(mut content: ConnectorProfileContent) -> Result<Self, ModelError> {
        let invalid = |s: &str| ConnectionLabelError::Invalid(s.into());
        if content.name.trim().is_empty() || content.source.trim().is_empty() {
            return Err(invalid("Profile name and provenance are required").into());
        }
        if content.contacts.is_empty() || content.contacts.len() > 128 {
            return Err(invalid("A profile needs 1–128 identified contacts").into());
        }
        let mut ids = BTreeSet::new();
        let mut identifiers = BTreeSet::new();
        let mut positions = BTreeSet::new();
        for c in &content.contacts {
            if c.identifier.trim().is_empty()
                || !ids.insert(c.id)
                || !identifiers.insert(c.identifier.as_str())
                || !positions.insert((c.position.x, c.position.y))
            {
                return Err(invalid(
                    "Contacts require unique IDs, nonblank identifiers and distinct positions",
                )
                .into());
            }
            check_point(c.position)?;
            if c.radius.micrometres() > 100000 {
                return Err(invalid("Schematic contact radius exceeds 100000 µm").into());
            }
        }
        check_paths(&content.outlines)?;
        if let Some(face) = &content.opposite {
            if face.positions.keys().copied().collect::<BTreeSet<_>>() != ids {
                return Err(invalid(
                    "An opposite face must position every exact reference contact",
                )
                .into());
            }
            let mut seen = BTreeSet::new();
            for p in face.positions.values() {
                check_point(*p)?;
                if !seen.insert((p.x, p.y)) {
                    return Err(
                        invalid("Opposite-face contacts must have distinct positions").into(),
                    );
                }
            }
            check_paths(&face.outlines)?;
        }
        content.contacts.sort_by_key(|c| c.id);
        Ok(Self { content })
    }
    /// Borrow the exact frozen body; edits require a new immutable reference.
    pub fn content(&self) -> &ConnectorProfileContent {
        &self.content
    }
    /// Exact profile lineage and revision.
    pub fn reference(&self) -> ConnectorProfileRef {
        self.content.reference
    }
}
fn check_point(p: DrawingPoint) -> Result<(), ModelError> {
    if p.x.unsigned_abs() > 1_000_000 || p.y.unsigned_abs() > 1_000_000 {
        return Err(ConnectionLabelError::Invalid(
            "Profile geometry must lie within ±1000000 schematic µm".into(),
        )
        .into());
    }
    Ok(())
}
fn check_paths(paths: &[Vec<DrawingPoint>]) -> Result<(), ModelError> {
    if paths.len() > 64 {
        return Err(
            ConnectionLabelError::Invalid("Use at most 64 profile outline paths".into()).into(),
        );
    }
    for path in paths {
        if path.len() < 2 || path.len() > 2048 || path.iter().all(|p| p == &path[0]) {
            return Err(ConnectionLabelError::Invalid(
                "Outline paths need 2–2048 vertices and nonzero extent".into(),
            )
            .into());
        }
        for p in path {
            check_point(*p)?;
        }
    }
    Ok(())
}
