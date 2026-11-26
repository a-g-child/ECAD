//! Exact sheet field DTOs, schema authoring and explicit value preservation at the bridge boundary.
use crate::dto::BridgeError;
use ecad_domain::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FieldRow {
    pub id: Option<String>,
    pub label: String,
    pub kind: String,
    pub default: Option<String>,
    pub required: bool,
}
impl From<&SheetFieldDefinition> for FieldRow {
    fn from(f: &SheetFieldDefinition) -> Self {
        Self {
            id: Some(f.id.to_string()),
            label: f.label.clone(),
            kind: f.kind.key().into(),
            default: f.default.clone(),
            required: f.required,
        }
    }
}
impl TryFrom<FieldRow> for SheetFieldDefinition {
    type Error = BridgeError;
    fn try_from(f: FieldRow) -> Result<Self, Self::Error> {
        let error = |e| BridgeError::new("sheet_field", e);
        Ok(Self {
            id: match f.id {
                Some(id) => id.parse().map_err(|e| BridgeError::new("sheet_field", e))?,
                None => ecad_adapters::RandomIds::template_field().map_err(error)?,
            },
            label: f.label,
            kind: SheetFieldType::from_key(&f.kind)
                .ok_or_else(|| BridgeError::new("sheet_field", "Unknown field type"))?,
            default: f.default,
            required: f.required,
        })
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EntryRow {
    pub definition: String,
    pub field: String,
    pub value: String,
}
impl From<(&SheetFieldRef, &String)> for EntryRow {
    fn from((key, value): (&SheetFieldRef, &String)) -> Self {
        Self {
            definition: key.definition.to_string(),
            field: key.field.to_string(),
            value: value.clone(),
        }
    }
}
pub(crate) fn entries(
    rows: Vec<EntryRow>,
) -> Result<std::collections::BTreeMap<SheetFieldRef, String>, BridgeError> {
    let mut result = std::collections::BTreeMap::new();
    for row in rows {
        let key = SheetFieldRef {
            definition: row
                .definition
                .parse()
                .map_err(|e| BridgeError::new("sheet_field", e))?,
            field: row
                .field
                .parse()
                .map_err(|e| BridgeError::new("sheet_field", e))?,
        };
        if result.insert(key, row.value).is_some() {
            return Err(BridgeError::new(
                "sheet_field",
                "Repeated sheet field value",
            ));
        }
    }
    Ok(result)
}
