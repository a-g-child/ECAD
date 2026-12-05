//! Captured hierarchy transport with exact micrometre strings and stable occurrence references.
use crate::BridgeError;
use ecad_app::*;
use ecad_domain::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("hierarchy", e)
}
/// Retained hierarchy authoring and navigation protocol.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum HierarchyRequest {
    /// Capture the current project context.
    Begin {
        /// Original action context.
        context: serde_json::Value,
    },
    /// Revoke the previous proposal before parsing one complete edit.
    Preview {
        /// Captured review identity.
        review: String,
        /// Explicit operation payload.
        edit: serde_json::Value,
    },
    /// Apply only the accepted closed proposal.
    Commit {
        /// Accepted proposal token.
        token: String,
        /// Monotonic input identity.
        input: String,
    },
    /// Release only the matching review.
    Cancel {
        /// Captured review identity.
        review: String,
        /// Monotonic input identity.
        input: String,
    },
    /// Follow one explicit current-model link or real core placement.
    Follow {
        /// Original context including source sheet.
        context: serde_json::Value,
        /// Detail, continuation, or core.
        kind: String,
        /// Occurrence/interface/conductor identity.
        id: String,
        /// Explicit destination for a core placement.
        sheet: Option<String>,
        /// Exact route identity for a core placement.
        route: Option<String>,
        /// Monotonic input identity.
        input: String,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LayoutRow {
    pub sheet: String,
    pub scope: Option<String>,
    pub nodes: Vec<NodeRow>,
    pub cables: Vec<CableRow>,
    pub details: Vec<DetailRow>,
    pub continuations: Vec<LinkRow>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NodeRow {
    pub target: String,
    pub position: [String; 2],
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CableRow {
    pub cable: String,
    pub bends: Vec<[String; 2]>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DetailRow {
    pub subsystem: String,
    pub sheet: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LinkRow {
    pub port: String,
    pub position: [String; 2],
    pub sheet: String,
    pub target_port: String,
}
impl LayoutRow {
    pub fn from_project(p: &Project) -> Vec<Self> {
        p.hierarchy_drawings()
            .iter()
            .map(|(sheet, d)| Self::new(*sheet, d))
            .collect()
    }
    pub fn new(sheet: SheetId, d: &HierarchyDrawing) -> Self {
        Self {
            sheet: sheet.to_string(),
            scope: d.scope.map(|s| s.to_string()),
            nodes: d
                .nodes
                .iter()
                .map(|(n, p)| NodeRow {
                    target: n.to_string(),
                    position: [p.x.to_string(), p.y.to_string()],
                })
                .collect(),
            cables: d
                .cables
                .iter()
                .map(|(c, b)| CableRow {
                    cable: c.to_string(),
                    bends: b
                        .iter()
                        .map(|p| [p.x.to_string(), p.y.to_string()])
                        .collect(),
                })
                .collect(),
            details: d
                .details
                .iter()
                .map(|(s, t)| DetailRow {
                    subsystem: s.to_string(),
                    sheet: t.to_string(),
                })
                .collect(),
            continuations: d
                .continuations
                .iter()
                .map(|(port, c)| LinkRow {
                    port: port.to_string(),
                    position: [c.position.x.to_string(), c.position.y.to_string()],
                    sheet: c.sheet.to_string(),
                    target_port: c.port.to_string(),
                })
                .collect(),
        }
    }
    pub fn parse(self) -> Result<(SheetId, HierarchyDrawing), BridgeError> {
        let duplicate =
            || BridgeError::new("hierarchy", "Duplicate hierarchy representation identity");
        let point = |v: [String; 2]| -> Result<DrawingPoint, BridgeError> {
            Ok(DrawingPoint {
                x: v[0].parse().map_err(error)?,
                y: v[1].parse().map_err(error)?,
            })
        };
        let mut d = HierarchyDrawing {
            scope: self.scope.map(|s| s.parse().map_err(error)).transpose()?,
            ..Default::default()
        };
        for n in self.nodes {
            if d.nodes
                .insert(
                    n.target
                        .parse()
                        .map_err(|e| BridgeError::new("hierarchy", e))?,
                    point(n.position)?,
                )
                .is_some()
            {
                return Err(duplicate());
            }
        }
        for c in self.cables {
            if d.cables
                .insert(
                    c.cable.parse().map_err(error)?,
                    c.bends.into_iter().map(point).collect::<Result<_, _>>()?,
                )
                .is_some()
            {
                return Err(duplicate());
            }
        }
        for c in self.details {
            if d.details
                .insert(
                    c.subsystem.parse().map_err(error)?,
                    c.sheet.parse().map_err(error)?,
                )
                .is_some()
            {
                return Err(duplicate());
            }
        }
        for c in self.continuations {
            if d.continuations
                .insert(
                    c.port.parse().map_err(error)?,
                    HierarchyContinuation {
                        position: point(c.position)?,
                        sheet: c.sheet.parse().map_err(error)?,
                        port: c.target_port.parse().map_err(error)?,
                    },
                )
                .is_some()
            {
                return Err(duplicate());
            }
        }
        Ok((self.sheet.parse().map_err(error)?, d))
    }
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Edit {
    Layout {
        layout: LayoutRow,
    },
    RemoveLayout {
        sheet: String,
    },
    Subsystem {
        name: String,
        parent: Option<String>,
    },
    Port {
        name: String,
        subsystem: String,
        terminal: String,
    },
    RemovePort {
        port: String,
    },
    MoveDevice {
        device: String,
        subsystem: Option<String>,
    },
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct Choice {
    pub id: String,
    pub label: String,
    pub scope: Option<String>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct PortChoice {
    pub id: String,
    pub label: String,
    pub subsystem: String,
    pub terminal: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct SheetChoice {
    pub id: String,
    pub label: String,
    pub schematic: bool,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ReviewRow {
    pub review: String,
    pub token: Option<String>,
    pub selected_object: Option<crate::dto::Target>,
    pub selected_sheet: Option<String>,
    pub new_subsystem: String,
    pub new_port: String,
    pub subsystems: Vec<Choice>,
    pub devices: Vec<Choice>,
    pub terminals: Vec<Choice>,
    pub ports: Vec<PortChoice>,
    pub sheets: Vec<SheetChoice>,
    pub layouts: Vec<LayoutRow>,
    pub candidate: Option<Vec<LayoutRow>>,
    pub summary: Option<String>,
    pub cable_choices: Vec<(String, String)>,
}
pub(crate) struct Review {
    pub context: ActionContext,
    pub row: ReviewRow,
    pub serial: u64,
    pub proposal: Option<HierarchyPreview>,
}
impl Review {
    pub fn key(&self) -> String {
        format!("{}:{}", self.row.review, self.serial)
    }
}
pub(crate) fn layout_edit(row: LayoutRow) -> Result<HierarchyEdit, BridgeError> {
    let (id, d) = row.parse()?;
    Ok(HierarchyEdit::Drawings(BTreeMap::from([(id, Some(d))])))
}
