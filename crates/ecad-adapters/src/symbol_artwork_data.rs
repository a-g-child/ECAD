//! Strict identified symbol body v2; legacy v1 remains a distinct DTO.
use super::{PinData, ReferenceData, point};
use crate::{ProjectFileError, text_format_data::TextFormatData};
use ecad_domain::*;
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RichRevisionData {
    reference: ReferenceData,
    name: String,
    artwork: Vec<Artwork>,
    pins: Vec<PinData>,
    pin_presentation: Vec<Presentation>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Artwork {
    id: String,
    shape: Shape,
}
#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Shape {
    Path {
        points_um: Vec<[i64; 2]>,
    },
    Ellipse {
        a_um: [i64; 2],
        b_um: [i64; 2],
    },
    Text {
        anchor_um: [i64; 2],
        content: String,
        font: String,
        height_um: u32,
        colour: [u8; 3],
        format: TextFormatData,
    },
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Presentation {
    pin: String,
    facing: String,
    lead_length_um: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    marker: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    label_offset_um: Option<[i64; 2]>,
}
impl From<&SymbolRevision> for RichRevisionData {
    fn from(b: &SymbolRevision) -> Self {
        Self {
            reference: b.reference().into(),
            name: b.name().into(),
            artwork: b
                .artwork()
                .iter()
                .map(|a| Artwork {
                    id: a.id.to_string(),
                    shape: match &a.shape {
                        SymbolArtworkShape::Path(p) => Shape::Path {
                            points_um: p.iter().map(|p| [p.x, p.y]).collect(),
                        },
                        SymbolArtworkShape::Ellipse { a, b } => Shape::Ellipse {
                            a_um: [a.x, a.y],
                            b_um: [b.x, b.y],
                        },
                        SymbolArtworkShape::Text(t) => Shape::Text {
                            anchor_um: [t.anchor.x, t.anchor.y],
                            content: t.content.clone(),
                            font: t.font.clone(),
                            height_um: t.height,
                            colour: t.colour,
                            format: (&t.format).into(),
                        },
                    },
                })
                .collect(),
            pins: b
                .pins()
                .map(|p| PinData {
                    id: p.id.to_string(),
                    label: p.label.clone(),
                    position_um: [p.position.x, p.position.y],
                })
                .collect(),
            pin_presentation: b
                .presentation()
                .iter()
                .map(|(id, p)| Presentation {
                    pin: id.to_string(),
                    facing: p.facing.key().into(),
                    lead_length_um: p.lead_length,
                    marker: (p.marker != PinMarker::Circle).then(|| p.marker.key().into()),
                    label_offset_um: (p.label_offset
                        != SymbolPinPresentation::default().label_offset)
                        .then_some([p.label_offset.x, p.label_offset.y]),
                })
                .collect(),
        }
    }
}
impl TryFrom<RichRevisionData> for SymbolRevision {
    type Error = ProjectFileError;
    fn try_from(b: RichRevisionData) -> Result<Self, Self::Error> {
        let artwork = b
            .artwork
            .into_iter()
            .map(|a| {
                Ok(SymbolArtwork {
                    id: a.id.parse()?,
                    shape: match a.shape {
                        Shape::Path { points_um } => {
                            SymbolArtworkShape::Path(points_um.into_iter().map(point).collect())
                        }
                        Shape::Ellipse { a_um, b_um } => SymbolArtworkShape::Ellipse {
                            a: point(a_um),
                            b: point(b_um),
                        },
                        Shape::Text {
                            anchor_um,
                            content,
                            font,
                            height_um,
                            colour,
                            format,
                        } => SymbolArtworkShape::Text(SymbolText {
                            anchor: point(anchor_um),
                            content,
                            font,
                            height: height_um,
                            colour,
                            format: format.try_into().map_err(|_| {
                                ProjectFileError::Model(SymbolError::InvalidArtwork.into())
                            })?,
                        }),
                    },
                })
            })
            .collect::<Result<Vec<_>, ProjectFileError>>()?;
        let pins = b
            .pins
            .into_iter()
            .map(|p| {
                Ok(SymbolPin {
                    id: p.id.parse()?,
                    label: p.label,
                    position: point(p.position_um),
                })
            })
            .collect::<Result<_, ProjectFileError>>()?;
        let mut presentation = std::collections::BTreeMap::new();
        for p in b.pin_presentation {
            let id = p.pin.parse()?;
            if presentation
                .insert(
                    id,
                    SymbolPinPresentation {
                        facing: PinFacing::parse(&p.facing)?,
                        lead_length: p.lead_length_um,
                        marker: p
                            .marker
                            .as_deref()
                            .map(PinMarker::parse)
                            .transpose()?
                            .unwrap_or_default(),
                        label_offset: p
                            .label_offset_um
                            .map(point)
                            .unwrap_or(SymbolPinPresentation::default().label_offset),
                    },
                )
                .is_some()
            {
                return Err(ModelError::from(SymbolError::DuplicatePin(id)).into());
            }
        }
        Ok(SymbolRevision::from_artwork(
            b.reference.try_into()?,
            b.name,
            artwork,
            pins,
            presentation,
        )?)
    }
}

impl RichRevisionData {
    pub(super) fn has_graphics(&self) -> bool {
        self.pin_presentation
            .iter()
            .any(|p| p.marker.is_some() || p.label_offset_um.is_some())
    }
}
