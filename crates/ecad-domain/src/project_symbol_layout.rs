//! Exact group translation/restoration for symbols and the union of their pin routes.
use super::Project;
use crate::*;
use std::collections::{BTreeMap, BTreeSet};
impl Project {
    /// Capture affected representations, owned anchors and deduplicated touching routes.
    /// # Errors
    /// Rejects unknown representations before returning a partial snapshot.
    pub fn symbol_layout(
        &self,
        ids: impl IntoIterator<Item = SymbolRepresentationId>,
    ) -> Result<SymbolLayout, ModelError> {
        let representations = ids
            .into_iter()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|id| {
                self.symbols
                    .get(&id)
                    .cloned()
                    .ok_or_else(|| SymbolError::MissingRepresentation(id).into())
            })
            .collect::<Result<Vec<_>, ModelError>>()?;
        let routes = self.drawing.route_layout(
            representations
                .iter()
                .flat_map(|r| r.pins.values().map(|m| m.anchor)),
        )?;
        Ok(SymbolLayout {
            representations,
            routes,
        })
    }
    /// Translate a group of complete representations, moving each shared route only once.
    /// Returns exact old local state for undo; never changes electrical topology.
    /// # Errors
    /// Rejects missing representations, body/pin overflow and invalid connected route geometry atomically.
    pub fn move_symbol_representations(
        &mut self,
        origins: BTreeMap<SymbolRepresentationId, DrawingPoint>,
    ) -> Result<SymbolLayout, ModelError> {
        self.move_symbols_and_anchors(origins, BTreeMap::new())
    }
    /// Move symbols and standalone anchors together, adjusting each touching route once.
    /// # Errors
    /// Rejects owned anchors supplied independently and invalid/overflowing geometry.
    pub fn move_symbols_and_anchors(
        &mut self,
        origins: BTreeMap<SymbolRepresentationId, DrawingPoint>,
        anchors: BTreeMap<AnchorId, DrawingPoint>,
    ) -> Result<SymbolLayout, ModelError> {
        self.require_standalone_anchors(anchors.keys().copied())?;
        let mut old = self.symbol_layout(origins.keys().copied())?;
        old.routes = self.drawing.route_layout(
            old.routes
                .anchors
                .iter()
                .map(|a| a.id)
                .chain(anchors.keys().copied()),
        )?;
        let mut replacements = Vec::new();
        let mut positions = anchors;
        for value in &old.representations {
            let mut next = value.clone();
            next.origin = origins[&value.id];
            for anchor in self.projected_symbol_anchors(&next, &self.drawing)? {
                positions.insert(anchor.id, anchor.position);
            }
            replacements.push(next);
        }
        self.drawing.move_terminal_anchors(positions)?;
        for value in replacements {
            self.symbols.insert(value.id, value);
        }
        Ok(old)
    }
    /// Restore an exact symbol/group layout, retaining pin, device, view and style ownership.
    /// Reverse translation is not used: the original route vertices are restored exactly.
    /// # Errors
    /// Rejects changed structural fields, incomplete/duplicate anchors or altered affected sets atomically.
    pub fn restore_symbol_layout(
        &mut self,
        layout: SymbolLayout,
    ) -> Result<SymbolLayout, ModelError> {
        let mut old = self.symbol_layout(layout.representations.iter().map(|r| r.id))?;
        let standalone = layout
            .routes
            .anchors
            .iter()
            .filter(|a| self.symbol_anchor_owner(a.id).is_none())
            .map(|a| a.id)
            .collect::<Vec<_>>();
        self.require_standalone_anchors(standalone.iter().copied())?;
        old.routes = self.drawing.route_layout(
            old.routes
                .anchors
                .iter()
                .map(|a| a.id)
                .chain(standalone.iter().copied()),
        )?;
        if old.representations.len() != layout.representations.len() {
            return Err(SymbolError::LayoutMismatch.into());
        }
        let mut ids = BTreeSet::new();
        let mut projected = BTreeMap::new();
        for value in &layout.representations {
            if !ids.insert(value.id) {
                return Err(SymbolError::LayoutMismatch.into());
            }
            let mut current = self.symbols[&value.id].clone();
            current.origin = value.origin;
            if &current != value {
                return Err(SymbolError::LayoutMismatch.into());
            }
            for anchor in self.projected_symbol_anchors(value, &self.drawing)? {
                projected.insert(anchor.id, anchor);
            }
        }
        for id in standalone {
            let mut anchor = self
                .drawing
                .terminal_anchor(id)
                .ok_or(RouteError::MissingAnchor(id))?
                .clone();
            anchor.position = layout
                .routes
                .anchors
                .iter()
                .find(|a| a.id == id)
                .expect("collected anchor")
                .position;
            projected.insert(id, anchor);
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
        // The drawing restoration checks the complete anchor/route set and immutable bindings.
        self.drawing.restore_route_layout(layout.routes)?;
        for value in layout.representations {
            self.symbols.insert(value.id, value);
        }
        Ok(old)
    }
}
