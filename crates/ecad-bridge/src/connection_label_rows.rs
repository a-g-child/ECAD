//! Captured label review protocol; exact values are strings and DTOs are independent of disk schemas.
use crate::BridgeError;
use ecad_app::*;
use ecad_domain::*;
use serde::{Deserialize, Serialize};
pub(crate) fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("connection_label", e)
}
/// Reviewed connector/profile/label operations.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum ConnectionLabelRequest {
    /// Capture a current action context.
    Begin {
        /// Captured context.
        context: serde_json::Value,
    },
    /// Replace the matching review's old proposal before validating this edit.
    Preview {
        /// Original review identity.
        review: String,
        /// Complete edit payload.
        edit: serde_json::Value,
    },
    /// Commit only an accepted closed proposal.
    Commit {
        /// Accepted proposal token.
        token: String,
        /// Monotonic input identity.
        input: String,
    },
    /// Release the matching retained review.
    Cancel {
        /// Original review identity.
        review: String,
        /// Monotonic input identity.
        input: String,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AppearanceRow {
    pub style: Option<String>,
    pub font: Option<String>,
    pub height: Option<String>,
    pub colour: Option<String>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub horizontal: Option<String>,
    pub vertical: Option<String>,
    pub stroke_width: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_pattern: Option<String>,
}
impl From<&Appearance> for AppearanceRow {
    fn from(a: &Appearance) -> Self {
        let p = &a.overrides;
        Self {
            style: a.style.map(|v| v.to_string()),
            font: p.font.as_ref().map(|f| f.name().into()),
            height: p.text_height.map(|v| v.micrometres().to_string()),
            colour: p.colour.map(crate::properties::colour),
            bold: p.text_format.bold,
            italic: p.text_format.italic,
            horizontal: p.text_format.horizontal.map(|v| v.key().into()),
            vertical: p.text_format.vertical.map(|v| v.key().into()),
            stroke_width: p.stroke_width.map(|v| v.micrometres().to_string()),
            line_pattern: p.line_pattern.map(|v| v.key().into()),
        }
    }
}
impl AppearanceRow {
    pub fn parse(self) -> Result<Appearance, BridgeError> {
        let colour = self
            .colour
            .map(|c| {
                if c.len() != 7 || !c.starts_with('#') || !c.is_ascii() {
                    return Err(error("Use #RRGGBB"));
                }
                let [_, red, green, blue] = u32::from_str_radix(&c[1..], 16)
                    .map_err(error)?
                    .to_be_bytes();
                Ok(DrawingColour { red, green, blue })
            })
            .transpose()?;
        let length = |v: String| DrawingLength::new(v.parse().map_err(error)?).map_err(error);
        Ok(Appearance {
            style: self.style.map(|v| v.parse().map_err(error)).transpose()?,
            overrides: StylePatch {
                line_pattern: self
                    .line_pattern
                    .as_deref()
                    .map(str::parse)
                    .transpose()
                    .map_err(error)?,
                font: self.font.map(FontFamily::new).transpose().map_err(error)?,
                text_height: self.height.map(length).transpose()?,
                stroke_width: self.stroke_width.map(length).transpose()?,
                colour,
                text_format: TextFormat {
                    bold: self.bold,
                    italic: self.italic,
                    horizontal: self
                        .horizontal
                        .map(|v| v.parse().map_err(error))
                        .transpose()?,
                    vertical: self
                        .vertical
                        .map(|v| v.parse().map_err(error))
                        .transpose()?,
                },
            },
        })
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LabelRow {
    pub id: String,
    pub sheet: String,
    pub device: String,
    pub profile: String,
    pub mapping: Vec<(String, Option<String>)>,
    pub origin: [String; 2],
    pub face: String,
    pub quarter_turns: String,
    pub scale_percent: String,
    pub composition: String,
    pub appearance: AppearanceRow,
    pub text_appearance: AppearanceRow,
}
pub(crate) fn profile_key(r: ConnectorProfileRef) -> String {
    format!("{}:{}", r.definition, r.revision)
}
pub(crate) fn profile_ref(s: &str) -> Result<ConnectorProfileRef, BridgeError> {
    let (d, r) = s
        .split_once(':')
        .ok_or_else(|| error("Choose an exact profile revision"))?;
    Ok(ConnectorProfileRef {
        definition: d.parse().map_err(error)?,
        revision: r.parse().map_err(error)?,
    })
}
pub(crate) fn point(v: [String; 2]) -> Result<DrawingPoint, BridgeError> {
    Ok(DrawingPoint {
        x: v[0].parse().map_err(error)?,
        y: v[1].parse().map_err(error)?,
    })
}
impl From<&ConnectionLabel> for LabelRow {
    fn from(l: &ConnectionLabel) -> Self {
        Self {
            id: l.id.to_string(),
            sheet: l.sheet.to_string(),
            device: l.device.to_string(),
            profile: profile_key(l.profile),
            mapping: l
                .mapping
                .iter()
                .map(|(c, t)| (c.to_string(), t.map(|t| t.to_string())))
                .collect(),
            origin: [l.origin.x.to_string(), l.origin.y.to_string()],
            face: match l.face {
                ConnectionLabelFace::Reference => "reference",
                ConnectionLabelFace::Opposite => "opposite",
            }
            .into(),
            quarter_turns: l.quarter_turns.to_string(),
            scale_percent: l.scale_percent.to_string(),
            composition: match l.composition {
                ConnectionLabelComposition::Face => "face",
                ConnectionLabelComposition::Table => "table",
                ConnectionLabelComposition::Combined => "combined",
            }
            .into(),
            appearance: (&l.appearance).into(),
            text_appearance: (&l.text_appearance).into(),
        }
    }
}
impl LabelRow {
    pub fn parse(self) -> Result<ConnectionLabel, BridgeError> {
        let mut mapping = std::collections::BTreeMap::new();
        for (c, t) in self.mapping {
            if mapping
                .insert(
                    c.parse().map_err(error)?,
                    t.map(|t| t.parse().map_err(error)).transpose()?,
                )
                .is_some()
            {
                return Err(error("Duplicate contact mapping"));
            }
        }
        Ok(ConnectionLabel {
            id: self.id.parse().map_err(error)?,
            sheet: self.sheet.parse().map_err(error)?,
            device: self.device.parse().map_err(error)?,
            profile: profile_ref(&self.profile)?,
            mapping,
            origin: point(self.origin)?,
            face: match self.face.as_str() {
                "reference" => ConnectionLabelFace::Reference,
                "opposite" => ConnectionLabelFace::Opposite,
                _ => return Err(error("Unsupported face")),
            },
            quarter_turns: self.quarter_turns.parse().map_err(error)?,
            scale_percent: self.scale_percent.parse().map_err(error)?,
            composition: match self.composition.as_str() {
                "face" => ConnectionLabelComposition::Face,
                "table" => ConnectionLabelComposition::Table,
                "combined" => ConnectionLabelComposition::Combined,
                _ => return Err(error("Unsupported composition")),
            },
            appearance: self.appearance.parse()?,
            text_appearance: self.text_appearance.parse()?,
        })
    }
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct Choice {
    pub id: String,
    pub label: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct DeviceChoice {
    pub id: String,
    pub label: String,
    pub terminals: Vec<Choice>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ReviewRow {
    pub draft: Option<serde_json::Value>,
    pub review: String,
    pub token: Option<String>,
    pub selected_sheet: Option<String>,
    pub selected_device: Option<String>,
    pub new_label: String,
    pub new_device: String,
    pub new_profile: String,
    pub contacts: Vec<String>,
    pub sheets: Vec<Choice>,
    pub devices: Vec<DeviceChoice>,
    pub profiles: Vec<crate::connector_profile_rows::ProfileRow>,
    pub labels: Vec<LabelRow>,
    pub text_preset: AppearanceRow,
    pub stroke_preset: AppearanceRow,
    pub styles: Vec<(String, String, String)>,
    pub diagnostics: Vec<String>,
    pub unapplied: Vec<(String, String, String)>,
    pub presentation: Option<serde_json::Value>,
    pub candidate_profile: Option<crate::connector_profile_rows::ProfileRow>,
    pub candidate: Option<Vec<crate::connection_label_scene::LabelScene>>,
    pub summary: Option<String>,
}
pub(crate) struct Review {
    pub context: ActionContext,
    pub row: ReviewRow,
    pub serial: u64,
    pub terminals: Vec<TerminalId>,
    pub proposal: Option<ConnectionLabelPreview>,
}
impl Review {
    pub fn key(&self) -> String {
        format!("{}:{}", self.row.review, self.serial)
    }
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Edit {
    Profile {
        profile: crate::connector_profile_rows::ProfileRow,
    },
    Import {
        text: String,
        micrometres_per_unit: String,
    },
    Device {
        designation: String,
        contacts: String,
    },
    Label {
        label: Box<LabelRow>,
    },
    Remove {
        id: String,
    },
}
