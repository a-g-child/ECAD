//! Explicit non-wire relationships; composite IDs never masquerade as addressable object targets.
use crate::{
    dto::Target,
    physical_trace::{self, MemberRow, TraceRow},
};
use ecad_app::{ContinuityNode as Node, ContinuityTrace, PhysicalTraceNode};
use ecad_domain::{ObjectRef, Project};
use serde::Serialize;
#[derive(Clone, Debug, Serialize)]
pub(crate) struct RelationRow {
    key: String,
    kind: &'static str,
    label: String,
    detail: String,
    participants: Vec<MemberRow>,
}
pub(crate) fn row(project: &Project, trace: &ContinuityTrace, handle: &str) -> TraceRow {
    let report = trace.report().connections();
    let terminal = |id| physical_trace::member(project, report, PhysicalTraceNode::Terminal(id));
    let cable_row = |id| MemberRow {
        target: Target::from(ObjectRef::Cable(id)),
        label: report.cable(id).expect("trace cable").designation.clone(),
        detail: "Owning cable".into(),
        locations: vec![],
    };
    let mut members = Vec::new();
    let mut relations = Vec::new();
    for node in trace.group().members() {
        let (key, kind, label, detail, participants) = match node {
            Node::Terminal(id) => {
                members.push(terminal(id));
                continue;
            }
            Node::Conductor(id) => {
                members.push(physical_trace::member(
                    project,
                    report,
                    PhysicalTraceNode::Conductor(id),
                ));
                continue;
            }
            Node::TerminalBridge(id) => {
                let bridge = report.terminal_bridge(id).expect("trace bridge");
                (
                    id.to_string(),
                    "terminal_bridge",
                    "Terminal bridge".into(),
                    "Installed bridge joining every listed terminal; not a physical wire.".into(),
                    bridge.terminals.iter().copied().map(terminal).collect(),
                )
            }
            Node::InternalLink { device, link } => {
                let relation = report
                    .internal_link(device, link)
                    .expect("trace fixed link");
                (
                    format!("{device}/{link}"),
                    "internal_link",
                    format!(
                        "Fixed internal link · {}",
                        report.device(device).expect("owner").designation
                    ),
                    "Declared device-local continuity; terminals remain independently identified."
                        .into(),
                    relation.terminals.iter().copied().map(terminal).collect(),
                )
            }
            Node::ScreenPort { cable, shield, end } => (
                format!("{cable}/{shield}/{end:?}"),
                "screen_port",
                format!("Continuous screen · end {end:?}"),
                format!(
                    "Screen {shield}: ends A and B share declared continuity. Covered cores are not connected by screen coverage."
                ),
                vec![cable_row(cable)],
            ),
            Node::ScreenBond { cable, bond } => {
                let b = report
                    .cable(cable)
                    .expect("owner")
                    .structure
                    .bonds
                    .iter()
                    .find(|b| b.id == bond)
                    .expect("trace bond");
                (
                    format!("{cable}/{bond}"),
                    "screen_bond",
                    "Screen bond".into(),
                    format!(
                        "Screen {} · end {:?} bonded to the listed terminal; not a conductor.",
                        b.shield, b.end
                    ),
                    vec![cable_row(cable), terminal(b.terminal)],
                )
            }
        };
        relations.push(RelationRow {
            key: format!("{kind}:{key}"),
            kind,
            label,
            detail,
            participants,
        });
    }
    TraceRow {
        mode: "continuity",
        relations,
        project_handle: handle.into(),
        revision: report.revision().into(),
        seed: trace.seed().target().into(),
        members,
    }
}
