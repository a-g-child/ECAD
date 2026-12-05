//! Explicit body revision changes preserve real terminals, owned anchors and exact route history.
use super::Project;
use crate::*;
use std::collections::{BTreeMap, BTreeSet};
impl Project {
    /// Adopt one bundled revision for selected representations using complete explicit pin maps.
    /// Anchor identities follow their real terminals, including when a pin identity is replaced.
    /// Electrical devices, terminals and conductors are never created, removed or rebound.
    /// # Errors
    /// Rejects mixed lineages, incomplete/foreign mappings, overflow and unroutable geometry atomically.
    pub fn adopt_symbol_revisions(
        &mut self,
        target: SymbolRef,
        mappings: BTreeMap<SymbolRepresentationId, BTreeMap<SymbolPinId, TerminalId>>,
    ) -> Result<SymbolLayout, ModelError> {
        if mappings.is_empty() {
            return Err(SymbolError::LayoutMismatch.into());
        }
        let old = self.symbol_layout(mappings.keys().copied())?;
        let mut replacements = vec![];
        let mut positions = BTreeMap::new();
        for previous in &old.representations {
            if previous.symbol.definition != target.definition {
                return Err(SymbolError::RevisionLineage.into());
            }
            let anchors = previous
                .pins
                .values()
                .map(|m| (m.terminal, m.anchor))
                .collect::<BTreeMap<_, _>>();
            let mut next = previous.clone();
            next.symbol = target;
            next.pins = mappings[&previous.id]
                .iter()
                .map(|(pin, terminal)| {
                    Ok((
                        *pin,
                        SymbolTerminal {
                            terminal: *terminal,
                            anchor: *anchors
                                .get(terminal)
                                .ok_or(SymbolError::InvalidMapping(previous.id))?,
                        },
                    ))
                })
                .collect::<Result<_, ModelError>>()?;
            for anchor in self.projected_symbol_anchors(&next, &self.drawing)? {
                positions.insert(anchor.id, anchor.position);
            }
            replacements.push(next);
        }
        // The drawing operation preflights the whole affected route union before writing.
        let cables = self.moved_cable_paths(&replacements, &positions)?;
        self.drawing.move_terminal_anchors(positions)?;
        for link in cables {
            self.symbol_cables.insert((link.view, link.cable), link);
        }

        for value in replacements {
            self.symbols.insert(value.id, value);
        }
        Ok(old)
    }
    /// Restore exact adopted body references, pin maps, anchor coordinates and route vertices.
    /// # Errors
    /// Rejects changes to occurrences, electrical bindings, styles, origin or affected route sets.
    pub fn restore_symbol_revision_layout(
        &mut self,
        layout: SymbolLayout,
    ) -> Result<SymbolLayout, ModelError> {
        let old = self.symbol_layout(layout.representations.iter().map(|r| r.id))?;
        if old.cables.len() != layout.cables.len()
            || old.representations.len() != layout.representations.len()
        {
            return Err(SymbolError::LayoutMismatch.into());
        }
        let mut seen = BTreeSet::new();
        let mut projected = BTreeMap::new();
        for value in &layout.representations {
            if !seen.insert(value.id) {
                return Err(SymbolError::LayoutMismatch.into());
            }
            let current = &self.symbols[&value.id];
            let terminals = |r: &SymbolRepresentation| {
                r.pins
                    .values()
                    .map(|p| (p.terminal, p.anchor))
                    .collect::<BTreeMap<_, _>>()
            };
            let mut checked = current.clone();
            checked.symbol = value.symbol;
            checked.pins = value.pins.clone();
            if &checked != value
                || current.symbol.definition != value.symbol.definition
                || terminals(current) != terminals(value)
            {
                return Err(SymbolError::LayoutMismatch.into());
            }
            for anchor in self.projected_symbol_anchors(value, &self.drawing)? {
                projected.insert(anchor.id, anchor);
            }
        }
        if projected.len() != layout.routes.anchors.len()
            || layout
                .routes
                .anchors
                .iter()
                .any(|a| projected.get(&a.id) != Some(a))
        {
            return Err(SymbolError::LayoutMismatch.into());
        }
        let mut candidate = self.clone();
        candidate.drawing.restore_route_layout(layout.routes)?;
        for value in layout.representations {
            candidate.symbols.insert(value.id, value);
        }
        for (old, link) in old.cables.iter().zip(layout.cables) {
            let mut expected = old.clone();
            expected.points = link.points.clone();
            if expected != link {
                return Err(SymbolError::LayoutMismatch.into());
            }
            candidate.set_symbol_cable_link(link.view, link.cable, Some(link))?;
        }
        candidate.validate()?;
        *self = candidate;
        Ok(old)
    }
}
