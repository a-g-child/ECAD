//! Strict project v27 sheet-owned hierarchy layouts, independent of electrical bodies.
use crate::ProjectFileError;
use ecad_domain::*;
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct HierarchyData {
    sheet: String,
    scope: Option<String>,
    nodes: Vec<NodeData>,
    cables: Vec<CableData>,
    details: Vec<DetailData>,
    continuations: Vec<LinkData>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct NodeData {
    target: String,
    position: [i64; 2],
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CableData {
    cable: String,
    bends: Vec<[i64; 2]>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DetailData {
    subsystem: String,
    sheet: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LinkData {
    port: String,
    position: [i64; 2],
    sheet: String,
    target_port: String,
}
pub(crate) fn encode(p: &Project) -> Vec<HierarchyData> {
    p.hierarchy_drawings()
        .iter()
        .map(|(sheet, d)| HierarchyData {
            sheet: sheet.to_string(),
            scope: d.scope.map(|s| s.to_string()),
            nodes: d
                .nodes
                .iter()
                .map(|(target, p)| NodeData {
                    target: target.to_string(),
                    position: [p.x, p.y],
                })
                .collect(),
            cables: d
                .cables
                .iter()
                .map(|(c, b)| CableData {
                    cable: c.to_string(),
                    bends: b.iter().map(|p| [p.x, p.y]).collect(),
                })
                .collect(),
            details: d
                .details
                .iter()
                .map(|(s, t)| DetailData {
                    subsystem: s.to_string(),
                    sheet: t.to_string(),
                })
                .collect(),
            continuations: d
                .continuations
                .iter()
                .map(|(port, c)| LinkData {
                    port: port.to_string(),
                    position: [c.position.x, c.position.y],
                    sheet: c.sheet.to_string(),
                    target_port: c.port.to_string(),
                })
                .collect(),
        })
        .collect()
}
pub(crate) fn deserialize<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<Vec<HierarchyData>>, D::Error> {
    Vec::<HierarchyData>::deserialize(d).map(Some)
}
pub(crate) fn install(p: &mut Project, rows: Vec<HierarchyData>) -> Result<(), ProjectFileError> {
    let duplicate = || {
        ProjectFileError::from(ModelError::from(HierarchyDrawingError(
            "Duplicate hierarchy drawing identity".into(),
        )))
    };
    let mut changes = std::collections::BTreeMap::new();
    for row in rows {
        let mut d = HierarchyDrawing {
            scope: row.scope.map(|s| s.parse()).transpose()?,
            ..Default::default()
        };
        for n in row.nodes {
            if d.nodes
                .insert(
                    n.target.parse().map_err(ModelError::from)?,
                    DrawingPoint {
                        x: n.position[0],
                        y: n.position[1],
                    },
                )
                .is_some()
            {
                return Err(duplicate());
            }
        }
        for c in row.cables {
            if d.cables
                .insert(
                    c.cable.parse()?,
                    c.bends
                        .into_iter()
                        .map(|[x, y]| DrawingPoint { x, y })
                        .collect(),
                )
                .is_some()
            {
                return Err(duplicate());
            }
        }
        for c in row.details {
            if d.details
                .insert(c.subsystem.parse()?, c.sheet.parse()?)
                .is_some()
            {
                return Err(duplicate());
            }
        }
        for c in row.continuations {
            if d.continuations
                .insert(
                    c.port.parse()?,
                    HierarchyContinuation {
                        position: DrawingPoint {
                            x: c.position[0],
                            y: c.position[1],
                        },
                        sheet: c.sheet.parse()?,
                        port: c.target_port.parse()?,
                    },
                )
                .is_some()
            {
                return Err(duplicate());
            }
        }
        if changes.insert(row.sheet.parse()?, Some(d)).is_some() {
            return Err(duplicate());
        }
    }
    p.replace_hierarchy_drawings(changes)?;
    Ok(())
}
