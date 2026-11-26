//! Selected continuity observations retain a canonical physical seed and typed non-wire relations.
use crate::{ContinuityGroup, ContinuityNode, ContinuityReport, PhysicalTraceNode, Session};
use ecad_domain::ModelError;
/// One captured component of declared continuity, not a persistent net or simulation result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContinuityTrace {
    seed: PhysicalTraceNode,
    report: ContinuityReport,
}
impl ContinuityTrace {
    /// Follow declared continuity from a real terminal or conductor.
    /// # Errors
    /// Rejects missing seeds. Does not change topology, document history or storage.
    pub fn from_session(session: &Session, seed: PhysicalTraceNode) -> Result<Self, ModelError> {
        let report = ContinuityReport::from_session(session);
        let node = match seed {
            PhysicalTraceNode::Terminal(id) => ContinuityNode::Terminal(id),
            PhysicalTraceNode::Conductor(id) => ContinuityNode::Conductor(id),
        };
        if report.group(node).is_none() {
            return Err(match seed {
                PhysicalTraceNode::Terminal(id) => ModelError::MissingTerminal(id),
                PhysicalTraceNode::Conductor(id) => ModelError::MissingConductor(id),
            });
        }
        Ok(Self { seed, report })
    }
    /// Original physical identity; refreshing never substitutes the current selection.
    pub fn seed(&self) -> PhysicalTraceNode {
        self.seed
    }
    /// All typed members, including bridges, fixed links and screen ports/bonds.
    pub fn group(&self) -> &ContinuityGroup {
        let node = match self.seed {
            PhysicalTraceNode::Terminal(id) => ContinuityNode::Terminal(id),
            PhysicalTraceNode::Conductor(id) => ContinuityNode::Conductor(id),
        };
        self.report.group(node).expect("validated trace seed")
    }
    /// Captured report explains every relationship without inventing conductor endpoints.
    pub fn report(&self) -> &ContinuityReport {
        &self.report
    }
    /// Undo, reopening and all document edits invalidate the captured observation.
    pub fn is_current(&self, session: &Session) -> bool {
        self.report.is_current(session)
    }
}
