//! Exact editable schematic profile transport, distinct from immutable model and persistence DTOs.
use crate::connection_label_rows::{error, point, profile_key, profile_ref};
use ecad_domain::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ContactRow {
    pub id: String,
    pub identifier: String,
    pub position: [String; 2],
    pub radius: String,
    pub kind: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ProfileRow {
    pub key: String,
    pub name: String,
    pub source: String,
    pub reference_face: String,
    pub contacts: Vec<ContactRow>,
    pub outlines: Vec<Vec<[String; 2]>>,
    pub opposite: Option<OppositeRow>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OppositeRow {
    pub positions: Vec<(String, [String; 2])>,
    pub outlines: Vec<Vec<[String; 2]>>,
}
fn paths(v: &[Vec<DrawingPoint>]) -> Vec<Vec<[String; 2]>> {
    v.iter()
        .map(|p| {
            p.iter()
                .map(|p| [p.x.to_string(), p.y.to_string()])
                .collect()
        })
        .collect()
}
impl From<&ConnectorProfile> for ProfileRow {
    fn from(p: &ConnectorProfile) -> Self {
        let c = p.content();
        Self {
            key: profile_key(c.reference),
            name: c.name.clone(),
            source: c.source.clone(),
            reference_face: match c.reference_face {
                ConnectorFace::Mating => "mating",
                ConnectorFace::Wiring => "wiring",
                ConnectorFace::Front => "front",
                ConnectorFace::Rear => "rear",
            }
            .into(),
            contacts: c
                .contacts
                .iter()
                .map(|c| ContactRow {
                    id: c.id.to_string(),
                    identifier: c.identifier.clone(),
                    position: [c.position.x.to_string(), c.position.y.to_string()],
                    radius: c.radius.micrometres().to_string(),
                    kind: match c.kind {
                        ContactKind::Generic => "generic",
                        ContactKind::Pin => "pin",
                        ContactKind::Socket => "socket",
                    }
                    .into(),
                })
                .collect(),
            outlines: paths(&c.outlines),
            opposite: c.opposite.as_ref().map(|o| OppositeRow {
                positions: o
                    .positions
                    .iter()
                    .map(|(c, p)| (c.to_string(), [p.x.to_string(), p.y.to_string()]))
                    .collect(),
                outlines: paths(&o.outlines),
            }),
        }
    }
}
impl ProfileRow {
    pub fn parse(self) -> Result<ConnectorProfile, crate::BridgeError> {
        let parse_paths = |v: Vec<Vec<[String; 2]>>| {
            v.into_iter()
                .map(|v| v.into_iter().map(point).collect())
                .collect::<Result<Vec<_>, _>>()
        };
        let opposite = self
            .opposite
            .map(|o| {
                let mut positions = std::collections::BTreeMap::new();
                for (c, p) in o.positions {
                    if positions
                        .insert(c.parse().map_err(error)?, point(p)?)
                        .is_some()
                    {
                        return Err(error("Duplicate opposite contact"));
                    }
                }
                Ok(ConnectorOppositeFace {
                    positions,
                    outlines: parse_paths(o.outlines)?,
                })
            })
            .transpose()?;
        let contacts = self
            .contacts
            .into_iter()
            .map(|c| {
                Ok(ConnectorContact {
                    id: c.id.parse().map_err(error)?,
                    identifier: c.identifier,
                    position: point(c.position)?,
                    radius: DrawingLength::new(c.radius.parse().map_err(error)?).map_err(error)?,
                    kind: match c.kind.as_str() {
                        "generic" => ContactKind::Generic,
                        "pin" => ContactKind::Pin,
                        "socket" => ContactKind::Socket,
                        _ => return Err(error("Unsupported contact type")),
                    },
                })
            })
            .collect::<Result<Vec<_>, crate::BridgeError>>()?;
        ConnectorProfile::new(ConnectorProfileContent {
            reference: profile_ref(&self.key)?,
            name: self.name,
            source: self.source,
            reference_face: match self.reference_face.as_str() {
                "mating" => ConnectorFace::Mating,
                "wiring" => ConnectorFace::Wiring,
                "front" => ConnectorFace::Front,
                "rear" => ConnectorFace::Rear,
                _ => return Err(error("Unsupported reference face")),
            },
            contacts,
            outlines: parse_paths(self.outlines)?,
            opposite,
        })
        .map_err(error)
    }
}
