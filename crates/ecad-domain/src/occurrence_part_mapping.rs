//! Offline structural assignment evidence, independent of electrical ratings and drawing geometry.
use crate::*;
use std::collections::BTreeMap;
/// One exact manufacturer reference and its optional existing real terminal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartReferenceBinding {
    /// Printed manufacturer reference, never an identity substitute.
    pub reference: String,
    /// Existing device terminal, or an unused manufacturer connection.
    pub terminal: Option<TerminalId>,
}
/// Captured exact sources, reference identities, links and mode for one actual device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OccurrencePartMapping {
    /// Total injective symbol-pin correspondence to exact manufacturer endpoints.
    pub mapping: SymbolPartMapping,
    /// Complete offline connection evidence, including unused MFP contacts.
    pub connections: BTreeMap<PartConnectionRef, PartReferenceBinding>,
}
impl OccurrencePartMapping {
    /// Reconstruct structural catalogue references without synthesizing electrical declarations.
    pub fn record(&self) -> ManufacturerCatalogueRecord {
        ManufacturerCatalogueRecord {
            connections: Some(
                self.connections
                    .iter()
                    .filter_map(|(id, binding)| match id {
                        PartConnectionRef::Catalogue(id) => Some(ManufacturerConnection {
                            id: *id,
                            reference: binding.reference.clone(),
                            details: String::new(),
                        }),
                        _ => None,
                    })
                    .collect(),
            ),
            ..Default::default()
        }
    }
}
