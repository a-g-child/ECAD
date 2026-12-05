//! Typed view-local cable appearance, using the normal property inheritance and history contract.
use crate::*;
impl Project {
    /// Resolve physical cable selection to its exact drawing property owner when represented in this view.
    pub fn drawing_property_target(&self, target: ObjectRef, view: Option<ViewId>) -> ObjectRef {
        if let (ObjectRef::Cable(cable), Some(view)) = (target, view)
            && self.symbol_cable_link(view, cable).is_some()
        {
            ObjectRef::CablePath { view, cable }
        } else {
            target
        }
    }
    pub(super) fn cable_path_property(
        &self,
        view: ViewId,
        cable: CableId,
        property: PropertyId,
    ) -> Result<PropertyObservation, ModelError> {
        let target = ObjectRef::CablePath { view, cable };
        let link = self
            .symbol_cable_link(view, cable)
            .ok_or_else(|| ConnectorError("Choose a cable drawn on this sheet".into()))?;
        if !property.applies_to(target) {
            return Err(PropertyError::NotApplicable { target, property }.into());
        }
        if property.is_inheritable() {
            return self
                .drawing()
                .resolve_appearance(&link.appearance, view, property);
        }
        let value = match property {
            PropertyId::DrawingView => PropertyValue::Object(ObjectRef::View(view)),
            PropertyId::DrawingVertices => PropertyValue::Points(self.symbol_cable_points(link)?),
            PropertyId::RouteMode => PropertyValue::RouteMode(
                if self
                    .symbol_cable_points(link)?
                    .windows(2)
                    .all(|p| p[0].x == p[1].x || p[0].y == p[1].y)
                {
                    RouteMode::Orthogonal
                } else {
                    RouteMode::Free
                },
            ),
            PropertyId::DrawingStyle => PropertyValue::Style(link.appearance.style),
            _ => return self.property(ObjectRef::Cable(cable), property),
        };
        Ok(PropertyObservation {
            value,
            access: if property == PropertyId::DrawingView || property == PropertyId::RouteMode {
                PropertyAccess::ReadOnly(PropertyRestriction::StructuralOperation)
            } else {
                PropertyAccess::Editable
            },
            origin: None,
        })
    }
    pub(super) fn cable_path_override(
        &self,
        view: ViewId,
        cable: CableId,
        property: PropertyId,
    ) -> Option<PropertyValue> {
        crate::drawing_document::properties::patch_value(
            &self.symbol_cable_link(view, cable)?.appearance.overrides,
            property,
        )
    }
    pub(super) fn set_cable_path_override(
        &mut self,
        view: ViewId,
        cable: CableId,
        property: PropertyId,
        value: Option<PropertyValue>,
    ) -> Result<(), ModelError> {
        self.cable_path_property(view, cable, property)?;
        let mut link = self
            .symbol_cable_link(view, cable)
            .expect("validated depiction")
            .clone();
        crate::drawing_document::properties::set_patch(
            &mut link.appearance.overrides,
            property,
            value,
        )?;
        self.set_symbol_cable_link(view, cable, Some(link))?;
        Ok(())
    }
    pub(super) fn set_cable_path_property(
        &mut self,
        view: ViewId,
        cable: CableId,
        property: PropertyId,
        value: PropertyValue,
    ) -> Result<PropertyValue, ModelError> {
        let old = self.cable_path_property(view, cable, property)?;
        if property.is_inheritable() {
            self.set_cable_path_override(view, cable, property, Some(value))?;
            return Ok(old.value);
        }
        let mut link = self
            .symbol_cable_link(view, cable)
            .expect("validated depiction")
            .clone();
        match (property, value) {
            (PropertyId::DrawingStyle, PropertyValue::Style(style)) => {
                link.appearance.style = style
            }
            (PropertyId::DrawingVertices, PropertyValue::Points(points)) => link.points = points,
            (PropertyId::DrawingView | PropertyId::RouteMode, _) => {
                return Err(PropertyError::ReadOnly {
                    target: ObjectRef::CablePath { view, cable },
                    property,
                    reason: PropertyRestriction::StructuralOperation,
                }
                .into());
            }
            (PropertyId::DrawingStyle | PropertyId::DrawingVertices, _) => {
                return Err(PropertyError::WrongType {
                    property,
                    expected: property.descriptor().value_kind,
                }
                .into());
            }
            (_, value) => return self.set_property(ObjectRef::Cable(cable), property, value),
        }
        self.set_symbol_cable_link(view, cable, Some(link))?;
        Ok(old.value)
    }
}
