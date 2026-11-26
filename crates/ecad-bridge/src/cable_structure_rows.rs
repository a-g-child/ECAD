//! Cable review transport distinct from disk records; IDs and end keys remain exact strings.
use crate::BridgeError;
use ecad_domain::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CableStructureRow {
    pub pairs: Vec<PairRow>,
    pub shields: Vec<ShieldRow>,
    pub bonds: Vec<BondRow>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PairRow {
    pub id: String,
    pub cores: [String; 2],
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ShieldRow {
    pub id: String,
    pub cores: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BondRow {
    pub id: String,
    pub shield: String,
    pub end: String,
    pub terminal: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct StructureIds {
    pub pairs: Vec<String>,
    pub shields: Vec<String>,
    pub bonds: Vec<String>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct StructureTerminal {
    pub id: String,
    pub label: String,
    pub endpoints: Vec<String>,
}
impl From<&CableStructure> for CableStructureRow {
    fn from(s: &CableStructure) -> Self {
        Self {
            pairs: s
                .pairs()
                .map(|p| PairRow {
                    id: p.id().to_string(),
                    cores: p.cores().map(|c| c.to_string()),
                })
                .collect(),
            shields: s
                .shields()
                .map(|s| ShieldRow {
                    id: s.id().to_string(),
                    cores: s.cores().map(|c| c.to_string()).collect(),
                })
                .collect(),
            bonds: s
                .bonds()
                .map(|b| BondRow {
                    id: b.id().to_string(),
                    shield: b.shield().to_string(),
                    end: match b.end() {
                        End::A => "a",
                        End::B => "b",
                    }
                    .into(),
                    terminal: b.terminal().to_string(),
                })
                .collect(),
        }
    }
}
impl TryFrom<CableStructureRow> for CableStructure {
    type Error = BridgeError;
    fn try_from(s: CableStructureRow) -> Result<Self, Self::Error> {
        let error = |e| BridgeError::new("cables", e);
        let pairs = s
            .pairs
            .into_iter()
            .map(|p| {
                CablePair::new(
                    p.id.parse().map_err(error)?,
                    [
                        p.cores[0].parse().map_err(error)?,
                        p.cores[1].parse().map_err(error)?,
                    ],
                )
                .map_err(|e| BridgeError::new("cables", e))
            })
            .collect::<Result<Vec<_>, BridgeError>>()?;
        let shields = s
            .shields
            .into_iter()
            .map(|s| {
                CableShield::new(
                    s.id.parse().map_err(error)?,
                    s.cores
                        .into_iter()
                        .map(|c| c.parse().map_err(error))
                        .collect::<Result<Vec<_>, _>>()?,
                )
                .map_err(|e| BridgeError::new("cables", e))
            })
            .collect::<Result<Vec<_>, BridgeError>>()?;
        let bonds = s
            .bonds
            .into_iter()
            .map(|b| {
                Ok(ScreenBond::new(
                    b.id.parse().map_err(error)?,
                    b.shield.parse().map_err(error)?,
                    match b.end.as_str() {
                        "a" => End::A,
                        "b" => End::B,
                        _ => return Err(BridgeError::new("cables", "Choose screen end A or B")),
                    },
                    b.terminal.parse().map_err(error)?,
                ))
            })
            .collect::<Result<Vec<_>, BridgeError>>()?;
        Self::new(pairs, shields, bonds).map_err(|e| BridgeError::new("cables", e))
    }
}
/// Capture a bounded fresh identity pool, checking collisions before exposing it to the UI.
pub(crate) fn identity_pool(p: &Project) -> Result<StructureIds, BridgeError> {
    let mut ids = StructureIds {
        pairs: vec![],
        shields: vec![],
        bonds: vec![],
    };
    for _ in 0..32 {
        let pair = ecad_adapters::RandomIds::pair().map_err(|e| BridgeError::new("cables", e))?;
        let shield =
            ecad_adapters::RandomIds::shield().map_err(|e| BridgeError::new("cables", e))?;
        let bond =
            ecad_adapters::RandomIds::screen_bond().map_err(|e| BridgeError::new("cables", e))?;
        if p.cables().any(|c| {
            c.structure().pairs().any(|v| v.id() == pair)
                || c.structure().shields().any(|v| v.id() == shield)
                || c.structure().bonds().any(|v| v.id() == bond)
        }) || ids.pairs.contains(&pair.to_string())
            || ids.shields.contains(&shield.to_string())
            || ids.bonds.contains(&bond.to_string())
        {
            return Err(BridgeError::new(
                "cables",
                "Structure identity collision; start a fresh review",
            ));
        }
        ids.pairs.push(pair.to_string());
        ids.shields.push(shield.to_string());
        ids.bonds.push(bond.to_string());
    }
    Ok(ids)
}
pub(crate) fn check_ids(
    proposed: &CableStructureRow,
    old: &CableStructureRow,
    pool: &StructureIds,
) -> Result<(), BridgeError> {
    if proposed
        .pairs
        .iter()
        .any(|v| !old.pairs.iter().any(|o| o.id == v.id) && !pool.pairs.contains(&v.id))
        || proposed
            .shields
            .iter()
            .any(|v| !old.shields.iter().any(|o| o.id == v.id) && !pool.shields.contains(&v.id))
        || proposed
            .bonds
            .iter()
            .any(|v| !old.bonds.iter().any(|o| o.id == v.id) && !pool.bonds.contains(&v.id))
    {
        return Err(BridgeError::new(
            "cables",
            "Choose captured structure identities",
        ));
    }
    Ok(())
}
