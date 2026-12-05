//! Reusable structural pin maps and explicit default recommendations, separate from published bodies.
use crate::*;
use std::collections::{BTreeMap, BTreeSet};
/// Stable part-local endpoint kind; catalogue references never masquerade as checked contacts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PartConnectionRef {
    /// Checked manufacturer contact.
    Terminal(PartTerminalId),
    /// Informational manufacturer connection.
    Catalogue(ManufacturerConnectionId),
}
/// One immutable structural mapping. All symbol pins map, while unused part connections are allowed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolPartMapping {
    /// Saved automatic/custom intent, independent of equal-valued connections.
    pub mode: MappingMode,
    /// Exact symbol revision, without adopting later recommendations.
    pub symbol: SymbolRef,
    /// Exact manufacturer revision.
    pub part: ManufacturerPartRef,
    /// Every local symbol pin maps to a distinct part-local endpoint.
    pub links: BTreeMap<SymbolPinId, PartConnectionRef>,
}
/// Part endpoint identities and printed names, never electrical ratings inferred from labels.
pub fn part_mapping_connections(
    part: &ManufacturerPart,
    record: &ManufacturerCatalogueRecord,
) -> Vec<(PartConnectionRef, String)> {
    if !part.content().terminals.is_empty() {
        part.content()
            .terminals
            .iter()
            .map(|t| (PartConnectionRef::Terminal(t.id), t.designation.clone()))
            .collect()
    } else {
        record
            .connections
            .iter()
            .flatten()
            .map(|t| (PartConnectionRef::Catalogue(t.id), t.reference.clone()))
            .collect()
    }
}
impl SymbolPartMapping {
    /// Validate exact sources and a total, injective mapping of the symbol's pins.
    /// # Errors
    /// Missing/foreign pins or contacts, duplicate targets and mismatched revisions reject.
    pub fn validate(
        &self,
        symbol: &SymbolRevision,
        part: &ManufacturerPart,
        record: &ManufacturerCatalogueRecord,
    ) -> Result<(), ModelError> {
        if self.mode == MappingMode::Selection {
            if symbol.connector_contacts().is_none()
                || !self.links.is_empty()
                || self.symbol != symbol.reference()
                || self.part != part.reference()
            {
                return Err(PartError::Invalid(
                    "A part-only assignment requires a cable connector symbol and no contact links"
                        .into(),
                )
                .into());
            }
            return Ok(());
        }
        let connections = part_mapping_connections(part, record);
        if connections
            .iter()
            .map(|(_, name)| name.trim())
            .collect::<BTreeSet<_>>()
            .len()
            != connections.len()
        {
            return Err(PartError::Invalid(
                "Use unique part connection references before publishing a placement mapping"
                    .into(),
            )
            .into());
        }
        let endpoints: BTreeSet<_> = connections.into_iter().map(|(id, _)| id).collect();
        let targets: BTreeSet<_> = self.links.values().copied().collect();
        if self.links.is_empty()
            || self.links.len() > 256
            || self.symbol != symbol.reference()
            || self.part != part.reference()
            || self.links.len() != symbol.pins().count()
            || symbol.pins().any(|p| !self.links.contains_key(&p.id))
            || targets.len() != self.links.len()
            || !targets.is_subset(&endpoints)
        {
            return Err(PartError::Invalid("Map every symbol pin to a different part connection; unused part connections are allowed".into()).into());
        }
        if self.mode == MappingMode::Automatic {
            let mut expected = Self {
                mode: MappingMode::Custom,
                symbol: self.symbol,
                part: self.part,
                links: BTreeMap::new(),
            };
            expected.auto_map(symbol, part, record);
            if expected.links != self.links {
                return Err(PartError::Invalid(
                    "Automatic mappings must follow unique exact references".into(),
                )
                .into());
            }
        }
        Ok(())
    }
    /// Match unique identical printed references, preserving explicit links. Ambiguous names remain unmapped.
    pub fn auto_map(
        &mut self,
        symbol: &SymbolRevision,
        part: &ManufacturerPart,
        record: &ManufacturerCatalogueRecord,
    ) {
        let connections = part_mapping_connections(part, record);
        for pin in symbol.pins() {
            if self.links.contains_key(&pin.id)
                || symbol.pins().filter(|p| p.label == pin.label).count() != 1
            {
                continue;
            }
            let matches: Vec<_> = connections
                .iter()
                .filter(|(_, name)| name == &pin.label)
                .collect();
            if matches.len() == 1 && !self.links.values().any(|v| *v == matches[0].0) {
                self.links.insert(pin.id, matches[0].0);
            }
        }
    }
}
/// Published pair maps with independent, explicit defaults in each direction.
/// Updating a default never changes an existing project occurrence or published source body.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SymbolPartMappings {
    maps: Vec<SymbolPartMapping>,
    current: BTreeMap<(SymbolRef, ManufacturerPartRef), usize>,
    symbol_defaults: BTreeMap<SymbolRef, usize>,
    part_defaults: BTreeMap<ManufacturerPartRef, usize>,
}
impl SymbolPartMappings {
    /// Immutable retained mapping history, in publication order.
    pub fn maps(&self) -> &[SymbolPartMapping] {
        &self.maps
    }
    /// Most recently saved map for one exact pair, independent of automatic defaults.
    pub fn for_pair(
        &self,
        symbol: SymbolRef,
        part: ManufacturerPartRef,
    ) -> Option<&SymbolPartMapping> {
        self.current.get(&(symbol, part)).map(|i| &self.maps[*i])
    }
    /// Recommended map for new placements of this exact symbol.
    pub fn for_symbol(&self, symbol: SymbolRef) -> Option<&SymbolPartMapping> {
        self.symbol_defaults.get(&symbol).map(|i| &self.maps[*i])
    }
    /// Recommended map for this exact manufacturer revision.
    pub fn for_part(&self, part: ManufacturerPartRef) -> Option<&SymbolPartMapping> {
        self.part_defaults.get(&part).map(|i| &self.maps[*i])
    }
    /// Publish a validated structural map, optionally recommending it in either direction.
    /// # Errors
    /// Invalid source mappings reject before history or defaults change.
    pub fn publish(
        &mut self,
        map: SymbolPartMapping,
        symbol: &SymbolRevision,
        part: &ManufacturerPart,
        record: &ManufacturerCatalogueRecord,
        symbol_default: bool,
        part_default: bool,
    ) -> Result<(), ModelError> {
        map.validate(symbol, part, record)?;
        if !symbol_default
            && self
                .for_symbol(map.symbol)
                .is_some_and(|old| old.part == map.part)
        {
            self.symbol_defaults.remove(&map.symbol);
        }
        if !part_default
            && self
                .for_part(map.part)
                .is_some_and(|old| old.symbol == map.symbol)
        {
            self.part_defaults.remove(&map.part);
        }
        self.restore(map, symbol_default, part_default)
    }
    /// Restore retained map structure; source validation is repeated before use.
    /// # Errors
    /// Duplicate targets or excessive/empty mappings reject.
    pub fn restore(
        &mut self,
        map: SymbolPartMapping,
        symbol_default: bool,
        part_default: bool,
    ) -> Result<(), ModelError> {
        if (map.mode == MappingMode::Selection && !map.links.is_empty())
            || (map.links.is_empty() && map.mode != MappingMode::Selection)
            || map.links.len() > 256
            || map.links.values().collect::<BTreeSet<_>>().len() != map.links.len()
        {
            return Err(PartError::Invalid(
                "A saved mapping needs distinct endpoints for 1–256 symbol pins".into(),
            )
            .into());
        }
        let index = if let Some(i) = self.maps.iter().position(|m| *m == map) {
            i
        } else {
            self.maps.push(map.clone());
            self.maps.len() - 1
        };
        self.current.insert((map.symbol, map.part), index);
        if symbol_default {
            self.symbol_defaults.insert(map.symbol, index);
        }
        if part_default {
            self.part_defaults.insert(map.part, index);
        }
        Ok(())
    }
    /// Restore the explicitly selected profile for an already restored exact pair.
    /// # Errors
    /// The profile must already exist in retained history.
    pub fn select_pair(&mut self, map: &SymbolPartMapping) -> Result<(), ModelError> {
        let index = self.maps.iter().position(|m| m == map).ok_or_else(|| {
            ModelError::from(PartError::Invalid(
                "Selected map is absent from retained history".into(),
            ))
        })?;
        self.current.insert((map.symbol, map.part), index);
        Ok(())
    }
    /// Whether previous mapping history remains an unchanged prefix.
    pub fn retains(&self, previous: &Self) -> bool {
        self.maps.starts_with(&previous.maps)
    }
}
