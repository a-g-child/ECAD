//! Strict cable construction capability: project v26, electrical body v8, library v6.
use crate::ProjectFileError;
use ecad_domain::*;
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CableStructureData {
    pairs: Vec<PairData>,
    shields: Vec<ShieldData>,
    bonds: Vec<BondData>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PairData {
    id: String,
    cores: [String; 2],
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ShieldData {
    id: String,
    cores: Vec<String>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BondData {
    id: String,
    shield: String,
    end: PortEndData,
    terminal: String,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum PortEndData {
    A,
    B,
}
impl From<&CableStructure> for CableStructureData {
    fn from(s: &CableStructure) -> Self {
        Self {
            pairs: s
                .pairs()
                .map(|p| PairData {
                    id: p.id().to_string(),
                    cores: p.cores().map(|c| c.to_string()),
                })
                .collect(),
            shields: s
                .shields()
                .map(|p| ShieldData {
                    id: p.id().to_string(),
                    cores: p.cores().map(|c| c.to_string()).collect(),
                })
                .collect(),
            bonds: s
                .bonds()
                .map(|b| BondData {
                    id: b.id().to_string(),
                    shield: b.shield().to_string(),
                    end: match b.end() {
                        End::A => PortEndData::A,
                        End::B => PortEndData::B,
                    },
                    terminal: b.terminal().to_string(),
                })
                .collect(),
        }
    }
}
impl TryFrom<CableStructureData> for CableStructure {
    type Error = ProjectFileError;
    fn try_from(s: CableStructureData) -> Result<Self, Self::Error> {
        let pairs = s
            .pairs
            .into_iter()
            .map(|p| {
                Ok(CablePair::new(
                    p.id.parse()?,
                    [p.cores[0].parse()?, p.cores[1].parse()?],
                )?)
            })
            .collect::<Result<Vec<_>, ProjectFileError>>()?;
        let shields = s
            .shields
            .into_iter()
            .map(|p| {
                Ok(CableShield::new(
                    p.id.parse()?,
                    p.cores
                        .into_iter()
                        .map(|c| c.parse())
                        .collect::<Result<Vec<_>, _>>()?,
                )?)
            })
            .collect::<Result<Vec<_>, ProjectFileError>>()?;
        let bonds = s
            .bonds
            .into_iter()
            .map(|b| {
                Ok(ScreenBond::new(
                    b.id.parse()?,
                    b.shield.parse()?,
                    match b.end {
                        PortEndData::A => End::A,
                        PortEndData::B => End::B,
                    },
                    b.terminal.parse()?,
                ))
            })
            .collect::<Result<Vec<_>, ProjectFileError>>()?;
        Ok(Self::new(pairs, shields, bonds)?)
    }
}
pub(crate) fn deserialize_structure<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<CableStructureData>, D::Error> {
    CableStructureData::deserialize(d).map(Some)
}
pub(crate) fn project_has_structure(p: &Project) -> bool {
    p.cables().any(|c| !c.structure().is_empty())
        || p.definitions().any(|d| project_has_structure(d.content()))
}
pub(crate) fn body_requires_structure(p: &serde_json::Value) -> bool {
    p["schema_version"].as_u64().is_some_and(|v| v >= 8)
        || p["cables"]
            .as_array()
            .is_some_and(|c| c.iter().any(|c| c.get("structure").is_some()))
}
pub(crate) fn project_requires_structure(p: &serde_json::Value) -> bool {
    // The outer project version is unrelated to the nested electrical body version.
    p["cables"]
        .as_array()
        .is_some_and(|c| c.iter().any(|c| c.get("structure").is_some()))
        || p["definitions"]
            .as_array()
            .is_some_and(|rows| rows.iter().any(|d| body_requires_structure(&d["body"])))
}
