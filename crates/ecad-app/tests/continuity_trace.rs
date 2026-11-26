//! Selected declared continuity preserves typed relationships and observation freshness.
use ecad_app::{
    Command, ContinuityNode as Node, ContinuityTrace, PhysicalTrace, PhysicalTraceNode as Seed,
    Session,
};
use ecad_domain::*;
fn t(n: u128) -> TerminalId {
    TerminalId::new(n).unwrap()
}
fn c(n: u128) -> ConductorId {
    ConductorId::new(n).unwrap()
}
fn fixture() -> Project {
    let mut p = Project::new(ProjectId::new(1).unwrap());
    let device = DeviceId::new(1).unwrap();
    p.insert_device(
        Device::new(
            device,
            "X",
            (1..=6).map(|n| Terminal::new(t(n), n.to_string()).unwrap()),
        )
        .unwrap()
        .with_internal_links([
            InternalLink::new(InternalLinkId::new(1).unwrap(), [t(1), t(2)]).unwrap(),
        ])
        .unwrap(),
    )
    .unwrap();
    p.insert_terminal_bridge(
        TerminalBridge::new(TerminalBridgeId::new(1).unwrap(), None, [t(2), t(3)]).unwrap(),
    )
    .unwrap();
    p.insert_conductor(Conductor::new(c(1), None, None))
        .unwrap();
    p.insert_conductor(Conductor::new(c(2), Some(t(5)), Some(t(6))))
        .unwrap();
    let structure = CableStructure::new(
        [],
        [CableShield::new(ShieldId::new(1).unwrap(), [c(1)]).unwrap()],
        [
            ScreenBond::new(
                ScreenBondId::new(1).unwrap(),
                ShieldId::new(1).unwrap(),
                End::A,
                t(3),
            ),
            ScreenBond::new(
                ScreenBondId::new(2).unwrap(),
                ShieldId::new(1).unwrap(),
                End::B,
                t(5),
            ),
        ],
    )
    .unwrap();
    p.insert_cable(
        Cable::new(
            CableId::new(1).unwrap(),
            "W",
            CableEndpoint::Device(device),
            CableEndpoint::Device(device),
            [c(1)],
        )
        .unwrap()
        .with_structure(structure)
        .unwrap(),
    )
    .unwrap();
    p
}
#[test]
fn follows_links_bridges_and_bonds_but_never_joins_covered_cores_or_device_ownership() {
    let session = Session::new(fixture());
    let before = session.project().clone();
    let trace = ContinuityTrace::from_session(&session, Seed::Terminal(t(1))).unwrap();
    let members: Vec<_> = trace.group().members().collect();
    assert_eq!(members.len(), 12);
    for member in [
        Node::Terminal(t(1)),
        Node::Terminal(t(2)),
        Node::Terminal(t(3)),
        Node::Terminal(t(5)),
        Node::Terminal(t(6)),
        Node::Conductor(c(2)),
        Node::TerminalBridge(TerminalBridgeId::new(1).unwrap()),
        Node::InternalLink {
            device: DeviceId::new(1).unwrap(),
            link: InternalLinkId::new(1).unwrap(),
        },
    ] {
        assert!(members.contains(&member));
    }
    assert_eq!(
        members
            .iter()
            .filter(|n| matches!(n, Node::ScreenPort { .. }))
            .count(),
        2
    );
    assert_eq!(
        members
            .iter()
            .filter(|n| matches!(n, Node::ScreenBond { .. }))
            .count(),
        2
    );
    assert!(!members.contains(&Node::Conductor(c(1))));
    assert!(!members.contains(&Node::Terminal(t(4))));
    assert_eq!(
        PhysicalTrace::from_session(&session, trace.seed())
            .unwrap()
            .members()
            .len(),
        1
    );
    assert_eq!(
        ContinuityTrace::from_session(&session, Seed::Conductor(c(1)))
            .unwrap()
            .group()
            .members()
            .len(),
        1
    );
    assert_eq!(session.project(), &before);
    assert_eq!((session.undo_len(), session.redo_len()), (0, 0));
}
#[test]
fn missing_seeds_fail_and_undo_reopening_never_revive_observations() {
    let mut session = Session::new(fixture());
    for seed in [Seed::Terminal(t(99)), Seed::Conductor(c(99))] {
        assert!(ContinuityTrace::from_session(&session, seed).is_err());
    }
    let trace = ContinuityTrace::from_session(&session, Seed::Terminal(t(1))).unwrap();
    session
        .execute(
            session.revision(),
            Command::InsertConductor(Conductor::new(c(99), None, None)),
        )
        .unwrap();
    assert!(!trace.is_current(&session));
    session.undo(session.revision()).unwrap();
    assert!(!trace.is_current(&session));
    assert!(!trace.is_current(&Session::new(session.project().clone())));
    assert!(
        ContinuityTrace::from_session(&session, trace.seed())
            .unwrap()
            .is_current(&session)
    );
}
