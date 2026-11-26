//! Physical graph traversal excludes non-wire continuity and preserves immutable report freshness.
use ecad_app::{Command, PhysicalTrace, PhysicalTraceNode as Node, Session, physical_trace_seed};
use ecad_domain::*;
use std::collections::BTreeSet;
fn t(n: u128) -> TerminalId {
    TerminalId::new(n).unwrap()
}
fn c(n: u128) -> ConductorId {
    ConductorId::new(n).unwrap()
}
fn project() -> Project {
    let mut p = Project::new(ProjectId::new(1).unwrap());
    let device = Device::new(
        DeviceId::new(1).unwrap(),
        "X",
        (1..=6).map(|n| Terminal::new(t(n), n.to_string()).unwrap()),
    )
    .unwrap()
    .with_internal_links([
        InternalLink::new(InternalLinkId::new(1).unwrap(), [t(2), t(5)]).unwrap(),
    ])
    .unwrap();
    p.insert_device(device).unwrap();
    p.insert_terminal_bridge(
        TerminalBridge::new(TerminalBridgeId::new(1).unwrap(), None, [t(3), t(6)]).unwrap(),
    )
    .unwrap();
    for (n, a, b) in [
        (1, Some(1), Some(2)),
        (2, Some(2), Some(3)),
        (3, Some(3), Some(1)),
        (4, Some(2), None),
        (5, Some(5), Some(6)),
        (6, None, None),
    ] {
        p.insert_conductor(Conductor::new(c(n), a.map(t), b.map(t)))
            .unwrap();
    }
    p.insert_cable(
        Cable::new(
            CableId::new(1).unwrap(),
            "W",
            CableEndpoint::Device(DeviceId::new(1).unwrap()),
            CableEndpoint::Device(DeviceId::new(1).unwrap()),
            [c(1), c(5), c(6)],
        )
        .unwrap(),
    )
    .unwrap();
    p
}
#[test]
fn branches_loops_spares_and_non_wire_boundaries_are_explicit_and_read_only() {
    let session = Session::new(project());
    let before = session.project().clone();
    let trace = PhysicalTrace::from_session(&session, Node::Terminal(t(1))).unwrap();
    assert_eq!(
        trace.members().collect::<BTreeSet<_>>(),
        [
            Node::Terminal(t(1)),
            Node::Terminal(t(2)),
            Node::Terminal(t(3)),
            Node::Conductor(c(1)),
            Node::Conductor(c(2)),
            Node::Conductor(c(3)),
            Node::Conductor(c(4))
        ]
        .into_iter()
        .collect()
    );
    assert_eq!(
        trace.report().conductor(c(4)).unwrap().endpoints,
        [Some(t(2)), None]
    );
    assert_eq!(
        PhysicalTrace::from_session(&session, Node::Conductor(c(6)))
            .unwrap()
            .members()
            .collect::<Vec<_>>(),
        [Node::Conductor(c(6))]
    );
    assert_eq!(
        PhysicalTrace::from_session(&session, Node::Terminal(t(4)))
            .unwrap()
            .members()
            .collect::<Vec<_>>(),
        [Node::Terminal(t(4))]
    );
    assert_eq!(session.project(), &before);
    assert_eq!((session.undo_len(), session.redo_len()), (0, 0));
    assert!(
        physical_trace_seed(
            session.project(),
            ObjectRef::Device(DeviceId::new(1).unwrap())
        )
        .is_none()
    );
    assert!(PhysicalTrace::from_session(&session, Node::Conductor(c(99))).is_err());
    assert!(PhysicalTrace::from_session(&session, Node::Terminal(t(99))).is_err());
}
#[test]
fn equal_content_undo_and_reopening_never_revive_a_trace() {
    let mut session = Session::new(project());
    let trace = PhysicalTrace::from_session(&session, Node::Conductor(c(1))).unwrap();
    let before = session.project().clone();
    session
        .execute(
            session.revision(),
            Command::InsertConductor(Conductor::new(c(99), None, None)),
        )
        .unwrap();
    assert!(!trace.is_current(&session));
    session.undo(session.revision()).unwrap();
    assert_eq!(session.project(), &before);
    assert!(!trace.is_current(&session));
    assert!(!trace.is_current(&Session::new(before)));
    assert!(
        PhysicalTrace::from_session(&session, trace.seed())
            .unwrap()
            .is_current(&session)
    );
}
