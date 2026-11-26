//! Read-only electrical draft completeness. Invalid references remain rejected model errors.
use crate::{ConnectionReport, Revision, Session};
use ecad_domain::{CableId, End, ObjectRef};
/// Derived completeness category; none of these valid states is an electrical-rule error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftDiagnosticKind {
    /// A real terminal has no attached conductor ends.
    UnconnectedTerminal,
    /// Exactly one ordered conductor end is free.
    FreeConductorEnd,
    /// Both ends are free: a spare or unfinished conductor, counted once as a physical object.
    UnterminatedConductor,
    /// An existing cable grouping has no member conductors.
    EmptyCable,
}
/// Valid draft information, independent of how many drawings display the object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftDiagnostic {
    /// Actual occurrence/terminal/conductor/cable identity for navigation.
    pub target: ObjectRef,
    /// Structured derived category; never inferred from message text by consumers.
    pub kind: DraftDiagnosticKind,
    /// The single incomplete end, or None for a terminal, empty cable or both-free conductor.
    pub end: Option<End>,
    /// Actual cable membership, including the cable itself for an empty grouping.
    pub cable: Option<CableId>,
    /// Captured readable description; labels never establish object identity.
    pub message: String,
}
impl DraftDiagnostic {
    /// Every free ordered end represented by this row; both-free rows retain A and B explicitly.
    pub fn free_ends(&self) -> &[End] {
        if self.kind == DraftDiagnosticKind::UnterminatedConductor {
            &[End::A, End::B]
        } else {
            self.end.as_slice()
        }
    }
}
/// Revision-bound information; building it changes neither project nor session history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectDiagnostics {
    /// Original runtime session/revision; undo/reopen also invalidate navigation.
    pub revision: Revision,
    /// Deterministic terminal order, conductor order, then empty-cable order.
    pub drafts: Vec<DraftDiagnostic>,
}
impl ProjectDiagnostics {
    /// Inspect actual electrical objects; bundled source definitions and drawing copies add no objects.
    /// Both-free conductors have one row carrying both ends. Empty cables remain visible independently.
    pub fn from_session(session: &Session) -> Self {
        let report = ConnectionReport::from_session(session);
        let mut drafts = Vec::new();
        for terminal in report.terminals().filter(|t| t.connections.is_empty()) {
            let device = report
                .device(terminal.device)
                .expect("validated report owner");
            drafts.push(DraftDiagnostic {
                target: ObjectRef::Terminal(terminal.id),
                kind: DraftDiagnosticKind::UnconnectedTerminal,
                end: None,
                cable: None,
                message: format!(
                    "{} : {} is unconnected",
                    device.designation, terminal.number
                ),
            });
        }
        for conductor in report.conductors() {
            let label = match conductor.cable {
                Some(id) => {
                    let cable = report.cable(id).expect("validated conductor membership");
                    format!(
                        "Core {} in cable {} ({})",
                        conductor.id, cable.designation, cable.id
                    )
                }
                None => format!("Conductor {}", conductor.id),
            };
            if conductor.endpoints == [None, None] {
                drafts.push(DraftDiagnostic {
                    target: ObjectRef::Conductor(conductor.id),
                    kind: DraftDiagnosticKind::UnterminatedConductor,
                    end: None,
                    cable: conductor.cable,
                    message: format!("{label} has both ends free (spare or unfinished)"),
                });
            } else {
                for (index, end) in [End::A, End::B].into_iter().enumerate() {
                    if conductor.endpoints[index].is_none() {
                        drafts.push(DraftDiagnostic {
                            target: ObjectRef::Conductor(conductor.id),
                            kind: DraftDiagnosticKind::FreeConductorEnd,
                            end: Some(end),
                            cable: conductor.cable,
                            message: format!("{label} end {end:?} is free"),
                        });
                    }
                }
            }
        }
        for cable in report.cables().filter(|c| c.conductors.is_empty()) {
            drafts.push(DraftDiagnostic {
                target: ObjectRef::Cable(cable.id),
                kind: DraftDiagnosticKind::EmptyCable,
                end: None,
                cable: Some(cable.id),
                message: format!(
                    "Cable {} ({}) has no conductors",
                    cable.designation, cable.id
                ),
            });
        }
        Self {
            revision: report.revision(),
            drafts,
        }
    }
}
