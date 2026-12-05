//! Deterministic controller/conveyor electrical state and independent sheet-owned diagrams.
use ecad_domain::*;
pub fn sheet(n: u128) -> SheetId {
    SheetId::new(n).unwrap()
}
pub fn sub(n: u128) -> SubsystemId {
    SubsystemId::new(n).unwrap()
}
pub fn device(n: u128) -> DeviceId {
    DeviceId::new(n).unwrap()
}
pub fn terminal(n: u128) -> TerminalId {
    TerminalId::new(n).unwrap()
}
pub fn port(n: u128) -> InterfacePortId {
    InterfacePortId::new(n).unwrap()
}
pub fn cable(n: u128) -> CableId {
    CableId::new(n).unwrap()
}
pub fn wire(n: u128) -> ConductorId {
    ConductorId::new(n).unwrap()
}
pub fn point(x: i64, y: i64) -> DrawingPoint {
    DrawingPoint { x, y }
}
pub fn pages(p: &mut Project) {
    for n in 1..=3 {
        let view = ViewId::new(n).unwrap();
        p.insert_drawing_view(DrawingView {
            id: view,
            name: format!("View {n}"),
            overrides: Default::default(),
        })
        .unwrap();
        p.insert_sheet(
            DrawingSheet {
                id: sheet(n),
                kind: SheetKind::Schematic,
                template: Some(SheetTemplate::StandardV1),
                folder: String::new(),
                inherited_variant: None,
                entries: Default::default(),
                number: n.to_string(),
                title: format!("Sheet {n}"),
                paper: SheetPaper::default(),
                placement: Some(SheetViewPlacement {
                    view,
                    paper_origin: point(20000, 20000),
                    view_origin: point(0, 0),
                    numerator: 1,
                    denominator: 1,
                }),
            },
            (n - 1) as usize,
        )
        .unwrap();
    }
}
pub fn electrical() -> Project {
    let mut p = Project::new(ProjectId::new(1).unwrap());
    for (n, name) in [(10, "Conveyor"), (20, "Conveyor copy")] {
        p.insert_subsystem(Subsystem::new(sub(n), name, None).unwrap())
            .unwrap();
    }
    p.insert_device(
        Device::new(
            device(1),
            "Controller",
            [Terminal::new(terminal(1), "1").unwrap()],
        )
        .unwrap(),
    )
    .unwrap();
    p.insert_device(
        Device::new(
            device(2),
            "Sensor",
            [
                Terminal::new(terminal(2), "1").unwrap(),
                Terminal::new(terminal(22), "2").unwrap(),
            ],
        )
        .unwrap()
        .in_subsystem(sub(10)),
    )
    .unwrap();
    p.insert_device(
        Device::new(
            device(3),
            "Sensor copy",
            [Terminal::new(terminal(3), "1").unwrap()],
        )
        .unwrap()
        .in_subsystem(sub(20)),
    )
    .unwrap();
    for (n, s, t, name) in [
        (1, 10, 2, "Signal"),
        (12, 10, 22, "Spare signal"),
        (2, 20, 3, "Copy signal"),
    ] {
        p.insert_port(InterfacePort::new(port(n), sub(s), name, terminal(t)).unwrap())
            .unwrap();
    }
    p.insert_conductor(Conductor::new(
        wire(1),
        Some(terminal(1)),
        Some(terminal(2)),
    ))
    .unwrap();
    p.insert_conductor(Conductor::new(wire(2), None, None))
        .unwrap();
    p.set_wire_number(wire(1), Some("W001".into())).unwrap();
    p.insert_cable(
        Cable::new(
            cable(1),
            "C1",
            CableEndpoint::Device(device(1)),
            CableEndpoint::Subsystem(sub(10)),
            [wire(1), wire(2)],
        )
        .unwrap(),
    )
    .unwrap();
    p.set_cable_structure(
        cable(1),
        CableStructure::new(
            [CablePair::new(PairId::new(1).unwrap(), [wire(1), wire(2)]).unwrap()],
            [CableShield::new(ShieldId::new(1).unwrap(), [wire(1), wire(2)]).unwrap()],
            [
                ScreenBond::new(
                    ScreenBondId::new(1).unwrap(),
                    ShieldId::new(1).unwrap(),
                    End::A,
                    terminal(1),
                ),
                ScreenBond::new(
                    ScreenBondId::new(2).unwrap(),
                    ShieldId::new(1).unwrap(),
                    End::B,
                    terminal(2),
                ),
            ],
        )
        .unwrap(),
    )
    .unwrap();
    p
}
pub fn fixture() -> Project {
    let mut p = electrical();
    pages(&mut p);
    for (n, t, x) in [(1, 1, 10000), (2, 2, 50000)] {
        p.insert_terminal_anchor(TerminalAnchor {
            label_offset: Default::default(),
            id: AnchorId::new(n).unwrap(),
            view: ViewId::new(2).unwrap(),
            terminal: terminal(t),
            position: point(x, 30000),
        })
        .unwrap();
    }
    p.insert_drawing_route(DrawingRoute {
        id: RouteId::new(1).unwrap(),
        view: ViewId::new(2).unwrap(),
        conductor: wire(1),
        anchors: [
            Some(AnchorId::new(1).unwrap()),
            Some(AnchorId::new(2).unwrap()),
        ],
        points: vec![point(10000, 30000), point(50000, 30000)],
        mode: RouteMode::Orthogonal,
        appearance: Default::default(),
    })
    .unwrap();
    let overview = HierarchyDrawing {
        scope: None,
        nodes: [
            (HierarchyNode::Device(device(1)), point(10000, 20000)),
            (HierarchyNode::Subsystem(sub(10)), point(100000, 20000)),
            (HierarchyNode::Subsystem(sub(20)), point(100000, 80000)),
        ]
        .into(),
        cables: [(cable(1), vec![point(60000, 32000)])].into(),
        details: [(sub(10), sheet(2)), (sub(20), sheet(3))].into(),
        continuations: [(
            port(1),
            HierarchyContinuation {
                position: point(50000, 80000),
                sheet: sheet(2),
                port: port(1),
            },
        )]
        .into(),
    };
    let detail = HierarchyDrawing {
        scope: Some(sub(10)),
        nodes: [(HierarchyNode::Device(device(2)), point(60000, 60000))].into(),
        continuations: [(
            port(1),
            HierarchyContinuation {
                position: point(10000, 60000),
                sheet: sheet(1),
                port: port(1),
            },
        )]
        .into(),
        ..Default::default()
    };
    p.replace_hierarchy_drawings(
        [
            (sheet(1), Some(overview)),
            (sheet(2), Some(detail)),
            (
                sheet(3),
                Some(HierarchyDrawing {
                    scope: Some(sub(20)),
                    ..Default::default()
                }),
            ),
        ]
        .into(),
    )
    .unwrap();
    p
}
