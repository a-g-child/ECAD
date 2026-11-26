//! Strict template field schema and per-sheet exact entry persistence, independent of bridge DTOs.
use crate::TemplateFileError;
use ecad_domain::*;
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FieldData {
    id: String,
    label: String,
    kind: String,
    default: Option<String>,
    required: bool,
}
impl From<&SheetFieldDefinition> for FieldData {
    fn from(f: &SheetFieldDefinition) -> Self {
        Self {
            id: f.id.to_string(),
            label: f.label.clone(),
            kind: f.kind.key().into(),
            default: f.default.clone(),
            required: f.required,
        }
    }
}
impl TryFrom<FieldData> for SheetFieldDefinition {
    type Error = TemplateFileError;
    fn try_from(f: FieldData) -> Result<Self, Self::Error> {
        Ok(Self {
            id: f.id.parse()?,
            label: f.label,
            kind: SheetFieldType::from_key(&f.kind).ok_or(TemplateFileError::Field(f.kind))?,
            default: f.default,
            required: f.required,
        })
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EntryData {
    pub definition: String,
    pub field: String,
    pub value: String,
}
impl From<(&SheetFieldRef, &String)> for EntryData {
    fn from((key, value): (&SheetFieldRef, &String)) -> Self {
        Self {
            definition: key.definition.to_string(),
            field: key.field.to_string(),
            value: value.clone(),
        }
    }
}
