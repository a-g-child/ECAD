//! Project-bundled immutable symbol bodies, complete device mappings and derived anchor ownership.
use super::Project;
use crate::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
impl Project {
    /// Iterate complete saved symbol revisions in exact identity order.
    pub fn symbol_revisions(&self) -> impl ExactSizeIterator<Item = &SymbolRevision> {
        self.symbol_revisions.values().map(AsRef::as_ref)
    }
    /// Resolve an exact symbol body; never consults a library recommendation.
    pub fn symbol_revision(&self, pin: SymbolRef) -> Option<&SymbolRevision> {
        self.symbol_revisions.get(&pin).map(AsRef::as_ref)
    }
    /// Iterate placed representations; these do not add electrical equipment.
    pub fn symbol_representations(&self) -> impl ExactSizeIterator<Item = &SymbolRepresentation> {
        self.symbols.values()
    }
    /// Resolve one placed representation.
    pub fn symbol_representation(
        &self,
        id: SymbolRepresentationId,
    ) -> Option<&SymbolRepresentation> {
        self.symbols.get(&id)
    }
    /// Resolve the representation owning a pin anchor, or None for a standalone legacy anchor.
    pub fn symbol_anchor_owner(&self, id: AnchorId) -> Option<SymbolRepresentationId> {
        self.symbol_anchor_owners.get(&id).copied()
    }
    /// Set the detailed connector represented by this single-contact drawing symbol.
    /// # Errors
    /// Missing targets and symbols with a different number of pins reject.
    pub fn assign_overview_device(
        &mut self,
        symbol: SymbolRepresentationId,
        device: Option<DeviceId>,
    ) -> Result<Option<DeviceId>, ModelError> {
        if let Some(id) = device
            && self.device(id).is_none()
        {
            return Err(ModelError::MissingDevice(id));
        }
        let s = self
            .symbols
            .get_mut(&symbol)
            .ok_or(SymbolError::MissingRepresentation(symbol))?;
        if s.pins.len() != 1 {
            return Err(ConnectorError("Choose an overview symbol with one contact".into()).into());
        }
        Ok(std::mem::replace(&mut s.overview_device, device))
    }
    /// Bundle a complete immutable body; equal publication is a no-op.
    /// # Errors
    /// Rejects a different body under an existing exact pin without mutation.
    pub fn insert_symbol_revision(
        &mut self,
        body: Arc<SymbolRevision>,
    ) -> Result<bool, ModelError> {
        if let Some(old) = self.symbol_revisions.get(&body.reference()) {
            if old != &body {
                return Err(SymbolError::RevisionConflict(body.reference()).into());
            }
            return Ok(false);
        }
        self.symbol_revisions.insert(body.reference(), body);
        Ok(true)
    }
    /// Remove an unused saved body, retaining its exact content for undo.
    /// # Errors
    /// Rejects absent or still-represented revisions.
    pub fn remove_symbol_revision(
        &mut self,
        pin: SymbolRef,
    ) -> Result<Arc<SymbolRevision>, ModelError> {
        if self.symbols.values().any(|r| r.symbol == pin)
            || self
                .part_reference_mappings
                .values()
                .any(|b| b.mapping.symbol == pin)
        {
            return Err(SymbolError::RevisionInUse(pin).into());
        }
        self.symbol_revisions
            .remove(&pin)
            .ok_or_else(|| SymbolError::MissingRevision(pin).into())
    }
    pub(super) fn projected_symbol_anchors(
        &self,
        value: &SymbolRepresentation,
        drawing: &DrawingDocument,
    ) -> Result<Vec<TerminalAnchor>, ModelError> {
        let invalid = || ModelError::from(SymbolError::InvalidMapping(value.id));
        if value
            .overview_device
            .is_some_and(|id| self.device(id).is_none() || value.pins.len() != 1)
        {
            return Err(invalid());
        }
        if let Some(binding) = self
            .part_reference_mapping(value.device)
            .filter(|b| b.mapping.symbol == value.symbol)
        {
            for (pin, target) in &value.pins {
                if binding
                    .mapping
                    .links
                    .get(pin)
                    .and_then(|id| binding.connections.get(id))
                    .and_then(|b| b.terminal)
                    != Some(target.terminal)
                {
                    return Err(invalid());
                }
            }
        }
        let body = self
            .symbol_revision(value.symbol)
            .ok_or(SymbolError::MissingRevision(value.symbol))?;
        let device = self
            .device(value.device)
            .ok_or(ModelError::MissingDevice(value.device))?;
        if body.connector_contacts().is_some()
            && (value.connector.is_none() || !value.pins.is_empty())
        {
            return Err(ConnectorError("A cable-connector symbol must refer to a real connector, with no individual pin anchors".into()).into());
        }
        if let Some(id) = value.connector {
            let group = device.connector(id).ok_or_else(invalid)?;
            if value
                .pins
                .values()
                .any(|t| !group.contacts.contains_key(&t.terminal))
            {
                return Err(invalid());
            }
        }
        if drawing.view(value.view).is_none() {
            return Err(DrawingError::MissingView(value.view).into());
        }
        drawing.check_appearance(&value.appearance, DrawingRole::Stroke)?;
        drawing.check_appearance(&value.text_appearance, DrawingRole::Text)?;
        if value.label_offset != DrawingPoint::default()
            && let PropertyValue::Length(height) = drawing
                .resolve_appearance(&value.text_appearance, value.view, PropertyId::TextHeight)?
                .value
        {
            value
                .origin
                .translated(DrawingPoint {
                    x: 0,
                    y: -2 * i64::from(height.micrometres()),
                })?
                .translated(value.label_offset)?;
        }
        if value.pins.len() != body.pins().len() {
            return Err(invalid());
        }
        for item in body.artwork() {
            for p in item.points() {
                value.project_point(p)?;
            }
        }
        for pin in body.pins() {
            value.local_point(body.pin_presentation(pin.id).label_offset)?;
            value.project_point(body.pin_presentation(pin.id).label_position(pin.position)?)?;
            value.project_point(body.pin_presentation(pin.id).end(pin.position)?)?;
        }
        let mut terminals = BTreeSet::new();
        let mut anchors = BTreeSet::new();
        let mut result = Vec::new();
        for (pin, mapping) in &value.pins {
            let pin = body.pin(*pin).ok_or_else(invalid)?;
            if self.terminal_owner(mapping.terminal) != Some(value.device)
                || !terminals.insert(mapping.terminal)
                || !anchors.insert(mapping.anchor)
            {
                return Err(invalid());
            }
            let user_offset = drawing
                .terminal_anchor(mapping.anchor)
                .map(|a| a.label_offset)
                .unwrap_or_default();
            value
                .project_point(body.pin_presentation(pin.id).label_position(pin.position)?)?
                .translated(user_offset)?;
            result.push(TerminalAnchor {
                label_offset: drawing
                    .terminal_anchor(mapping.anchor)
                    .map(|a| a.label_offset)
                    .unwrap_or_default(),
                id: mapping.anchor,
                terminal: mapping.terminal,
                view: value.view,
                position: value.project_point(pin.position)?,
            });
        }
        Ok(result)
    }
    /// Insert a complete representation and its fresh owned pin anchors atomically.
    /// Does not create or alter the device, its terminals or electrical connections.
    /// # Errors
    /// Rejects invalid mappings/appearance, overflow, missing references and used identities.
    pub fn insert_symbol_representation(
        &mut self,
        value: SymbolRepresentation,
    ) -> Result<(), ModelError> {
        if self.symbols.contains_key(&value.id) {
            return Err(SymbolError::DuplicateRepresentation(value.id).into());
        }
        let anchors = self.projected_symbol_anchors(&value, &self.drawing)?;
        for anchor in &anchors {
            if self.drawing.terminal_anchor(anchor.id).is_some() {
                return Err(RouteError::DuplicateAnchor(anchor.id).into());
            }
        }
        // All insert failure conditions (identity/view/terminal) were checked before mutation.
        for anchor in anchors {
            self.symbol_anchor_owners.insert(anchor.id, value.id);
            self.drawing
                .insert_terminal_anchor(anchor)
                .expect("preflighted fresh symbol anchor");
        }
        self.symbols.insert(value.id, value);
        Ok(())
    }
    /// Remove an unconnected representation and its anchors, preserving electrical equipment.
    /// # Errors
    /// Rejects missing representations or any touching route before removing anything.
    pub fn remove_symbol_representation(
        &mut self,
        id: SymbolRepresentationId,
    ) -> Result<SymbolRepresentation, ModelError> {
        let value = self
            .symbols
            .get(&id)
            .ok_or(SymbolError::MissingRepresentation(id))?;
        if self.symbol_cable_links().any(|l| l.a == id || l.b == id) {
            return Err(SymbolError::RepresentationInUse(id).into());
        }
        let ids: Vec<_> = value.pins.values().map(|m| m.anchor).collect();
        if !self
            .drawing
            .route_layout(ids.iter().copied())?
            .routes
            .is_empty()
        {
            return Err(SymbolError::RepresentationInUse(id).into());
        }
        for anchor in ids {
            self.drawing
                .remove_terminal_anchor(anchor)
                .expect("preflighted unused owned symbol anchor");
            self.symbol_anchor_owners.remove(&anchor);
        }
        Ok(self.symbols.remove(&id).expect("checked representation"))
    }
    /// Install decoded representation records over already loaded anchors, rebuilding ownership.
    /// Intended for loading/import into a project with no existing symbol representations.
    /// Unlike normal placement, every encoded anchor must already match its exact projection.
    /// # Errors
    /// Rejects pre-existing records, duplicates, missing/rebound anchors and invalid mappings atomically.
    pub fn install_symbol_representations(
        &mut self,
        values: Vec<SymbolRepresentation>,
    ) -> Result<(), ModelError> {
        if !self.symbols.is_empty() || !self.symbol_anchor_owners.is_empty() {
            return Err(SymbolError::LayoutMismatch.into());
        }
        let mut records = BTreeMap::new();
        let mut owners = BTreeMap::new();
        for value in values {
            for anchor in self.projected_symbol_anchors(&value, &self.drawing)? {
                if self.drawing.terminal_anchor(anchor.id) != Some(&anchor)
                    || owners.insert(anchor.id, value.id).is_some()
                {
                    return Err(SymbolError::InvalidMapping(value.id).into());
                }
            }
            let id = value.id;
            if records.insert(id, value).is_some() {
                return Err(SymbolError::DuplicateRepresentation(id).into());
            }
        }
        self.symbols = records;
        self.symbol_anchor_owners = owners;
        Ok(())
    }
    pub(super) fn require_standalone_anchors(
        &self,
        ids: impl IntoIterator<Item = AnchorId>,
    ) -> Result<(), ModelError> {
        for id in ids {
            if self.symbol_anchor_owners.contains_key(&id) {
                return Err(SymbolError::OwnedAnchor(id).into());
            }
        }
        Ok(())
    }
    pub(super) fn check_symbol_drawing(&self, drawing: &DrawingDocument) -> Result<(), ModelError> {
        for value in self.symbols.values() {
            for anchor in self.projected_symbol_anchors(value, drawing)? {
                if drawing.terminal_anchor(anchor.id) != Some(&anchor) {
                    return Err(SymbolError::InvalidMapping(value.id).into());
                }
            }
        }
        Ok(())
    }
    pub(super) fn validate_symbols(&self) -> Result<(), ModelError> {
        self.check_symbol_drawing(&self.drawing)?;
        let mut expected = BTreeMap::new();
        for value in self.symbols.values() {
            for mapping in value.pins.values() {
                if expected.insert(mapping.anchor, value.id).is_some() {
                    return Err(SymbolError::InvalidMapping(value.id).into());
                }
            }
        }
        if expected != self.symbol_anchor_owners {
            return Err(SymbolError::LayoutMismatch.into());
        }
        Ok(())
    }
}
