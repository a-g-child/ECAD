//! Immutable project profile bodies, total real-terminal mappings and validated presentation edits.
use super::Project;
use crate::*;
use std::sync::Arc;
impl Project {
    /// Bundled immutable profiles in exact reference order.
    pub fn connector_profiles(&self) -> impl ExactSizeIterator<Item = &Arc<ConnectorProfile>> {
        self.drawing.connector_profiles.values()
    }
    /// Find an exact bundled profile.
    pub fn connector_profile(&self, r: ConnectorProfileRef) -> Option<&Arc<ConnectorProfile>> {
        self.drawing.connector_profiles.get(&r)
    }
    /// All placed live labels in stable identity order.
    pub fn connection_labels(&self) -> impl ExactSizeIterator<Item = &ConnectionLabel> {
        self.drawing.connection_labels.values()
    }
    /// Inspect one representation.
    pub fn connection_label(&self, id: ConnectionLabelId) -> Option<&ConnectionLabel> {
        self.drawing.connection_labels.get(&id)
    }
    /// Bundle a validated immutable profile; equal existing content is a no-op.
    /// # Errors
    /// A different body at the same reference rejects.
    pub fn insert_connector_profile(
        &mut self,
        p: Arc<ConnectorProfile>,
    ) -> Result<bool, ModelError> {
        if let Some(old) = self.connector_profile(p.reference()) {
            if old == &p {
                return Ok(false);
            }
            return Err(ConnectionLabelError::ProfileConflict(p.reference()).into());
        }
        self.drawing.connector_profiles.insert(p.reference(), p);
        Ok(true)
    }
    /// Remove only an unused bundled body, retaining it for exact undo.
    /// # Errors
    /// Missing bodies and placed uses reject.
    pub fn remove_connector_profile(
        &mut self,
        r: ConnectorProfileRef,
    ) -> Result<Arc<ConnectorProfile>, ModelError> {
        if self.connection_labels().any(|l| l.profile == r) {
            return Err(ConnectionLabelError::ProfileInUse(r).into());
        }
        self.drawing
            .connector_profiles
            .remove(&r)
            .ok_or(ConnectionLabelError::MissingProfile(r).into())
    }
    /// Insert/replace one complete live representation without changing equipment or wiring.
    /// # Errors
    /// Missing/wrong-role sheet, invalid mapping/face/style or geometry overflow reject atomically.
    pub fn upsert_connection_label(
        &mut self,
        label: ConnectionLabel,
    ) -> Result<Option<ConnectionLabel>, ModelError> {
        self.check_connection_label(&label)?;
        Ok(self.drawing.connection_labels.insert(label.id, label))
    }
    /// Remove only the representation, leaving its electrical device intact.
    /// # Errors
    /// Missing identity rejects without mutation.
    pub fn remove_connection_label(
        &mut self,
        id: ConnectionLabelId,
    ) -> Result<ConnectionLabel, ModelError> {
        self.drawing
            .connection_labels
            .remove(&id)
            .ok_or(ConnectionLabelError::MissingLabel(id).into())
    }
    pub(super) fn validate_connection_labels(&self) -> Result<(), ModelError> {
        for label in self.connection_labels() {
            self.check_connection_label(label)?;
        }
        Ok(())
    }
    fn check_connection_label(&self, label: &ConnectionLabel) -> Result<(), ModelError> {
        let invalid = |s: &str| ModelError::from(ConnectionLabelError::Invalid(s.into()));
        let sheet = self
            .sheet(label.sheet)
            .ok_or(SheetError::Missing(label.sheet))?;
        let view = sheet
            .placement
            .as_ref()
            .filter(|_| sheet.kind == SheetKind::Schematic)
            .ok_or_else(|| {
                invalid("Connection labels require a schematic sheet with a placed view")
            })?
            .view;
        let profile = self
            .connector_profile(label.profile)
            .ok_or(ConnectionLabelError::MissingProfile(label.profile))?
            .content();
        self.device(label.device)
            .ok_or(ModelError::MissingDevice(label.device))?;
        if label.mapping.len() != profile.contacts.len()
            || profile
                .contacts
                .iter()
                .any(|c| !label.mapping.contains_key(&c.id))
        {
            return Err(invalid(
                "Map every exact profile contact, explicitly leaving unused contacts unmapped",
            ));
        }
        let mut used = std::collections::BTreeSet::new();
        for terminal in label.mapping.values().flatten() {
            if self.terminal_owner(*terminal) != Some(label.device) || !used.insert(*terminal) {
                return Err(invalid(
                    "Mapped terminals must be distinct real terminals of this exact device occurrence",
                ));
            }
        }
        if label.scale_percent < 10 || label.scale_percent > 1000 || label.quarter_turns > 3 {
            return Err(invalid("Use 10–1000 percent scale and 0–3 quarter turns"));
        }
        self.drawing
            .check_appearance(&label.appearance, DrawingRole::Stroke)?;
        self.drawing
            .check_appearance(&label.text_appearance, DrawingRole::Text)?;
        let alternate = match label.face {
            ConnectionLabelFace::Reference => None,
            ConnectionLabelFace::Opposite => {
                Some(profile.opposite.as_ref().ok_or_else(|| {
                    invalid("This profile has no explicitly defined opposite face")
                })?)
            }
        };
        let outlines = alternate.map(|f| &f.outlines).unwrap_or(&profile.outlines);
        for c in &profile.contacts {
            let p = alternate.map(|f| f.positions[&c.id]).unwrap_or(c.position);
            let r = i64::from(c.radius.micrometres());
            for dx in [-r, r] {
                for dy in [-r, r] {
                    connection_label_point(
                        label,
                        DrawingPoint {
                            x: p.x
                                .checked_add(dx)
                                .ok_or_else(|| invalid("Contact geometry overflow"))?,
                            y: p.y
                                .checked_add(dy)
                                .ok_or_else(|| invalid("Contact geometry overflow"))?,
                        },
                    )?;
                }
            }
        }
        for p in outlines.iter().flatten() {
            connection_label_point(label, *p)?;
        }
        self.drawing
            .resolve_appearance(&label.text_appearance, view, PropertyId::TextHeight)?;
        Ok(())
    }
    /// Resolve normal object/view/named-style/project precedence for this label's text or stroke.
    /// # Errors
    /// Missing labels or invalid/missing appearance references reject.
    pub fn connection_label_property(
        &self,
        id: ConnectionLabelId,
        property: PropertyId,
        text: bool,
    ) -> Result<PropertyObservation, ModelError> {
        let l = self
            .connection_label(id)
            .ok_or(ConnectionLabelError::MissingLabel(id))?;
        let view = self
            .sheet(l.sheet)
            .and_then(|s| s.placement.as_ref())
            .ok_or(SheetError::Missing(l.sheet))?
            .view;
        self.drawing.resolve_appearance(
            if text {
                &l.text_appearance
            } else {
                &l.appearance
            },
            view,
            property,
        )
    }
}
