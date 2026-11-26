//! Strict project v28 profile bodies and live label intent; no generated connection text is stored.
use crate::{ProjectFileError, schema_drawing_values::AppearanceData};
use ecad_domain::*;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::Arc};
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LabelsData {
    profiles: Vec<ProfileData>,
    labels: Vec<LabelData>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfileData {
    definition: String,
    revision: String,
    name: String,
    source: String,
    reference_face: FaceData,
    contacts: Vec<ContactData>,
    outlines: Vec<Vec<[i64; 2]>>,
    opposite: Option<OppositeData>,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum FaceData {
    Mating,
    Wiring,
    Front,
    Rear,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum KindData {
    Generic,
    Pin,
    Socket,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ContactData {
    id: String,
    identifier: String,
    position: [i64; 2],
    radius_um: u32,
    kind: KindData,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct OppositeData {
    positions: Vec<PositionData>,
    outlines: Vec<Vec<[i64; 2]>>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PositionData {
    contact: String,
    position: [i64; 2],
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum CompositionData {
    Face,
    Table,
    Combined,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum SideData {
    Reference,
    Opposite,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LabelData {
    id: String,
    sheet: String,
    device: String,
    definition: String,
    revision: String,
    mapping: Vec<MappingData>,
    origin: [i64; 2],
    face: SideData,
    quarter_turns: u8,
    scale_percent: u16,
    composition: CompositionData,
    appearance: AppearanceData,
    text_appearance: AppearanceData,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MappingData {
    contact: String,
    terminal: Option<String>,
}
fn point([x, y]: [i64; 2]) -> DrawingPoint {
    DrawingPoint { x, y }
}
fn paths(v: Vec<Vec<[i64; 2]>>) -> Vec<Vec<DrawingPoint>> {
    v.into_iter()
        .map(|v| v.into_iter().map(point).collect())
        .collect()
}
fn outlines(v: &[Vec<DrawingPoint>]) -> Vec<Vec<[i64; 2]>> {
    v.iter()
        .map(|v| v.iter().map(|p| [p.x, p.y]).collect())
        .collect()
}
fn invalid() -> ProjectFileError {
    ModelError::from(ConnectionLabelError::Invalid(
        "Duplicate connector profile, contact or label identity".into(),
    ))
    .into()
}
impl LabelsData {
    pub(crate) fn encode(p: &Project) -> Option<Self> {
        if p.connector_profiles().len() == 0 && p.connection_labels().len() == 0 {
            return None;
        }
        Some(Self {
            profiles: p
                .connector_profiles()
                .map(|p| {
                    let c = p.content();
                    ProfileData {
                        definition: c.reference.definition.to_string(),
                        revision: c.reference.revision.to_string(),
                        name: c.name.clone(),
                        source: c.source.clone(),
                        reference_face: match c.reference_face {
                            ConnectorFace::Mating => FaceData::Mating,
                            ConnectorFace::Wiring => FaceData::Wiring,
                            ConnectorFace::Front => FaceData::Front,
                            ConnectorFace::Rear => FaceData::Rear,
                        },
                        contacts: c
                            .contacts
                            .iter()
                            .map(|c| ContactData {
                                id: c.id.to_string(),
                                identifier: c.identifier.clone(),
                                position: [c.position.x, c.position.y],
                                radius_um: c.radius.micrometres(),
                                kind: match c.kind {
                                    ContactKind::Generic => KindData::Generic,
                                    ContactKind::Pin => KindData::Pin,
                                    ContactKind::Socket => KindData::Socket,
                                },
                            })
                            .collect(),
                        outlines: outlines(&c.outlines),
                        opposite: c.opposite.as_ref().map(|o| OppositeData {
                            positions: o
                                .positions
                                .iter()
                                .map(|(c, p)| PositionData {
                                    contact: c.to_string(),
                                    position: [p.x, p.y],
                                })
                                .collect(),
                            outlines: outlines(&o.outlines),
                        }),
                    }
                })
                .collect(),
            labels: p
                .connection_labels()
                .map(|l| LabelData {
                    id: l.id.to_string(),
                    sheet: l.sheet.to_string(),
                    device: l.device.to_string(),
                    definition: l.profile.definition.to_string(),
                    revision: l.profile.revision.to_string(),
                    mapping: l
                        .mapping
                        .iter()
                        .map(|(c, t)| MappingData {
                            contact: c.to_string(),
                            terminal: t.map(|t| t.to_string()),
                        })
                        .collect(),
                    origin: [l.origin.x, l.origin.y],
                    face: match l.face {
                        ConnectionLabelFace::Reference => SideData::Reference,
                        ConnectionLabelFace::Opposite => SideData::Opposite,
                    },
                    quarter_turns: l.quarter_turns,
                    scale_percent: l.scale_percent,
                    composition: match l.composition {
                        ConnectionLabelComposition::Face => CompositionData::Face,
                        ConnectionLabelComposition::Table => CompositionData::Table,
                        ConnectionLabelComposition::Combined => CompositionData::Combined,
                    },
                    appearance: (&l.appearance).into(),
                    text_appearance: (&l.text_appearance).into(),
                })
                .collect(),
        })
    }
    pub(crate) fn install(self, p: &mut Project) -> Result<(), ProjectFileError> {
        for r in self.profiles {
            let reference = ConnectorProfileRef {
                definition: r.definition.parse()?,
                revision: r.revision.parse()?,
            };
            if p.connector_profile(reference).is_some() {
                return Err(invalid());
            }
            let mut opposite = None;
            if let Some(o) = r.opposite {
                let mut positions = BTreeMap::new();
                for v in o.positions {
                    if positions
                        .insert(v.contact.parse()?, point(v.position))
                        .is_some()
                    {
                        return Err(invalid());
                    }
                }
                opposite = Some(ConnectorOppositeFace {
                    positions,
                    outlines: paths(o.outlines),
                });
            }
            let contacts = r
                .contacts
                .into_iter()
                .map(|c| {
                    Ok(ConnectorContact {
                        id: c.id.parse()?,
                        identifier: c.identifier,
                        position: point(c.position),
                        radius: DrawingLength::new(c.radius_um)?,
                        kind: match c.kind {
                            KindData::Generic => ContactKind::Generic,
                            KindData::Pin => ContactKind::Pin,
                            KindData::Socket => ContactKind::Socket,
                        },
                    })
                })
                .collect::<Result<Vec<_>, ProjectFileError>>()?;
            let profile = ConnectorProfile::new(ConnectorProfileContent {
                reference,
                name: r.name,
                source: r.source,
                reference_face: match r.reference_face {
                    FaceData::Mating => ConnectorFace::Mating,
                    FaceData::Wiring => ConnectorFace::Wiring,
                    FaceData::Front => ConnectorFace::Front,
                    FaceData::Rear => ConnectorFace::Rear,
                },
                contacts,
                outlines: paths(r.outlines),
                opposite,
            })?;
            p.insert_connector_profile(Arc::new(profile))?;
        }
        for l in self.labels {
            let id = l.id.parse()?;
            if p.connection_label(id).is_some() {
                return Err(invalid());
            }
            let mut mapping = BTreeMap::new();
            for v in l.mapping {
                if mapping
                    .insert(
                        v.contact.parse()?,
                        v.terminal.map(|t| t.parse()).transpose()?,
                    )
                    .is_some()
                {
                    return Err(invalid());
                }
            }
            p.upsert_connection_label(ConnectionLabel {
                id,
                sheet: l.sheet.parse()?,
                device: l.device.parse()?,
                profile: ConnectorProfileRef {
                    definition: l.definition.parse()?,
                    revision: l.revision.parse()?,
                },
                mapping,
                origin: point(l.origin),
                face: match l.face {
                    SideData::Reference => ConnectionLabelFace::Reference,
                    SideData::Opposite => ConnectionLabelFace::Opposite,
                },
                quarter_turns: l.quarter_turns,
                scale_percent: l.scale_percent,
                composition: match l.composition {
                    CompositionData::Face => ConnectionLabelComposition::Face,
                    CompositionData::Table => ConnectionLabelComposition::Table,
                    CompositionData::Combined => ConnectionLabelComposition::Combined,
                },
                appearance: l.appearance.try_into()?,
                text_appearance: l.text_appearance.try_into()?,
            })?;
        }
        Ok(())
    }
}
pub(crate) fn deserialize<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<LabelsData>, D::Error> {
    LabelsData::deserialize(d).map(Some)
}
