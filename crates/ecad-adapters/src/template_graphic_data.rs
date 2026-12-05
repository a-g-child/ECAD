//! Strict artwork persistence DTOs, separate from domain and bridge representations.
use crate::TemplateFileError;
use crate::template_json::{RunData, coords, rect};
use ecad_domain::*;
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GraphicData {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    corner_radii_um: Option<[u32; 4]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text_format: Option<crate::text_format_data::TextFormatData>,
    id: String,
    bounds_um: [u32; 4],
    shape: ShapeData,
    font: String,
    text_height_um: u32,
    stroke_width_um: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    line_pattern: Option<String>,
    colour: [u8; 3],
}
#[derive(Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
enum ShapeData {
    Picture(crate::picture_data::PictureData),
    Text(Vec<RunData>),
    Rectangle,
    Ellipse,
    Polyline(Vec<[u32; 2]>),
}
impl From<&TemplateGraphic> for GraphicData {
    fn from(g: &TemplateGraphic) -> Self {
        Self {
            text_format: (g.text_format != TextFormat::default()).then(|| (&g.text_format).into()),
            id: g.id.to_string(),
            bounds_um: coords(g.bounds),
            font: g.font.clone(),
            text_height_um: g.text_height,
            stroke_width_um: g.stroke_width,
            corner_radii_um: (g.corner_radii != [0; 4]).then_some(g.corner_radii),
            line_pattern: (g.line_pattern != LinePattern::Solid)
                .then(|| g.line_pattern.key().into()),
            colour: g.colour,
            shape: match &g.shape {
                TemplateGraphicShape::Picture(p) => ShapeData::Picture(p.into()),
                TemplateGraphicShape::Text(runs) => {
                    ShapeData::Text(runs.iter().map(RunData::from).collect())
                }
                TemplateGraphicShape::Rectangle => ShapeData::Rectangle,
                TemplateGraphicShape::Ellipse => ShapeData::Ellipse,
                TemplateGraphicShape::Polyline(p) => ShapeData::Polyline(p.clone()),
            },
        }
    }
}
impl GraphicData {
    pub(crate) fn has_rounding(&self) -> bool {
        self.corner_radii_um.is_some()
    }
    pub(crate) fn has_pattern(&self) -> bool {
        self.line_pattern.is_some()
    }
    pub(crate) fn resolve(
        self,
        assets: &std::collections::BTreeMap<String, PictureAsset>,
    ) -> Result<TemplateGraphic, TemplateFileError> {
        let g = self;
        Ok(TemplateGraphic {
            corner_radii: g.corner_radii_um.unwrap_or_default(),
            line_pattern: g
                .line_pattern
                .as_deref()
                .map(str::parse)
                .transpose()
                .map_err(|_| TemplateFileError::Layout(TemplateError::Graphic))?
                .unwrap_or_default(),
            text_format: g
                .text_format
                .map(TryInto::try_into)
                .transpose()
                .map_err(|_| TemplateFileError::Layout(TemplateError::Graphic))?
                .unwrap_or_default(),
            id: g.id.parse()?,
            bounds: rect(g.bounds_um),
            font: g.font,
            text_height: g.text_height_um,
            stroke_width: g.stroke_width_um,
            colour: g.colour,
            shape: match g.shape {
                ShapeData::Picture(p) => TemplateGraphicShape::Picture(p.resolve(assets)?),
                ShapeData::Text(runs) => TemplateGraphicShape::Text(
                    runs.into_iter()
                        .map(TemplateTextRun::try_from)
                        .collect::<Result<_, _>>()?,
                ),
                ShapeData::Rectangle => TemplateGraphicShape::Rectangle,
                ShapeData::Ellipse => TemplateGraphicShape::Ellipse,
                ShapeData::Polyline(p) => TemplateGraphicShape::Polyline(p),
            },
        })
    }
}

impl GraphicData {
    pub(crate) fn has_text_format(&self) -> bool {
        self.text_format.is_some()
    }
}
