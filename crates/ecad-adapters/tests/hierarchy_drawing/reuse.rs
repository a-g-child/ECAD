//! Repeated pinned occurrences retain independent links and exact drawing references on adoption.
use super::*;
use std::sync::Arc;
fn source(n: u128) -> DefinitionRef {
    DefinitionRef::new(
        DefinitionId::new(7).unwrap(),
        DefinitionRevisionId::new(n).unwrap(),
    )
}
fn revision(n: u128) -> Arc<SubsystemRevision> {
    let mut p = Project::new(ProjectId::new(8).unwrap());
    p.insert_subsystem(Subsystem::new(sub(100), "Module", None).unwrap())
        .unwrap();
    for id in 1..=2 {
        p.insert_device(
            Device::new(
                device(id),
                format!("Device {id} revision {n}"),
                [Terminal::new(terminal(id), "1").unwrap()],
            )
            .unwrap()
            .in_subsystem(sub(100)),
        )
        .unwrap();
    }
    p.insert_port(
        InterfacePort::new(
            port(1),
            sub(100),
            format!("Signal revision {n}"),
            terminal(2),
        )
        .unwrap(),
    )
    .unwrap();
    p.insert_conductor(Conductor::new(
        wire(1),
        Some(terminal(1)),
        Some(terminal(2)),
    ))
    .unwrap();
    p.insert_cable(
        Cable::new(
            cable(1),
            "Local cable",
            CableEndpoint::Device(device(1)),
            CableEndpoint::Device(device(2)),
            [wire(1)],
        )
        .unwrap(),
    )
    .unwrap();
    Arc::new(SubsystemRevision::new(source(n), sub(100), p).unwrap())
}
fn place(s: &mut Session) -> InstanceBinding {
    let ids = RandomIds::instance_ids(
        s.project().definition(source(1)).unwrap(),
        InstanceLimits::default(),
    )
    .unwrap();
    let root = ids.subsystems[&sub(100)];
    let cmds = instance_commands(
        s.project(),
        source(1),
        ids,
        None,
        "Placed",
        InstanceLimits::default(),
    )
    .unwrap();
    s.execute_batch(s.revision(), cmds).unwrap();
    s.project().instance(root).unwrap().clone()
}
#[test]
fn pinned_occurrence_drawings_are_project_owned_and_cannot_link_equal_local_ports_in_different_occurrences()
 {
    let mut p = Project::new(ProjectId::new(1).unwrap());
    p.insert_definition(revision(1)).unwrap();
    p.insert_definition(revision(2)).unwrap();
    let mut s = Session::new(p);
    let a = place(&mut s);
    let b = place(&mut s);
    let mut p = s.project().clone();
    pages(&mut p);
    p.replace_hierarchy_drawings(
        [
            (
                sheet(1),
                Some(HierarchyDrawing {
                    nodes: [
                        (HierarchyNode::Subsystem(a.root()), point(0, 0)),
                        (HierarchyNode::Subsystem(b.root()), point(100000, 0)),
                    ]
                    .into(),
                    details: [(a.root(), sheet(2)), (b.root(), sheet(3))].into(),
                    ..Default::default()
                }),
            ),
            (
                sheet(2),
                Some(HierarchyDrawing {
                    scope: Some(a.root()),
                    nodes: [
                        (
                            HierarchyNode::Device(a.ids().devices[&device(1)]),
                            point(10000, 10000),
                        ),
                        (
                            HierarchyNode::Device(a.ids().devices[&device(2)]),
                            point(100000, 10000),
                        ),
                    ]
                    .into(),
                    cables: [(a.ids().cables[&cable(1)], vec![])].into(),
                    ..Default::default()
                }),
            ),
            (
                sheet(3),
                Some(HierarchyDrawing {
                    scope: Some(b.root()),
                    ..Default::default()
                }),
            ),
        ]
        .into(),
    )
    .unwrap();
    let before = p.clone();
    let mut wrong = p.hierarchy_drawings()[&sheet(1)].clone();
    wrong.continuations.insert(
        a.ids().ports[&port(1)],
        HierarchyContinuation {
            position: point(0, 40000),
            sheet: sheet(3),
            port: b.ids().ports[&port(1)],
        },
    );
    assert!(
        p.replace_hierarchy_drawings([(sheet(1), Some(wrong))].into())
            .is_err()
    );
    assert_eq!(p, before);
    let mut s = Session::new(p);
    let drawings = s.project().hierarchy_drawings().clone();
    let ids = RandomIds::instance_ids(
        s.project().definition(source(2)).unwrap(),
        InstanceLimits::default(),
    )
    .unwrap();
    let plan = adoption_plan(
        s.project(),
        a.root(),
        source(2),
        ids,
        InstanceLimits::default(),
    )
    .unwrap();
    s.execute(s.revision(), plan.command).unwrap();
    assert_eq!(s.project().hierarchy_drawings(), &drawings);
    assert_eq!(s.project().instance(b.root()), Some(&b));
    assert!(
        s.project()
            .port(a.ids().ports[&port(1)])
            .unwrap()
            .name()
            .contains("revision 2")
    );
    assert_eq!(
        decode_project(&encode_project(s.project()).unwrap()).unwrap(),
        *s.project()
    );
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
}
