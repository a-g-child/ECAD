//! Project fallback editor transport; unrelated creation/style intent is retained verbatim.
use crate::dto::BridgeError;
use ecad_domain::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DefaultsRow {
    #[serde(default)]
    text_format: Option<crate::text_format_rows::TextFormatRow>,
    #[serde(default)]
    text_creation: Option<crate::connection_label_rows::AppearanceRow>,
    #[serde(default)]
    route_creation: Option<crate::connection_label_rows::AppearanceRow>,
    font: String,
    text_height: String,
    stroke_width: String,
    #[serde(default)]
    line_pattern: Option<String>,
    colour: String,
}
pub(crate) fn project(settings: &DrawingSettings) -> DefaultsRow {
    let base = &settings.base;
    DefaultsRow {
        text_creation: Some((&settings.text_creation).into()),
        route_creation: Some((&settings.route_creation).into()),
        text_format: (base.text_format != TextFormat::default())
            .then(|| (&base.text_format).into()),
        font: base.font.name().into(),
        text_height: base.text_height.micrometres().to_string(),
        stroke_width: base.stroke_width.micrometres().to_string(),
        line_pattern: Some(base.line_pattern.key().into()),
        colour: format!(
            "#{:02x}{:02x}{:02x}",
            base.colour.red, base.colour.green, base.colour.blue
        ),
    }
}
pub(crate) fn replace(
    current: &DrawingSettings,
    value: serde_json::Value,
) -> Result<DrawingSettings, BridgeError> {
    let row: DefaultsRow =
        serde_json::from_value(value).map_err(|e| BridgeError::new("defaults", e))?;
    let length = |text: &str| {
        let value = text.parse().map_err(|_| {
            BridgeError::new(
                "defaults",
                "Enter a positive length within the supported range",
            )
        })?;
        DrawingLength::new(value).map_err(|e| BridgeError::new("defaults", e))
    };
    let invalid_colour = || BridgeError::new("defaults", "Use #rrggbb for output colour");
    if row.colour.len() != 7 || !row.colour.starts_with('#') || !row.colour.is_ascii() {
        return Err(invalid_colour());
    }
    let value = u32::from_str_radix(&row.colour[1..], 16).map_err(|_| invalid_colour())?;
    let [_, red, green, blue] = value.to_be_bytes();
    let mut settings = current.clone();
    let text_format = row
        .text_format
        .map(TryInto::try_into)
        .transpose()?
        .unwrap_or(current.base.text_format);
    settings.base = DrawingValues {
        text_format,
        font: FontFamily::new(row.font).map_err(|e| BridgeError::new("defaults", e))?,
        text_height: length(&row.text_height)?,
        stroke_width: length(&row.stroke_width)?,
        line_pattern: row
            .line_pattern
            .as_deref()
            .map(str::parse)
            .transpose()
            .map_err(|e| BridgeError::new("defaults", e))?
            .unwrap_or(current.base.line_pattern),
        colour: DrawingColour { red, green, blue },
    };
    if let Some(preset) = row.text_creation {
        settings.text_creation = preset.parse()?;
    }
    if let Some(preset) = row.route_creation {
        settings.route_creation = preset.parse()?;
    }
    Ok(settings)
}
