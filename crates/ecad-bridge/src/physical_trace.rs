//! Captured physical trace projection with explicit, attached sheet destinations.
use crate::dto::{Target, Token};
use ecad_app::{ConnectionReport, PhysicalTrace, PhysicalTraceNode, drawing_destinations};
use ecad_domain::Project;
use serde::Serialize;
#[derive(Clone, Debug, Serialize)]
pub(crate) struct LocationRow {
    pub(crate) target: Target,
    pub(crate) sheet: String,
    pub(crate) label: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct MemberRow {
    pub(crate) target: Target,
    pub(crate) label: String,
    pub(crate) detail: String,
    pub(crate) locations: Vec<LocationRow>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct TraceRow {
    pub(crate) mode: &'static str,
    pub(crate) relations: Vec<crate::continuity_trace::RelationRow>,
    pub(crate) project_handle: String,
    pub(crate) revision: Token,
    pub(crate) seed: Target,
    pub(crate) members: Vec<MemberRow>,
}
pub(crate) fn row(project: &Project, trace: &PhysicalTrace, handle: &str) -> TraceRow {
    let report = trace.report();
    TraceRow {
        mode: "physical",
        relations: vec![],
        project_handle: handle.into(),
        revision: report.revision().into(),
        seed: trace.seed().target().into(),
        members: trace
            .members()
            .map(|node| member(project, report, node))
            .collect(),
    }
}

pub(crate) fn member(
    project: &Project,
    report: &ConnectionReport,
    node: PhysicalTraceNode,
) -> MemberRow {
    let terminal_label = |id| {
        let terminal = report.terminal(id).expect("trace terminal");
        format!(
            "{} : {}",
            report.device(terminal.device).expect("owner").designation,
            terminal.number
        )
    };
    let (label, detail) = match node {
        PhysicalTraceNode::Terminal(id) => {
            let t = report.terminal(id).expect("trace terminal");
            (
                terminal_label(id),
                format!("{} attached conductor ends", t.connections.len()),
            )
        }
        PhysicalTraceNode::Conductor(id) => {
            let c = report.conductor(id).expect("trace conductor");
            let ends = c
                .endpoints
                .map(|id| id.map_or_else(|| "Free end".into(), terminal_label));
            let cable = c.cable.map_or_else(String::new, |id| {
                format!(" · Cable {}", report.cable(id).expect("cable").designation)
            });
            (
                c.wire_number
                    .as_ref()
                    .map_or_else(|| "Unnumbered conductor".into(), |n| format!("Wire {n}")),
                format!("A: {} · B: {}{}", ends[0], ends[1], cable),
            )
        }
    };
    let locations = drawing_destinations(project, node.target())
        .into_iter()
        .map(|d| {
            let sheet = project
                .sheets()
                .iter()
                .find(|s| s.id == d.sheet)
                .expect("attached sheet");
            LocationRow {
                target: d.target.into(),
                sheet: d.sheet.to_string(),
                label: format!("{} · {}", sheet.number, sheet.title),
            }
        })
        .collect();
    MemberRow {
        target: node.target().into(),
        label,
        detail,
        locations,
    }
}
