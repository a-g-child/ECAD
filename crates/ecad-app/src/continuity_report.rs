//! Revision-bound components of declared conductive relations, without net identities.
use crate::{ConnectionReport, Session};
use ecad_domain::{ConductorId, DeviceId, InternalLinkId, TerminalId};
use std::collections::{BTreeMap, BTreeSet};

/// One real member of a continuity component; labels and geometry are never members.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ContinuityNode {
    /// One real screen end; the two ports of a continuous screen are joined.
    ScreenPort {
        /// Actual cable occurrence.
        cable: ecad_domain::CableId,
        /// Cable-local screen identity.
        shield: ecad_domain::ShieldId,
        /// Ordered cable-corresponding end.
        end: ecad_domain::End,
    },
    /// One explicit installed screen bond, distinct from a conductor.
    ScreenBond {
        /// Actual owning cable occurrence.
        cable: ecad_domain::CableId,
        /// Cable-local bond identity.
        bond: ecad_domain::ScreenBondId,
    },
    /// An installed bridge, distinct from physical conductors and internal links.
    TerminalBridge(ecad_domain::TerminalBridgeId),
    /// One real connection point, including an unconnected terminal.
    Terminal(TerminalId),
    /// One physical wire, including a both-free spare.
    Conductor(ConductorId),
    /// One fixed internal link, scoped to its device occurrence.
    InternalLink {
        /// Actual owning occurrence.
        device: DeviceId,
        /// Stable device-local link identity.
        link: InternalLinkId,
    },
}

/// Immutable derived component. Its position/representative is not a persistent net ID.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContinuityGroup {
    members: BTreeSet<ContinuityNode>,
}
impl ContinuityGroup {
    /// Iterate real members in deterministic typed-ID order.
    pub fn members(&self) -> impl ExactSizeIterator<Item = ContinuityNode> + '_ {
        self.members.iter().copied()
    }
}

/// A separate observation of continuity, preserving the underlying physical report.
///
/// Wires connect their actual attached terminals. Fixed links connect only their
/// declared device terminals. Cable membership, device ownership, interface labels
/// and drawing crossings add no edges. Empty cables remain in the physical snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContinuityReport {
    connections: ConnectionReport,
    groups: Vec<ContinuityGroup>,
    membership: BTreeMap<ContinuityNode, usize>,
}
impl ContinuityReport {
    /// Capture deterministic components without changing document/history state.
    /// Uses an iterative graph walk with one vertex per terminal, wire and link;
    /// high-degree links use a star, never all terminal pairs. Maps/sets add logarithmic
    /// lookup costs; no large-project performance guarantee is implied.
    pub fn from_session(session: &Session) -> Self {
        let connections = ConnectionReport::from_session(session);
        let mut adjacency: BTreeMap<ContinuityNode, BTreeSet<ContinuityNode>> = BTreeMap::new();
        for terminal in connections.terminals() {
            adjacency
                .entry(ContinuityNode::Terminal(terminal.id))
                .or_default();
        }
        for wire in connections.conductors() {
            let node = ContinuityNode::Conductor(wire.id);
            adjacency.entry(node).or_default();
            for terminal in wire.endpoints.into_iter().flatten() {
                connect(&mut adjacency, node, ContinuityNode::Terminal(terminal));
            }
        }
        for link in connections.internal_links() {
            let node = ContinuityNode::InternalLink {
                device: link.device,
                link: link.id,
            };
            for terminal in &link.terminals {
                connect(&mut adjacency, node, ContinuityNode::Terminal(*terminal));
            }
        }
        for bridge in connections.terminal_bridges() {
            let node = ContinuityNode::TerminalBridge(bridge.id);
            for terminal in &bridge.terminals {
                connect(&mut adjacency, node, ContinuityNode::Terminal(*terminal));
            }
        }
        for cable in connections.cables() {
            for shield in &cable.structure.shields {
                let port = |end| ContinuityNode::ScreenPort {
                    cable: cable.id,
                    shield: shield.id,
                    end,
                };
                connect(
                    &mut adjacency,
                    port(ecad_domain::End::A),
                    port(ecad_domain::End::B),
                );
            }
            for bond in &cable.structure.bonds {
                let node = ContinuityNode::ScreenBond {
                    cable: cable.id,
                    bond: bond.id,
                };
                connect(
                    &mut adjacency,
                    node,
                    ContinuityNode::ScreenPort {
                        cable: cable.id,
                        shield: bond.shield,
                        end: bond.end,
                    },
                );
                connect(
                    &mut adjacency,
                    node,
                    ContinuityNode::Terminal(bond.terminal),
                );
            }
        }
        let mut membership = BTreeMap::new();
        let mut groups = Vec::new();
        for start in adjacency.keys().copied() {
            if membership.contains_key(&start) {
                continue;
            }
            let index = groups.len();
            let mut members = BTreeSet::new();
            let mut pending = vec![start];
            membership.insert(start, index);
            while let Some(node) = pending.pop() {
                members.insert(node);
                for next in &adjacency[&node] {
                    if let std::collections::btree_map::Entry::Vacant(entry) =
                        membership.entry(*next)
                    {
                        entry.insert(index);
                        pending.push(*next);
                    }
                }
            }
            groups.push(ContinuityGroup { members });
        }
        Self {
            connections,
            groups,
            membership,
        }
    }
    /// Actual physical objects and explicit relations at this observation's revision.
    /// Endpoint A/B multiplicity and every link's full membership remain available,
    /// allowing a consumer to explain connectivity without inventing remote endpoints.
    pub fn connections(&self) -> &ConnectionReport {
        &self.connections
    }
    /// Check freshness, including session epoch and equal-content undo/reopen changes.
    pub fn is_current(&self, session: &Session) -> bool {
        self.connections.is_current(session)
    }
    /// Iterate components ordered by each component's smallest typed member.
    pub fn groups(&self) -> impl ExactSizeIterator<Item = &ContinuityGroup> {
        self.groups.iter()
    }
    /// Find a real member's component; missing identities are distinct from isolated ones.
    pub fn group(&self, node: ContinuityNode) -> Option<&ContinuityGroup> {
        self.membership.get(&node).map(|index| &self.groups[*index])
    }
    /// Whether two existing members share declared continuity. Missing IDs return false.
    pub fn connected(&self, a: ContinuityNode, b: ContinuityNode) -> bool {
        self.membership
            .get(&a)
            .is_some_and(|index| self.membership.get(&b) == Some(index))
    }
}
fn connect(
    adjacency: &mut BTreeMap<ContinuityNode, BTreeSet<ContinuityNode>>,
    a: ContinuityNode,
    b: ContinuityNode,
) {
    adjacency.entry(a).or_default().insert(b);
    adjacency.entry(b).or_default().insert(a);
}
