//! Owner-relative live caption layout; moving text never moves pins, symbols or conductors.
use crate::*;
impl Project {
    pub(super) fn validate_object_label_offsets(&self) -> Result<(), ModelError> {
        let owners = self
            .symbol_representations()
            .map(|r| ObjectLabelOwner::Symbol(r.id))
            .chain(
                self.drawing()
                    .terminal_anchors()
                    .map(|a| ObjectLabelOwner::Anchor(a.id)),
            )
            .chain(self.symbol_cable_links().map(|l| ObjectLabelOwner::Cable {
                view: l.view,
                cable: l.cable,
            }));
        for owner in owners {
            if self.object_label_offset(owner)? != DrawingPoint::default() {
                self.object_label_position(owner)?;
            }
        }
        Ok(())
    }

    /// Enumerate visible live captions without inventing persisted label identities.
    pub fn object_label_owners(&self) -> impl Iterator<Item = ObjectLabelOwner> + '_ {
        self.symbol_representations()
            .map(|r| ObjectLabelOwner::Symbol(r.id))
            .chain(
                self.drawing()
                    .terminal_anchors()
                    .filter(|a| {
                        self.symbol_anchor_owner(a.id).is_some()
                            || self
                                .terminal_owner(a.terminal)
                                .and_then(|id| self.device(id))
                                .is_some_and(|d| d.kind() != DeviceKind::Junction)
                    })
                    .map(|a| ObjectLabelOwner::Anchor(a.id)),
            )
            .chain(self.symbol_cable_links().map(|l| ObjectLabelOwner::Cable {
                view: l.view,
                cable: l.cable,
            }))
    }
    /// Whether a selected owner already carries this caption, avoiding double group movement.
    pub fn object_label_carried(
        &self,
        owner: ObjectLabelOwner,
        selection: &std::collections::BTreeSet<ObjectRef>,
    ) -> bool {
        if selection.contains(&owner.target()) {
            return true;
        }
        match owner {
            ObjectLabelOwner::Symbol(_) => false,
            ObjectLabelOwner::Anchor(id) => self
                .symbol_anchor_owner(id)
                .is_some_and(|id| selection.contains(&ObjectRef::Symbol(id))),
            ObjectLabelOwner::Cable { view, cable } => {
                self.symbol_cable_link(view, cable).is_some_and(|l| {
                    selection.contains(&ObjectRef::Symbol(l.a))
                        && selection.contains(&ObjectRef::Symbol(l.b))
                })
            }
        }
    }
    pub(super) fn object_label_property(
        &self,
        owner: ObjectLabelOwner,
        property: PropertyId,
    ) -> Result<PropertyObservation, ModelError> {
        let target = ObjectRef::ObjectLabel(owner);
        let (view, _) = self.object_label_base(owner)?;
        let value = match property {
            PropertyId::Identity => PropertyValue::Object(target),
            PropertyId::DrawingPosition => PropertyValue::Point(self.object_label_position(owner)?),
            PropertyId::DrawingView => PropertyValue::Object(ObjectRef::View(view)),
            PropertyId::DrawingText => PropertyValue::Text(self.object_label_text(owner)?),
            _ => return Err(PropertyError::NotApplicable { target, property }.into()),
        };
        Ok(PropertyObservation {
            value,
            access: if property == PropertyId::DrawingPosition {
                PropertyAccess::Editable
            } else {
                PropertyAccess::ReadOnly(PropertyRestriction::StructuralOperation)
            },
            origin: None,
        })
    }
    /// Live caption text derived from existing equipment, terminal or cable fields.
    /// # Errors
    /// Rejects unavailable representation owners.
    pub fn object_label_text(&self, owner: ObjectLabelOwner) -> Result<String, ModelError> {
        Ok(match owner {
            ObjectLabelOwner::Symbol(id) => {
                let r = self
                    .symbol_representation(id)
                    .ok_or(SymbolError::MissingRepresentation(id))?;
                if let Some(detail) = r.overview_device {
                    return Ok(self
                        .device(detail)
                        .ok_or(ModelError::MissingDevice(detail))?
                        .designation()
                        .into());
                }
                let d = self.device(r.device).expect("validated device");
                match r
                    .connector
                    .and_then(|id| d.connector(id))
                    .filter(|c| !c.standalone)
                {
                    Some(c) => format!("{}.{}", d.designation(), c.name),
                    None => d.designation().into(),
                }
            }
            ObjectLabelOwner::Anchor(id) => {
                let a = self
                    .drawing()
                    .terminal_anchor(id)
                    .ok_or(RouteError::MissingAnchor(id))?;
                let d = self
                    .device(self.terminal_owner(a.terminal).expect("real terminal"))
                    .expect("real device");
                let t = d
                    .terminals()
                    .find(|t| t.id() == a.terminal)
                    .expect("real terminal");
                if self.symbol_anchor_owner(id).is_some() {
                    t.number().into()
                } else {
                    format!("{} : {}", d.designation(), t.number())
                }
            }
            ObjectLabelOwner::Cable { cable, view } => self
                .symbol_cable_link(view, cable)
                .and_then(|link| self.cable(link.cable))
                .ok_or_else(|| ConnectorError("Choose a cable drawn on this sheet".into()))?
                .designation()
                .to_owned(),
        })
    }
    pub(super) fn check_anchor_caption_at(
        &self,
        id: AnchorId,
        position: DrawingPoint,
    ) -> Result<(), ModelError> {
        let a = self
            .drawing()
            .terminal_anchor(id)
            .ok_or(RouteError::MissingAnchor(id))?;
        if a.label_offset == DrawingPoint::default() {
            return Ok(());
        }
        let base = self.object_label_base(ObjectLabelOwner::Anchor(id))?.1;
        let dx = i128::from(base.x) - i128::from(a.position.x) + i128::from(a.label_offset.x);
        let dy = i128::from(base.y) - i128::from(a.position.y) + i128::from(a.label_offset.y);
        i64::try_from(i128::from(position.x) + dx).map_err(|_| DrawingError::CoordinateOverflow)?;
        i64::try_from(i128::from(position.y) + dy).map_err(|_| DrawingError::CoordinateOverflow)?;
        Ok(())
    }
    /// Resolve the exact view and default text anchor for an existing live caption.
    /// # Errors
    /// Rejects missing owners, invalid bodies and coordinate overflow.
    pub fn object_label_base(
        &self,
        owner: ObjectLabelOwner,
    ) -> Result<(ViewId, DrawingPoint), ModelError> {
        Ok(match owner {
            ObjectLabelOwner::Symbol(id) => {
                let r = self
                    .symbol_representation(id)
                    .ok_or(SymbolError::MissingRepresentation(id))?;
                let height = match self
                    .property(ObjectRef::Symbol(id), PropertyId::TextHeight)?
                    .value
                {
                    PropertyValue::Length(v) => i64::from(v.micrometres()),
                    _ => unreachable!("typed height"),
                };
                (
                    r.view,
                    r.origin.translated(DrawingPoint {
                        x: 0,
                        y: -2 * height,
                    })?,
                )
            }
            ObjectLabelOwner::Anchor(id) => {
                let a = self
                    .drawing()
                    .terminal_anchor(id)
                    .ok_or(RouteError::MissingAnchor(id))?;
                let offset = if let Some(owner) = self.symbol_anchor_owner(id) {
                    let r = self.symbol_representation(owner).expect("indexed owner");
                    let pin = r
                        .pins
                        .iter()
                        .find(|(_, m)| m.anchor == id)
                        .expect("owned pin")
                        .0;
                    r.local_point(
                        self.symbol_revision(r.symbol)
                            .expect("bundled body")
                            .pin_presentation(*pin)
                            .label_offset,
                    )?
                } else {
                    DrawingPoint { x: 0, y: 6000 }
                };
                (a.view, a.position.translated(offset)?)
            }
            ObjectLabelOwner::Cable { view, cable } => {
                let l = self
                    .symbol_cable_link(view, cable)
                    .ok_or_else(|| ConnectorError("Choose a cable drawn on this sheet".into()))?;
                let a = self
                    .cable_attachment_position(l.a)
                    .expect("validated attachment");
                let b = self
                    .cable_attachment_position(l.b)
                    .expect("validated attachment");
                (view, crate::object_label::cable_anchor([a, b])?)
            }
        })
    }
    /// Read the exact user offset relative to the owner's default text anchor.
    /// # Errors
    /// Rejects unavailable caption owners.
    pub fn object_label_offset(&self, owner: ObjectLabelOwner) -> Result<DrawingPoint, ModelError> {
        Ok(match owner {
            ObjectLabelOwner::Symbol(id) => {
                self.symbols
                    .get(&id)
                    .ok_or(SymbolError::MissingRepresentation(id))?
                    .label_offset
            }
            ObjectLabelOwner::Anchor(id) => {
                self.drawing()
                    .terminal_anchor(id)
                    .ok_or(RouteError::MissingAnchor(id))?
                    .label_offset
            }
            ObjectLabelOwner::Cable { view, cable } => {
                self.symbol_cable_link(view, cable)
                    .ok_or_else(|| ConnectorError("Choose a cable drawn on this sheet".into()))?
                    .label_offset
            }
        })
    }
    /// Exact displayed text anchor, retaining the live owner's identity.
    /// # Errors
    /// Rejects missing owners and overflowing derived positions.
    pub fn object_label_position(
        &self,
        owner: ObjectLabelOwner,
    ) -> Result<DrawingPoint, ModelError> {
        Ok(self
            .object_label_base(owner)?
            .1
            .translated(self.object_label_offset(owner)?)?)
    }
    /// Replace only the user caption offset, returning its exact old value for undo.
    /// # Errors
    /// Missing owners and overflow reject before any document field changes.
    pub fn set_object_label_offset(
        &mut self,
        owner: ObjectLabelOwner,
        offset: DrawingPoint,
    ) -> Result<DrawingPoint, ModelError> {
        self.object_label_base(owner)?.1.translated(offset)?;
        let old = self.object_label_offset(owner)?;
        match owner {
            ObjectLabelOwner::Symbol(id) => {
                self.symbols.get_mut(&id).expect("validated").label_offset = offset
            }
            ObjectLabelOwner::Anchor(id) => self.drawing.set_anchor_label_offset(id, offset)?,
            ObjectLabelOwner::Cable { view, cable } => {
                self.symbol_cables
                    .get_mut(&(view, cable))
                    .expect("validated")
                    .label_offset = offset
            }
        };
        Ok(old)
    }
    /// Move a live caption to an exact document-space position without changing its owner.
    /// # Errors
    /// Missing owners and offset overflow reject atomically.
    pub fn set_object_label_position(
        &mut self,
        owner: ObjectLabelOwner,
        position: DrawingPoint,
    ) -> Result<(), ModelError> {
        let base = self.object_label_base(owner)?.1;
        let offset = DrawingPoint {
            x: position
                .x
                .checked_sub(base.x)
                .ok_or(DrawingError::CoordinateOverflow)?,
            y: position
                .y
                .checked_sub(base.y)
                .ok_or(DrawingError::CoordinateOverflow)?,
        };
        self.set_object_label_offset(owner, offset)?;
        Ok(())
    }
}
