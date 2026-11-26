//! Registry-backed live device labels and independent representation appearance.
use super::Project;
use crate::*;
fn text(property: PropertyId) -> bool {
    matches!(
        property,
        PropertyId::SymbolTextColour
            | PropertyId::FontFamily
            | PropertyId::TextHeight
            | PropertyId::TextBold
            | PropertyId::TextItalic
            | PropertyId::TextHorizontal
            | PropertyId::TextVertical
    )
}
fn field(property: PropertyId) -> PropertyId {
    if property == PropertyId::SymbolTextColour {
        PropertyId::DrawingColour
    } else {
        property
    }
}
impl Project {
    pub(super) fn symbol_property(
        &self,
        id: SymbolRepresentationId,
        property: PropertyId,
    ) -> Result<PropertyObservation, ModelError> {
        let target = ObjectRef::Symbol(id);
        if !property.applies_to(target) {
            return Err(PropertyError::NotApplicable { target, property }.into());
        }
        let item = self
            .symbols
            .get(&id)
            .ok_or(SymbolError::MissingRepresentation(id))?;
        if property == PropertyId::Designation {
            return self.property(ObjectRef::Device(item.device), property);
        }
        if property.is_inheritable() {
            return self.drawing.resolve_appearance(
                if text(property) {
                    &item.text_appearance
                } else {
                    &item.appearance
                },
                item.view,
                field(property),
            );
        }
        let (value, access) = match property {
            PropertyId::Identity => (
                PropertyValue::Object(target),
                PropertyAccess::ReadOnly(PropertyRestriction::Identity),
            ),
            PropertyId::DrawingView => (
                PropertyValue::Object(ObjectRef::View(item.view)),
                PropertyAccess::ReadOnly(PropertyRestriction::StructuralOperation),
            ),
            // Position uses the dedicated layout command, retaining all connected route vertices.
            PropertyId::DrawingPosition => (
                PropertyValue::Point(item.origin),
                PropertyAccess::ReadOnly(PropertyRestriction::StructuralOperation),
            ),
            _ => return Err(PropertyError::NotApplicable { target, property }.into()),
        };
        Ok(PropertyObservation {
            value,
            access,
            origin: None,
        })
    }
    pub(super) fn symbol_override(
        &self,
        id: SymbolRepresentationId,
        property: PropertyId,
    ) -> Option<PropertyValue> {
        let item = self.symbols.get(&id)?;
        crate::drawing_document::properties::patch_value(
            &if text(property) {
                &item.text_appearance
            } else {
                &item.appearance
            }
            .overrides,
            field(property),
        )
    }
    pub(super) fn set_symbol_override(
        &mut self,
        id: SymbolRepresentationId,
        property: PropertyId,
        value: Option<PropertyValue>,
    ) -> Result<(), ModelError> {
        self.symbol_property(id, property)?;
        if !property.is_inheritable() {
            return Err(PropertyError::NotInheritable(property).into());
        }
        let mut item = self.symbols[&id].clone();
        let appearance = if text(property) {
            &mut item.text_appearance
        } else {
            &mut item.appearance
        };
        crate::drawing_document::properties::set_patch(
            &mut appearance.overrides,
            field(property),
            value,
        )?;
        self.projected_symbol_anchors(&item, &self.drawing)?;
        self.symbols.insert(id, item);
        Ok(())
    }
    pub(super) fn set_symbol_property(
        &mut self,
        id: SymbolRepresentationId,
        property: PropertyId,
        value: PropertyValue,
    ) -> Result<PropertyValue, ModelError> {
        let previous = self.symbol_property(id, property)?;
        if property == PropertyId::Designation {
            return self.set_property(ObjectRef::Device(self.symbols[&id].device), property, value);
        }
        if property.is_inheritable() {
            self.set_symbol_override(id, property, Some(value))?;
            return Ok(previous.value);
        }
        Err(PropertyError::ReadOnly {
            target: ObjectRef::Symbol(id),
            property,
            reason: PropertyRestriction::StructuralOperation,
        }
        .into())
    }
}
