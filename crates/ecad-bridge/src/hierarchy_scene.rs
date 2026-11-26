//! Live hierarchy scene/report projections; labels, interface membership and terminations are never copied.
use ecad_domain::*;
use serde::Serialize;
#[derive(Clone, Debug, Serialize)]
pub(crate) struct HierarchyScene {
    pub sheet: String,
    pub scope: String,
    pub nodes: Vec<Node>,
    pub cables: Vec<CableScene>,
    pub markers: Vec<Marker>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct Node {
    pub key: String,
    pub label: String,
    pub position: [f64; 2],
    pub ports: Vec<Port>,
    pub detail: Option<String>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct Port {
    pub id: String,
    pub label: String,
    pub terminal: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct CableScene {
    pub class: String,
    pub id: String,
    pub label: String,
    pub ends: [String; 2],
    pub points: Vec<[f64; 2]>,
    pub cores: Vec<Core>,
    pub pairs: usize,
    pub screens: usize,
    pub bonds: usize,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct Core {
    pub id: String,
    pub number: Option<String>,
    pub ends: [String; 2],
    pub locations: Vec<Location>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct Location {
    pub sheet: String,
    pub route: String,
    pub label: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct Marker {
    pub id: String,
    pub label: String,
    pub position: [f64; 2],
    pub sheet: String,
}
fn xy(p: DrawingPoint) -> [f64; 2] {
    [p.x as f64 / 1000., p.y as f64 / 1000.]
}
fn end(p: &Project, end: CableEndpoint) -> String {
    match end {
        CableEndpoint::Device(id) => p.device(id).expect("validated").designation().into(),
        CableEndpoint::Subsystem(id) => p.subsystem(id).expect("validated").name().into(),
    }
}
pub(crate) fn scenes(p: &Project) -> Vec<HierarchyScene> {
    p.hierarchy_drawings()
        .iter()
        .map(|(sheet, d)| HierarchyScene {
            sheet: sheet.to_string(),
            scope: d
                .scope
                .map(|s| p.subsystem(s).expect("validated").name().into())
                .unwrap_or_else(|| "Project root".into()),
            nodes: d
                .nodes
                .iter()
                .map(|(node, point)| Node {
                    key: node.to_string(),
                    label: match node {
                        HierarchyNode::Device(id) => {
                            p.device(*id).expect("validated").designation().into()
                        }
                        HierarchyNode::Subsystem(id) => {
                            p.subsystem(*id).expect("validated").name().into()
                        }
                    },
                    position: xy(*point),
                    ports: match node {
                        HierarchyNode::Subsystem(id) => p
                            .ports()
                            .filter(|port| port.subsystem() == *id)
                            .map(|port| Port {
                                id: port.id().to_string(),
                                label: port.name().into(),
                                terminal: port.terminal().to_string(),
                            })
                            .collect(),
                        _ => vec![],
                    },
                    detail: match node {
                        HierarchyNode::Subsystem(id) => d.details.get(id).map(|s| s.to_string()),
                        _ => None,
                    },
                })
                .collect(),
            cables: d
                .cables
                .keys()
                .map(|id| {
                    let c = p.cable(*id).expect("validated");
                    CableScene {
                        class: c.class().into(),
                        id: id.to_string(),
                        label: c.designation().into(),
                        ends: [end(p, c.endpoint(End::A)), end(p, c.endpoint(End::B))],
                        points: p
                            .hierarchy_cable_points(*sheet, *id)
                            .expect("validated")
                            .into_iter()
                            .map(xy)
                            .collect(),
                        cores: c
                            .conductors()
                            .map(|id| {
                                let c = p.conductor(id).expect("validated");
                                Core {
                                    id: id.to_string(),
                                    number: p.wire_number(id).map(str::to_owned),
                                    ends: [c.endpoint(End::A), c.endpoint(End::B)].map(|t| {
                                        t.map(|t| crate::termination_rows::terminal_label(p, t))
                                            .unwrap_or_else(|| "Free".into())
                                    }),
                                    locations: p
                                        .sheets()
                                        .iter()
                                        .flat_map(|s| {
                                            p.drawing()
                                                .conductor_routes(id)
                                                .filter(move |r| {
                                                    s.placement
                                                        .as_ref()
                                                        .is_some_and(|v| v.view == r.view)
                                                })
                                                .map(move |r| Location {
                                                    sheet: s.id.to_string(),
                                                    route: r.id.to_string(),
                                                    label: format!(
                                                        "{} · {} · route {}",
                                                        s.number, s.title, r.id
                                                    ),
                                                })
                                        })
                                        .collect(),
                                }
                            })
                            .collect(),
                        pairs: c.structure().pairs().len(),
                        screens: c.structure().shields().len(),
                        bonds: c.structure().bonds().len(),
                    }
                })
                .collect(),
            markers: d
                .continuations
                .iter()
                .map(|(id, c)| Marker {
                    id: id.to_string(),
                    label: format!(
                        "{} → {}",
                        p.port(*id).expect("validated").name(),
                        p.sheet(c.sheet).expect("validated").number
                    ),
                    position: xy(c.position),
                    sheet: c.sheet.to_string(),
                })
                .collect(),
        })
        .collect()
}
