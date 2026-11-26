//! Stable template-local field schemas and sheet-owned exact values; removed fields retain data.
use crate::*;
use std::{collections::BTreeSet, error::Error, fmt};
/// A semantic sheet-entry identity scoped to its reusable template definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SheetFieldRef {
    /// Definition lineage, independent of sheet/cell identity.
    pub definition: TemplateDefinitionId,
    /// Stable field identity, unchanged by label or cell edits.
    pub field: TemplateFieldId,
}
/// Supported entry types; saved strings retain their exact spelling and whitespace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetFieldType {
    /// Literal multiline text.
    Text,
    /// Signed 64-bit integer, parsed without floating-point conversion.
    Integer,
    /// Literal `true` or `false`.
    Boolean,
}
impl SheetFieldType {
    /// Stable transport/persistence key.
    pub fn key(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Integer => "integer",
            Self::Boolean => "boolean",
        }
    }
    /// Resolve only known exact type keys.
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "text" => Some(Self::Text),
            "integer" => Some(Self::Integer),
            "boolean" => Some(Self::Boolean),
            _ => None,
        }
    }
}
/// Definition-owned schema shared by every cell referring to this field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetFieldDefinition {
    /// Immutable semantic identity within the template definition.
    pub id: TemplateFieldId,
    /// Editable display label; never used to match values.
    pub label: String,
    /// Entry validation type.
    pub kind: SheetFieldType,
    /// Template default, used only when the sheet has no explicit value.
    pub default: Option<String>,
    /// Missing/blank effective values are visible draft diagnostics.
    pub required: bool,
}
impl SheetFieldDefinition {
    /// Validate one nonblank typed value. Empty values remain valid unfinished drafts.
    /// # Errors
    /// Rejects oversized strings and incompatible integers/booleans without conversion.
    pub fn validate_value(&self, value: &str) -> Result<(), SheetFieldError> {
        if value.len() > 16_384
            || (!value.is_empty()
                && match self.kind {
                    SheetFieldType::Text => false,
                    SheetFieldType::Integer => value.parse::<i64>().is_err(),
                    SheetFieldType::Boolean => !matches!(value, "true" | "false"),
                })
        {
            return Err(SheetFieldError::Value(self.id));
        }
        Ok(())
    }
}
/// Schema/entry errors preserve the exact field identity and leave edits unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SheetFieldError {
    /// Definitions require nonblank labels, unique identities and bounded size.
    Schema,
    /// A cell/artwork reference has no definition in its variant.
    Missing(TemplateFieldId),
    /// An explicit/default value is incompatible with its declared type.
    Value(TemplateFieldId),
}
impl fmt::Display for SheetFieldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Schema => f.write_str(
                "Sheet fields require unique identities, nonblank labels and at most 128 entries",
            ),
            Self::Missing(id) => write!(
                f,
                "Sheet field {id} is still referenced or has no definition"
            ),
            Self::Value(id) => write!(
                f,
                "Value for sheet field {id} does not match its type or exceeds 16384 bytes"
            ),
        }
    }
}
impl Error for SheetFieldError {}
impl TemplateLayout {
    /// Copy an exact validated schema onto a layout, retaining all other content.
    /// # Errors
    /// Rejects duplicate/invalid definitions, invalid defaults and unresolved field bindings.
    pub fn with_fields(mut self, fields: Vec<SheetFieldDefinition>) -> Result<Self, TemplateError> {
        let mut ids = BTreeSet::new();
        if fields.len() > 128 {
            return Err(TemplateError::Fields(SheetFieldError::Schema));
        }
        for field in &fields {
            if field.label.trim().is_empty() || field.label.len() > 512 || !ids.insert(field.id) {
                return Err(TemplateError::Fields(SheetFieldError::Schema));
            }
            if let Some(value) = &field.default {
                field.validate_value(value).map_err(TemplateError::Fields)?;
            }
        }
        self.fields = fields;
        self.validate_field_bindings()?;
        Ok(self)
    }
    /// Definition-local sheet fields in authoring order, independent of cell positions.
    pub fn fields(&self) -> &[SheetFieldDefinition] {
        &self.fields
    }
    pub(crate) fn validate_field_bindings(&self) -> Result<(), TemplateError> {
        let runs = self
            .tables()
            .iter()
            .flat_map(|t| t.cells())
            .flat_map(|c| c.contents.iter())
            .chain(self.graphics().iter().flat_map(|g| match &g.shape {
                TemplateGraphicShape::Text(r) => r.as_slice(),
                _ => &[],
            }));
        for run in runs {
            if let TemplateTextRun::Field(FrameField::SheetEntry(id)) = run
                && !self.fields.iter().any(|f| f.id == *id)
            {
                return Err(TemplateError::Fields(SheetFieldError::Missing(*id)));
            }
        }
        Ok(())
    }
}
impl Project {
    /// Resolve sheet values by definition/field identity, falling back to the active schema default.
    pub fn sheet_field_value<'a>(
        &'a self,
        sheet: &'a DrawingSheet,
        definition: TemplateDefinitionId,
        field: &'a SheetFieldDefinition,
    ) -> Option<&'a str> {
        sheet
            .entries
            .get(&SheetFieldRef {
                definition,
                field: field.id,
            })
            .map(String::as_str)
            .or(field.default.as_deref())
    }
    /// Check explicit active values without rejecting unfinished required fields or retained data.
    /// # Errors
    /// Rejects active type errors and unbounded retained entry maps. Removed fields are preserved.
    pub fn validate_sheet_fields(
        &self,
        sheet: &DrawingSheet,
        default: SheetTemplate,
    ) -> Result<(), SheetError> {
        if sheet.entries.len() > 1024 || sheet.entries.values().any(|v| v.len() > 16_384) {
            return Err(SheetError::Fields(SheetFieldError::Schema));
        }
        if let Some(pin) = self.sheet_template_pin(sheet, default) {
            for field in self.saved_template(pin)?.layout().fields() {
                if let Some(value) = sheet.entries.get(&SheetFieldRef {
                    definition: pin.definition,
                    field: field.id,
                }) {
                    field.validate_value(value).map_err(SheetError::Fields)?;
                }
            }
        }
        Ok(())
    }
}
