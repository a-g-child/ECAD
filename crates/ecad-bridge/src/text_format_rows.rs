//! Bridge representation of shared text attributes, distinct from storage and domain values.
use ecad_domain::TextFormat;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TextFormatRow {
    bold: Option<bool>,
    italic: Option<bool>,
    horizontal: Option<String>,
    vertical: Option<String>,
}
impl From<&TextFormat> for TextFormatRow {
    fn from(v: &TextFormat) -> Self {
        Self {
            bold: v.bold,
            italic: v.italic,
            horizontal: v.horizontal.map(|v| v.key().into()),
            vertical: v.vertical.map(|v| v.key().into()),
        }
    }
}
impl TryFrom<TextFormatRow> for TextFormat {
    type Error = crate::dto::BridgeError;
    fn try_from(v: TextFormatRow) -> Result<Self, Self::Error> {
        Ok(Self {
            bold: v.bold,
            italic: v.italic,
            horizontal: v
                .horizontal
                .as_deref()
                .map(str::parse)
                .transpose()
                .map_err(|e| crate::dto::BridgeError::new("text", e))?,
            vertical: v
                .vertical
                .as_deref()
                .map(str::parse)
                .transpose()
                .map_err(|e| crate::dto::BridgeError::new("text", e))?,
        })
    }
}

impl TextFormatRow {
    pub(crate) fn is_empty(&self) -> bool {
        self.bold.is_none()
            && self.italic.is_none()
            && self.horizontal.is_none()
            && self.vertical.is_none()
    }
}
