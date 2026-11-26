//! Portable shared text formatting; absent values preserve old canonical bodies.
use ecad_domain::TextFormat;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TextFormatData {
    bold: Option<bool>,
    italic: Option<bool>,
    horizontal: Option<String>,
    vertical: Option<String>,
}
impl From<&TextFormat> for TextFormatData {
    fn from(v: &TextFormat) -> Self {
        Self {
            bold: v.bold,
            italic: v.italic,
            horizontal: v.horizontal.map(|v| v.key().into()),
            vertical: v.vertical.map(|v| v.key().into()),
        }
    }
}
impl TryFrom<TextFormatData> for TextFormat {
    type Error = ecad_domain::TextFormatError;
    fn try_from(v: TextFormatData) -> Result<Self, Self::Error> {
        Ok(Self {
            bold: v.bold,
            italic: v.italic,
            horizontal: v.horizontal.as_deref().map(str::parse).transpose()?,
            vertical: v.vertical.as_deref().map(str::parse).transpose()?,
        })
    }
}
pub(crate) fn project_has_text_format(project: &ecad_domain::Project) -> bool {
    let drawing = project.drawing();
    let changed = |format: &TextFormat| format != &TextFormat::default();
    let settings = drawing.settings();
    changed(&settings.base.text_format)
        || [
            &settings.text_creation,
            &settings.stroke_creation,
            &settings.route_creation,
        ]
        .iter()
        .any(|a| changed(&a.overrides.text_format))
        || drawing.views().any(|v| changed(&v.overrides.text_format))
        || drawing.styles().any(|s| changed(&s.patch().text_format))
        || drawing
            .labels()
            .any(|l| changed(&l.appearance.overrides.text_format))
        || drawing
            .polylines()
            .any(|l| changed(&l.appearance.overrides.text_format))
        || drawing
            .routes()
            .any(|l| changed(&l.appearance.overrides.text_format))
        || project.template_revisions().any(|r| {
            r.variants().any(|v| {
                v.layout()
                    .graphics()
                    .iter()
                    .any(|g| changed(&g.text_format))
            })
        })
}
pub(crate) fn contains_text_format(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(fields) => {
            fields.contains_key("text_format") || fields.values().any(contains_text_format)
        }
        serde_json::Value::Array(values) => values.iter().any(contains_text_format),
        _ => false,
    }
}
