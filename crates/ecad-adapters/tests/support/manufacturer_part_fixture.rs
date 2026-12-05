//! Fictional orderable test data; no manufacturer or engineering assertions.
use ecad_domain::*;
use std::{collections::BTreeMap, sync::Arc};
pub fn device() -> DeviceId {
    DeviceId::new(1).unwrap()
}
pub fn terminal(n: u128) -> TerminalId {
    TerminalId::new(n).unwrap()
}
pub fn contact(n: u128) -> PartTerminalId {
    PartTerminalId::new(n).unwrap()
}
pub fn reference() -> ManufacturerPartRef {
    ManufacturerPartRef {
        definition: ManufacturerPartId::new(1).unwrap(),
        revision: ManufacturerPartRevisionId::new(1).unwrap(),
    }
}
pub fn interface() -> ConnectorInterface {
    ConnectorInterface {
        family: "Fictional test family".into(),
        keying: "A".into(),
        gender: PartContactGender::Socket,
    }
}
pub fn part() -> Arc<ManufacturerPart> {
    Arc::new(
        ManufacturerPart::new(ManufacturerPartContent {
            reference: reference(),
            manufacturer: "Fictional, \"test\" maker".into(),
            order_code: "TEST-ONLY".into(),
            description: "Fixture, not engineering data".into(),
            source: "Local fictional declaration".into(),
            kind: PartKind::Connector,
            interface: Some(interface()),
            terminals: (101..=103)
                .map(|n| PartTerminal {
                    id: contact(n),
                    designation: format!("P{n}"),
                    roles: [TerminalRole::Signal].into(),
                    max_voltage_mv: Some(24000),
                    max_current_ma: Some(1000),
                })
                .collect(),
        })
        .unwrap(),
    )
}
pub fn project() -> Project {
    let mut p = Project::new(ProjectId::new(1).unwrap());
    p.insert_device(
        Device::new(
            device(),
            "-X1",
            [
                Terminal::new(terminal(1), "B").unwrap(),
                Terminal::new(terminal(2), "A").unwrap(),
            ],
        )
        .unwrap(),
    )
    .unwrap();
    p.insert_device(Device::new(DeviceId::new(2).unwrap(), "-X1", []).unwrap())
        .unwrap();
    p
}
pub fn state() -> DevicePartState {
    DevicePartState {
        requirements: DevicePartRequirements {
            kind: Some(PartKind::Connector),
            interface: Some(interface()),
            terminals: (1..=2)
                .map(|n| {
                    (
                        terminal(n),
                        TerminalRequirement {
                            role: Some(TerminalRole::Signal),
                            voltage_mv: Some(24000),
                            current_ma: Some(1000),
                        },
                    )
                })
                .collect(),
        },
        assignment: Some(PartAssignment {
            selection_only: false,
            part: reference(),
            terminals: BTreeMap::from([
                (contact(101), Some(terminal(2))),
                (contact(102), Some(terminal(1))),
                (contact(103), None),
            ]),
            allow_unverified: false,
        }),
    }
}
pub fn selected() -> Project {
    let mut p = project();
    p.insert_manufacturer_part(part()).unwrap();
    p.set_device_part_state(device(), state()).unwrap();
    p
}
