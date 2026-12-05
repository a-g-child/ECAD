//! Exact symbol artwork projections and edit values, distinct from persistence DTOs.
use crate::{dto::BridgeError, text_format_rows::TextFormatRow};
use ecad_domain::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ArtworkRow {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) corner_radii: Option<[String; 4]>,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_pattern: Option<String>,
    pub shape: ShapeRow,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum ShapeRow {
    Path {
        points: Vec<[String; 2]>,
    },
    Ellipse {
        a: [String; 2],
        b: [String; 2],
    },
    Text {
        anchor: [String; 2],
        content: String,
        font: String,
        height: String,
        colour: [u8; 3],
        format: TextFormatRow,
    },
}
pub(crate) fn point(p: [String; 2]) -> Result<DrawingPoint, BridgeError> {
    Ok(DrawingPoint {
        x: p[0].parse().map_err(error)?,
        y: p[1].parse().map_err(error)?,
    })
}
fn pair(p: DrawingPoint) -> [String; 2] {
    [p.x.to_string(), p.y.to_string()]
}
fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("symbol_artwork", e)
}
impl From<&SymbolArtwork> for ArtworkRow {
    fn from(a: &SymbolArtwork) -> Self {
        Self {
            id: a.id.to_string(),
            corner_radii: crate::rectangle::radii_row(a.corner_radii),
            line_pattern: a.line_pattern.map(|v| v.key().into()),
            shape: match &a.shape {
                SymbolArtworkShape::Path(p) => ShapeRow::Path {
                    points: p.iter().copied().map(pair).collect(),
                },
                SymbolArtworkShape::Ellipse { a, b } => ShapeRow::Ellipse {
                    a: pair(*a),
                    b: pair(*b),
                },
                SymbolArtworkShape::Text(t) => ShapeRow::Text {
                    anchor: pair(t.anchor),
                    content: t.content.clone(),
                    font: t.font.clone(),
                    height: t.height.to_string(),
                    colour: t.colour,
                    format: (&t.format).into(),
                },
            },
        }
    }
}
impl TryFrom<ArtworkRow> for SymbolArtwork {
    type Error = BridgeError;
    fn try_from(a: ArtworkRow) -> Result<Self, Self::Error> {
        let a = Self {
            corner_radii: crate::rectangle::parse_radii(a.corner_radii)?,
            id: a.id.parse().map_err(error)?,
            line_pattern: a
                .line_pattern
                .as_deref()
                .map(str::parse)
                .transpose()
                .map_err(error)?,
            shape: match a.shape {
                ShapeRow::Path { points } => SymbolArtworkShape::Path(
                    points.into_iter().map(point).collect::<Result<_, _>>()?,
                ),
                ShapeRow::Ellipse { a, b } => SymbolArtworkShape::Ellipse {
                    a: point(a)?,
                    b: point(b)?,
                },
                ShapeRow::Text {
                    anchor,
                    content,
                    font,
                    height,
                    colour,
                    format,
                } => SymbolArtworkShape::Text(SymbolText {
                    anchor: point(anchor)?,
                    content,
                    font,
                    height: height.parse().map_err(error)?,
                    colour,
                    format: format.try_into()?,
                }),
            },
        };
        a.validate().map_err(error)?;
        Ok(a)
    }
}
pub(crate) fn rows(body: &SymbolContent) -> Vec<ArtworkRow> {
    body.artwork().iter().map(Into::into).collect()
}
pub(crate) fn pin_row(
    body: &SymbolContent,
    p: &SymbolPin,
) -> crate::symbol_workspace::SymbolPinRow {
    let presentation = body.pin_presentation(p.id);
    crate::symbol_workspace::SymbolPinRow {
        id: p.id.to_string(),
        label: p.label.clone(),
        position: pair(p.position),
        facing: presentation.facing.key().into(),
        lead_length: presentation.lead_length.to_string(),
        marker: presentation.marker.key().into(),
        label_offset: pair(presentation.label_offset),
    }
}
pub(crate) fn pins(body: &SymbolContent) -> Vec<crate::symbol_workspace::SymbolPinRow> {
    body.pins().map(|p| pin_row(body, p)).collect()
}
