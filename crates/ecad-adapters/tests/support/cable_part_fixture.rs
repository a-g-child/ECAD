//! Fictional cable data with attached, partially free and spare cores, duplicate-coverage screens.
use ecad_domain::*;
use std::sync::Arc;
pub fn wire(n: u128) -> ConductorId {
    ConductorId::new(n).unwrap()
}
pub fn core(n: u128) -> PartCoreId {
    PartCoreId::new(n).unwrap()
}
pub fn cable(n: u128) -> CableId {
    CableId::new(n).unwrap()
}
pub fn terminal(n: u128) -> TerminalId {
    TerminalId::new(n).unwrap()
}
pub fn reference() -> ManufacturerPartRef {
    ManufacturerPartRef {
        definition: ManufacturerPartId::new(5).unwrap(),
        revision: ManufacturerPartRevisionId::new(1).unwrap(),
    }
}
pub fn area() -> NominalArea {
    NominalArea::parse_mm2("0.75").unwrap()
}
pub fn structure() -> CableStructure {
    CableStructure::new(
        [CablePair::new(PairId::new(1).unwrap(), [wire(1), wire(2)]).unwrap()],
        (1..=2).map(|n| {
            CableShield::new(ShieldId::new(n).unwrap(), [wire(1), wire(2), wire(3)]).unwrap()
        }),
        [
            ScreenBond::new(
                ScreenBondId::new(1).unwrap(),
                ShieldId::new(1).unwrap(),
                End::A,
                terminal(11),
            ),
            ScreenBond::new(
                ScreenBondId::new(2).unwrap(),
                ShieldId::new(1).unwrap(),
                End::B,
                terminal(21),
            ),
        ],
    )
    .unwrap()
}
pub fn project() -> Project {
    let mut p = Project::new(ProjectId::new(1).unwrap());
    for n in 1..=2 {
        p.insert_device(
            Device::new(
                DeviceId::new(n).unwrap(),
                format!("D{n}"),
                (1..=3).map(|i| Terminal::new(terminal(n * 10 + i), i.to_string()).unwrap()),
            )
            .unwrap(),
        )
        .unwrap();
    }
    for n in 1..=4 {
        p.insert_conductor(
            Conductor::new(
                wire(n),
                if n <= 2 { Some(terminal(10 + n)) } else { None },
                if n == 1 { Some(terminal(21)) } else { None },
            )
            .with_physical(ConductorPhysical {
                core_mark: Some(CoreMark::new(format!("M{}", 4 - n)).unwrap()),
                colours: Some(PhysicalColours::new(vec!["blue".into()]).unwrap()),
                nominal_area: Some(area()),
            }),
        )
        .unwrap();
    }
    p.set_wire_number(wire(1), Some("W1".into())).unwrap();
    for n in 1..=2 {
        let c = Cable::new(
            cable(n),
            format!("C{n}"),
            CableEndpoint::Device(DeviceId::new(1).unwrap()),
            CableEndpoint::Device(DeviceId::new(2).unwrap()),
            if n == 1 {
                vec![wire(1), wire(2), wire(3)]
            } else {
                vec![]
            },
        )
        .unwrap();
        p.insert_cable(if n == 1 {
            c.with_structure(structure()).unwrap()
        } else {
            c
        })
        .unwrap();
    }
    p
}
pub fn part() -> Arc<CablePart> {
    Arc::new(
        CablePart::new(CablePartContent {
            reference: reference(),
            manufacturer: "Fictional, \"cable\" maker".into(),
            order_code: "CABLE-TEST-ONLY".into(),
            description: "Fictional declaration, no engineering assertions".into(),
            source: "Local test declaration".into(),
            cores: (101..=103)
                .map(|n| CablePartCore {
                    id: core(n),
                    designation: format!("P{n}"),
                    roles: [TerminalRole::Signal].into(),
                    max_voltage_mv: Some(24000),
                    max_current_ma: Some(1000),
                    nominal_area: Some(area()),
                })
                .collect(),
            construction: Some(CablePartConstruction {
                pairs: vec![[core(102), core(101)]],
                screens: vec![
                    [core(101), core(102), core(103)].into(),
                    [core(101), core(102), core(103)].into(),
                ],
            }),
        })
        .unwrap(),
    )
}
pub fn state() -> CablePartState {
    CablePartState {
        requirements: (1..=3)
            .map(|n| {
                (
                    wire(n),
                    CoreRequirement {
                        role: Some(TerminalRole::Signal),
                        voltage_mv: Some(24000),
                        current_ma: Some(1000),
                    },
                )
            })
            .collect(),
        assignment: Some(CablePartAssignment {
            part: reference(),
            cores: [
                (core(101), wire(2)),
                (core(102), wire(1)),
                (core(103), wire(3)),
            ]
            .into(),
            allow_unverified: false,
        }),
    }
}
pub fn selected() -> Project {
    let mut p = project();
    p.insert_cable_part(part()).unwrap();
    p.set_cable_part_state(cable(1), state()).unwrap();
    p
}
