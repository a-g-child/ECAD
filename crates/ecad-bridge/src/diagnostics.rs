//! Typed diagnostic transport with explicit sheet/anchor locations at the captured revision.
use crate::dto::*;
use ecad_app::{DraftDiagnosticKind, ProjectDiagnostics};
use ecad_domain::{End, ObjectRef, Project};
use serde::Serialize;
#[derive(Clone, Debug, Serialize)]
pub(crate) struct DiagnosticLocation {
    pub sheet: String,
    pub label: String,
    pub target: Target,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct DiagnosticRow {
    pub target: Target,
    pub message: String,
    pub kind: &'static str,
    pub free_ends: Vec<&'static str>,
    pub cable: Option<Target>,
    pub locations: Vec<DiagnosticLocation>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct DiagnosticCounts {
    pub unconnected_terminals: String,
    pub free_ends: String,
    pub unterminated_conductors: String,
    pub empty_cables: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct DiagnosticsRow {
    pub revision: Token,
    pub drafts: Vec<DiagnosticRow>,
    pub counts: DiagnosticCounts,
}
pub(crate) fn project_diagnostics(
    project: &Project,
    report: &ProjectDiagnostics,
) -> DiagnosticsRow {
    DiagnosticsRow {
        revision: report.revision.into(),
        counts: DiagnosticCounts {
            unconnected_terminals: report
                .drafts
                .iter()
                .filter(|d| d.kind == DraftDiagnosticKind::UnconnectedTerminal)
                .count()
                .to_string(),
            free_ends: report
                .drafts
                .iter()
                .map(|d| d.free_ends().len())
                .sum::<usize>()
                .to_string(),
            unterminated_conductors: report
                .drafts
                .iter()
                .filter(|d| d.kind == DraftDiagnosticKind::UnterminatedConductor)
                .count()
                .to_string(),
            empty_cables: report
                .drafts
                .iter()
                .filter(|d| d.kind == DraftDiagnosticKind::EmptyCable)
                .count()
                .to_string(),
        },
        drafts: report
            .drafts
            .iter()
            .map(|d| {
                let mut locations = Vec::new();
                for sheet in project.sheets() {
                    let Some(placement) = sheet.placement.as_ref() else {
                        continue;
                    };
                    let view = placement.view;
                    let targets: Vec<ObjectRef> = match d.target {
                        ObjectRef::Terminal(id) => project
                            .drawing()
                            .terminal_anchors()
                            .filter(|a| a.view == view && a.terminal == id)
                            .map(|a| ObjectRef::Anchor(a.id))
                            .collect(),
                        ObjectRef::Conductor(id) => project
                            .drawing()
                            .conductor_routes(id)
                            .filter(|r| r.view == view)
                            .map(|r| ObjectRef::Route(r.id))
                            .collect(),
                        ObjectRef::Cable(id) if project.symbol_cable_link(view, id).is_some() => {
                            vec![ObjectRef::Cable(id)]
                        }
                        _ => vec![],
                    };
                    for target in targets {
                        locations.push(DiagnosticLocation {
                            sheet: sheet.id.to_string(),
                            label: format!("{} · {}", sheet.number, sheet.title),
                            target: target.into(),
                        });
                    }
                }
                DiagnosticRow {
                    target: d.target.into(),
                    message: d.message.clone(),
                    kind: match d.kind {
                        DraftDiagnosticKind::UnconnectedTerminal => "unconnected_terminal",
                        DraftDiagnosticKind::FreeConductorEnd => "free_conductor_end",
                        DraftDiagnosticKind::UnterminatedConductor => "unterminated_conductor",
                        DraftDiagnosticKind::OverviewMismatch => "overview_mismatch",
                        DraftDiagnosticKind::EmptyCable => "empty_cable",
                    },
                    free_ends: d
                        .free_ends()
                        .iter()
                        .map(|end| if *end == End::A { "A" } else { "B" })
                        .collect(),
                    cable: d.cable.map(|id| ObjectRef::Cable(id).into()),
                    locations,
                }
            })
            .collect(),
    }
}
