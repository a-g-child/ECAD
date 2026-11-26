//! Strict project-v17 symbol persistence DTOs, independent of domain and future bridge DTOs.
use crate::{ProjectFileError, schema_drawing_values::AppearanceData};
use ecad_domain::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SymbolsData {
    schema_version: u32,
    revisions: Vec<RevisionData>,
    representations: Vec<RepresentationData>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReferenceData {
    definition: String,
    revision: String,
}
impl From<SymbolRef> for ReferenceData {
    fn from(pin: SymbolRef) -> Self {
        Self {
            definition: pin.definition.to_string(),
            revision: pin.revision.to_string(),
        }
    }
}
impl TryFrom<ReferenceData> for SymbolRef {
    type Error = ProjectFileError;
    fn try_from(value: ReferenceData) -> Result<Self, Self::Error> {
        Ok(Self {
            definition: value.definition.parse()?,
            revision: value.revision.parse()?,
        })
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PinData {
    id: String,
    label: String,
    position_um: [i64; 2],
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LegacyRevisionData {
    reference: ReferenceData,
    name: String,
    strokes_um: Vec<Vec<[i64; 2]>>,
    pins: Vec<PinData>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MappingData {
    pin: String,
    terminal: String,
    anchor: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RepresentationData {
    id: String,
    symbol: ReferenceData,
    device: String,
    view: String,
    origin_um: [i64; 2],
    pins: Vec<MappingData>,
    appearance: AppearanceData,
    text_appearance: AppearanceData,
}
fn point(p: [i64; 2]) -> DrawingPoint {
    DrawingPoint { x: p[0], y: p[1] }
}
impl From<&Project> for SymbolsData {
    fn from(project: &Project) -> Self {
        Self {
            schema_version: if project.symbol_revisions().any(has_pin_graphics) {
                3
            } else if project.symbol_revisions().any(has_rich_artwork) {
                2
            } else {
                1
            },
            revisions: project.symbol_revisions().map(RevisionData::from).collect(),
            representations: project
                .symbol_representations()
                .map(|r| RepresentationData {
                    id: r.id.to_string(),
                    symbol: r.symbol.into(),
                    device: r.device.to_string(),
                    view: r.view.to_string(),
                    origin_um: [r.origin.x, r.origin.y],
                    pins: r
                        .pins
                        .iter()
                        .map(|(pin, m)| MappingData {
                            pin: pin.to_string(),
                            terminal: m.terminal.to_string(),
                            anchor: m.anchor.to_string(),
                        })
                        .collect(),
                    appearance: (&r.appearance).into(),
                    text_appearance: (&r.text_appearance).into(),
                })
                .collect(),
        }
    }
}
impl SymbolsData {
    pub(crate) fn install(
        self,
        project: &mut Project,
        outer_version: u32,
    ) -> Result<(), ProjectFileError> {
        if !matches!(
            (self.schema_version, outer_version),
            (1, 17) | (2, 18) | (3, 19) | (1..=3, 20..=30)
        ) || (self.schema_version < 3 && self.revisions.iter().any(RevisionData::has_graphics))
            || (self.schema_version == 1 && self.revisions.iter().any(RevisionData::is_rich))
            || (self.revisions.is_empty() && self.representations.is_empty())
        {
            return Err(ProjectFileError::UnsupportedVersion(self.schema_version));
        }
        let mut seen = BTreeSet::new();
        for body in self.revisions {
            let body = SymbolRevision::try_from(body)?;
            if !seen.insert(body.reference()) {
                return Err(
                    ModelError::from(SymbolError::RevisionConflict(body.reference())).into(),
                );
            }
            project.insert_symbol_revision(Arc::new(body))?;
        }
        let mut values = Vec::new();
        for r in self.representations {
            let id = r.id.parse()?;
            let mut pins = BTreeMap::new();
            for m in r.pins {
                if pins
                    .insert(
                        m.pin.parse()?,
                        SymbolTerminal {
                            terminal: m.terminal.parse()?,
                            anchor: m.anchor.parse()?,
                        },
                    )
                    .is_some()
                {
                    return Err(ModelError::from(SymbolError::InvalidMapping(id)).into());
                }
            }
            values.push(SymbolRepresentation {
                id,
                symbol: r.symbol.try_into()?,
                device: r.device.parse()?,
                view: r.view.parse()?,
                origin: point(r.origin_um),
                pins,
                appearance: r.appearance.try_into()?,
                text_appearance: r.text_appearance.try_into()?,
            });
        }
        project.install_symbol_representations(values)?;
        project.validate()?;
        Ok(())
    }
}

impl From<&SymbolRevision> for LegacyRevisionData {
    fn from(body: &SymbolRevision) -> Self {
        Self {
            reference: body.reference().into(),
            name: body.name().into(),
            strokes_um: body
                .strokes()
                .iter()
                .map(|s| s.iter().map(|p| [p.x, p.y]).collect())
                .collect(),
            pins: body
                .pins()
                .map(|p| PinData {
                    id: p.id.to_string(),
                    label: p.label.clone(),
                    position_um: [p.position.x, p.position.y],
                })
                .collect(),
        }
    }
}
impl TryFrom<LegacyRevisionData> for SymbolRevision {
    type Error = ProjectFileError;
    fn try_from(body: LegacyRevisionData) -> Result<Self, Self::Error> {
        let pins = body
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
        Ok(SymbolRevision::new(
            body.reference.try_into()?,
            body.name,
            body.strokes_um
                .into_iter()
                .map(|s| s.into_iter().map(point).collect())
                .collect(),
            pins,
        )?)
    }
}

#[path = "symbol_artwork_data.rs"]
mod artwork;
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum RevisionData {
    Legacy(LegacyRevisionData),
    Rich(artwork::RichRevisionData),
}
impl RevisionData {
    pub(crate) fn has_graphics(&self) -> bool {
        matches!(self, Self::Rich(b) if b.has_graphics())
    }
    pub(crate) fn is_rich(&self) -> bool {
        matches!(self, Self::Rich(_))
    }
}
pub(crate) fn has_pin_graphics(b: &SymbolRevision) -> bool {
    b.presentation().values().any(|p| p.has_graphics())
}
pub(crate) fn has_rich_artwork(b: &SymbolRevision) -> bool {
    !b.presentation().is_empty()
        || b.artwork().iter().enumerate().any(|(i, a)| {
            a.id != SymbolArtworkId::new(i as u128 + 1).expect("nonzero ordinal")
                || !matches!(a.shape, SymbolArtworkShape::Path(_))
        })
}
impl From<&SymbolRevision> for RevisionData {
    fn from(b: &SymbolRevision) -> Self {
        if has_rich_artwork(b) {
            Self::Rich(b.into())
        } else {
            Self::Legacy(b.into())
        }
    }
}
impl TryFrom<RevisionData> for SymbolRevision {
    type Error = ProjectFileError;
    fn try_from(b: RevisionData) -> Result<Self, Self::Error> {
        match b {
            RevisionData::Legacy(b) => b.try_into(),
            RevisionData::Rich(b) => b.try_into(),
        }
    }
}
