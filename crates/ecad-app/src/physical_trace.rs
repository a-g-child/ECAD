//! Read-only components of physical conductor attachments; geometry and continuity links add no edges.
use crate::{ConnectionReport, Session};
use ecad_domain::{ConductorId, ModelError, ObjectRef, Project, TerminalId};
use std::collections::{BTreeSet, VecDeque};
/// A real physical trace member, independent of its drawing appearances.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PhysicalTraceNode {
    /// An actual electrical terminal.
    Terminal(TerminalId),
    /// A physical conductor, including a partly or completely free spare.
    Conductor(ConductorId),
}
impl PhysicalTraceNode {
    /// Typed project target for inspection/navigation; names and coordinates are not identities.
    pub fn target(self) -> ObjectRef {
        match self {
            Self::Terminal(id) => ObjectRef::Terminal(id),
            Self::Conductor(id) => ObjectRef::Conductor(id),
        }
    }
}
/// Resolve only explicit terminal/conductor ownership, including real anchor/route representations.
/// Unsupported or missing objects return `None`; no nearest geometry or device-wide join is inferred.
pub fn physical_trace_seed(project: &Project, target: ObjectRef) -> Option<PhysicalTraceNode> {
    match target {
        ObjectRef::Terminal(id) => project
            .terminal_owner(id)
            .map(|_| PhysicalTraceNode::Terminal(id)),
        ObjectRef::Conductor(id) => project
            .conductor(id)
            .map(|_| PhysicalTraceNode::Conductor(id)),
        ObjectRef::Anchor(id) => project
            .drawing()
            .terminal_anchor(id)
            .map(|a| PhysicalTraceNode::Terminal(a.terminal)),
        ObjectRef::Route(id) => project
            .drawing()
            .route(id)
            .map(|r| PhysicalTraceNode::Conductor(r.conductor)),
        _ => None,
    }
}
/// One revision-bound physical component, not a persistent net or a full continuity observation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhysicalTrace {
    seed: PhysicalTraceNode,
    report: ConnectionReport,
    members: BTreeSet<PhysicalTraceNode>,
}
impl PhysicalTrace {
    /// Follow all actual attached ends at every reached terminal, including branches/loops.
    /// Never traverses device ownership, cable membership, bridges, fixed links or drawing overlap.
    /// # Errors
    /// Rejects a seed absent from this session. No document/history/storage changes occur.
    pub fn from_session(session: &Session, seed: PhysicalTraceNode) -> Result<Self, ModelError> {
        let report = ConnectionReport::from_session(session);
        match seed {
            PhysicalTraceNode::Terminal(id) if report.terminal(id).is_none() => {
                return Err(ModelError::MissingTerminal(id));
            }
            PhysicalTraceNode::Conductor(id) if report.conductor(id).is_none() => {
                return Err(ModelError::MissingConductor(id));
            }
            _ => {}
        }
        let mut members = BTreeSet::new();
        let mut queue = VecDeque::from([seed]);
        while let Some(node) = queue.pop_front() {
            if !members.insert(node) {
                continue;
            }
            match node {
                PhysicalTraceNode::Terminal(id) => {
                    for end in &report.terminal(id).expect("trace terminal").connections {
                        queue.push_back(PhysicalTraceNode::Conductor(end.conductor));
                    }
                }
                PhysicalTraceNode::Conductor(id) => {
                    for id in report
                        .conductor(id)
                        .expect("trace conductor")
                        .endpoints
                        .into_iter()
                        .flatten()
                    {
                        queue.push_back(PhysicalTraceNode::Terminal(id));
                    }
                }
            }
        }
        Ok(Self {
            seed,
            report,
            members,
        })
    }
    /// Original canonical physical seed, even when entered from a drawing representation.
    pub fn seed(&self) -> PhysicalTraceNode {
        self.seed
    }
    /// Deterministic typed members; a component is not an ordered path or a net identity.
    pub fn members(&self) -> impl ExactSizeIterator<Item = PhysicalTraceNode> + '_ {
        self.members.iter().copied()
    }
    /// Captured electrical labels, endpoints and exact freshness metadata.
    pub fn report(&self) -> &ConnectionReport {
        &self.report
    }
    /// Edits, equal-content undo/redo and reopening invalidate this observation.
    pub fn is_current(&self, session: &Session) -> bool {
        self.report.is_current(session)
    }
}
