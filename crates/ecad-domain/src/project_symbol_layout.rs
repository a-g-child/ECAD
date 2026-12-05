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
        let cables = self
            .symbol_cable_links()
            .filter(|l| representations.iter().any(|s| s.id == l.a || s.id == l.b))
            .cloned()
            .collect();
        Ok(SymbolLayout {
            cables,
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
        for (id, position) in &anchors {
            self.check_anchor_caption_at(*id, *position)?;
        }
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
        let cables = self.moved_cable_paths(&replacements, &positions)?;
        self.drawing.move_terminal_anchors(positions)?;
        for value in replacements {
            self.symbols.insert(value.id, value);
        }
        for link in cables {
            self.symbol_cables.insert((link.view, link.cable), link);
        }
        Ok(old)
    }
    /// Reflect complete symbols and standalone anchors in one deduplicated routing pass.
    /// Source revisions, electrical bindings and ordered route endpoints remain unchanged.
    /// # Errors
    /// Rejects missing/owned standalone anchors, overflow and invalid routes before mutation.
    pub fn mirror_symbols_and_anchors(
        &mut self,
        symbols: BTreeSet<SymbolRepresentationId>,
        anchors: BTreeSet<AnchorId>,
        pivot: DrawingPoint,
        axis: MirrorAxis,
    ) -> Result<SymbolLayout, ModelError> {
        self.require_standalone_anchors(anchors.iter().copied())?;
        let mut old = self.symbol_layout(symbols)?;
        let selected = old
            .routes
            .anchors
            .iter()
            .map(|a| a.id)
            .chain(anchors)
            .collect::<BTreeSet<_>>();
        old.routes = self.drawing.route_layout(selected.iter().copied())?;
        let transform = DrawingTransform::Mirror { pivot, axis };
        for id in &selected {
            if self.symbol_anchor_owner(*id).is_none() {
                self.check_anchor_caption_at(
                    *id,
                    transform.point(
                        self.drawing
                            .terminal_anchor(*id)
                            .expect("validated anchor")
                            .position,
                    )?,
                )?;
            }
        }
        let mut replacements = Vec::new();
        for value in &old.representations {
            let mut next = value.clone();
            next.origin = transform.point(next.origin)?;
            next.mirrored[match axis {
                MirrorAxis::Vertical => 0,
                MirrorAxis::Horizontal => 1,
            }] ^= true;
            self.projected_symbol_anchors(&next, &self.drawing)?;
            replacements.push(next);
        }
        let attachments = replacements
            .iter()
            .filter_map(|s| {
                self.cable_attachment_position(s.id)
                    .map(|pos| transform.point(pos).map(|p| (s.id, p)))
            })
            .collect::<Result<_, _>>()?;
        let cables = self.changed_cable_paths(&attachments, Some(transform))?;
        self.drawing
            .transform_terminal_anchors(selected, transform)?;
        for value in replacements {
            self.symbols.insert(value.id, value);
        }
        for link in cables {
            self.symbol_cables.insert((link.view, link.cable), link);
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
            current.mirrored = value.mirrored;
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
        if old.cables.len() != layout.cables.len() {
            return Err(SymbolError::LayoutMismatch.into());
        }
        let mut candidate = self.clone();
        candidate.drawing.restore_route_layout(layout.routes)?;
        for value in layout.representations {
            candidate.symbols.insert(value.id, value);
        }
        let mut seen = std::collections::BTreeSet::new();
        for value in layout.cables {
            let mut current = old
                .cables
                .iter()
                .find(|l| l.view == value.view && l.cable == value.cable)
                .ok_or(SymbolError::LayoutMismatch)?
                .clone();
            current.points = value.points.clone();
            if current != value || !seen.insert((value.view, value.cable)) {
                return Err(SymbolError::LayoutMismatch.into());
            }
            candidate.set_symbol_cable_link(value.view, value.cable, Some(value))?;
        }
        candidate.validate()?;
        *self = candidate;
        Ok(old)
    }
}
