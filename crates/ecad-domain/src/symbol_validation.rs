//! Publication diagnostics refer to stable local targets and never mutate editable content.
use crate::*;
use std::collections::BTreeMap;
/// One navigable publication requirement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolIssue {
    /// Stable transport-independent issue category.
    pub kind: SymbolIssueKind,
    /// Exact local object to select, or the definition itself.
    pub target: Option<SymbolElement>,
}
/// Publication requirements that editable content is allowed to leave unfinished.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolIssueKind {
    /// The definition needs a display name.
    BlankName,
    /// A connection symbol requires graphical content.
    MissingArtwork,
    /// A connection symbol requires at least one local pin.
    MissingPins,
    /// A pin label is unfinished.
    BlankPinLabel,
    /// Several local pins use the same label.
    DuplicatePinLabel,
}
impl SymbolIssue {
    /// Specific user-facing explanation; target navigation is supplied separately.
    pub fn message(&self) -> &'static str {
        match self.kind {
            SymbolIssueKind::BlankName => "Enter a symbol name",
            SymbolIssueKind::MissingArtwork => "Draw at least one artwork object",
            SymbolIssueKind::MissingPins => "Add at least one connection pin",
            SymbolIssueKind::BlankPinLabel => "Enter a label for this pin",
            SymbolIssueKind::DuplicatePinLabel => "Give this pin a unique label",
        }
    }
    pub(crate) fn error(&self) -> SymbolError {
        match self.kind {
            SymbolIssueKind::BlankName | SymbolIssueKind::BlankPinLabel => SymbolError::BlankName,
            SymbolIssueKind::MissingArtwork | SymbolIssueKind::MissingPins => {
                SymbolError::EmptyBody
            }
            SymbolIssueKind::DuplicatePinLabel => SymbolError::DuplicatePinLabel,
        }
    }
}
impl SymbolContent {
    /// Return every publication issue in deterministic definition/pin order.
    /// Geometry and identity validity are enforced when content is constructed.
    pub fn issues(&self) -> Vec<SymbolIssue> {
        let mut issues = vec![];
        let mut add = |kind, target| issues.push(SymbolIssue { kind, target });
        if self.name().trim().is_empty() {
            add(SymbolIssueKind::BlankName, None);
        }
        if self.artwork().is_empty() {
            add(SymbolIssueKind::MissingArtwork, None);
        }
        if self.pins().len() == 0 && self.connector_contacts().is_none() {
            add(SymbolIssueKind::MissingPins, None);
        }
        let mut counts = BTreeMap::<&str, usize>::new();
        for pin in self.pins() {
            *counts.entry(&pin.label).or_default() += 1;
        }
        for pin in self.pins() {
            let kind = if pin.label.trim().is_empty() {
                Some(SymbolIssueKind::BlankPinLabel)
            } else if counts[pin.label.as_str()] > 1 {
                Some(SymbolIssueKind::DuplicatePinLabel)
            } else {
                None
            };
            if let Some(kind) = kind {
                add(kind, Some(SymbolElement::Pin(pin.id)));
            }
        }
        issues
    }
}
