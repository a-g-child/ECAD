//! Shared generic seven-contact acceptance fixture; explicit schematic geometry and real wiring.
use ecad_domain::*;
use std::sync::Arc;
pub fn contact(n: u128) -> ContactId {
    ContactId::new(n).unwrap()
}
pub fn terminal(n: u128) -> TerminalId {
    TerminalId::new(n).unwrap()
}
pub fn label_id() -> ConnectionLabelId {
    ConnectionLabelId::new(1).unwrap()
}
pub fn reference(n: u128) -> ConnectorProfileRef {
    ConnectorProfileRef {
        definition: ConnectorProfileId::new(n).unwrap(),
        revision: ConnectorProfileRevisionId::new(n).unwrap(),
    }
}
pub fn point(x: i64, y: i64) -> DrawingPoint {
    DrawingPoint { x, y }
}
pub fn profile() -> Arc<ConnectorProfile> {
    let contacts = (1..=7)
        .map(|n| ConnectorContact {
            id: contact(n),
            identifier: n.to_string(),
            position: point((n as i64 - 4) * 3000, 0),
            radius: DrawingLength::new(800).unwrap(),
            kind: ContactKind::Generic,
        })
        .collect::<Vec<_>>();
    let opposite = Some(ConnectorOppositeFace {
        positions: contacts
            .iter()
            .map(|c| (c.id, point(-c.position.x, c.position.y + 2000)))
            .collect(),
        outlines: vec![],
    });
    Arc::new(
        ConnectorProfile::new(ConnectorProfileContent {
            reference: reference(1),
            name: "Generic seven".into(),
            source: "Test schematic; explicit alternate geometry, not a manufacturer footprint"
                .into(),
            reference_face: ConnectorFace::Mating,
            contacts,
            outlines: vec![],
            opposite,
        })
        .unwrap(),
    )
}
pub fn label() -> ConnectionLabel {
    ConnectionLabel {
        id: label_id(),
        sheet: SheetId::new(1).unwrap(),
        device: DeviceId::new(1).unwrap(),
        profile: reference(1),
        mapping: (1..=7).map(|n| (contact(n), Some(terminal(n)))).collect(),
        origin: point(20000, 20000),
        face: ConnectionLabelFace::Reference,
        quarter_turns: 0,
        scale_percent: 100,
        composition: ConnectionLabelComposition::Combined,
        appearance: Default::default(),
        text_appearance: Default::default(),
    }
}
pub fn fixture() -> Project {
    let mut p = Project::new(ProjectId::new(1).unwrap());
    p.insert_device(
        Device::new(
            DeviceId::new(1).unwrap(),
            "-X1",
            (1..=7).map(|n| Terminal::new(terminal(n), n.to_string()).unwrap()),
        )
        .unwrap(),
    )
    .unwrap();
    p.insert_device(
        Device::new(
            DeviceId::new(2).unwrap(),
            "-X2",
            [Terminal::new(terminal(20), "1").unwrap()],
        )
        .unwrap(),
    )
    .unwrap();
    p.insert_drawing_view(DrawingView {
        id: ViewId::new(1).unwrap(),
        name: "Schematic".into(),
        overrides: Default::default(),
    })
    .unwrap();
    p.insert_sheet(
        DrawingSheet {
            id: SheetId::new(1).unwrap(),
            kind: SheetKind::Schematic,
            template: Some(SheetTemplate::StandardV1),
            folder: String::new(),
            inherited_variant: None,
            entries: Default::default(),
            number: "1".into(),
            title: "Pinout".into(),
            paper: SheetPaper::default(),
            placement: Some(SheetViewPlacement {
                view: ViewId::new(1).unwrap(),
                paper_origin: point(0, 0),
                view_origin: point(0, 0),
                numerator: 1,
                denominator: 1,
            }),
        },
        0,
    )
    .unwrap();
    for (id, a, b) in [
        (1, Some(terminal(1)), Some(terminal(20))),
        (2, Some(terminal(1)), None),
        (3, Some(terminal(2)), Some(terminal(2))),
    ] {
        p.insert_conductor(Conductor::new(ConductorId::new(id).unwrap(), a, b))
            .unwrap();
    }
    p.set_wire_number(ConductorId::new(1).unwrap(), Some("W1".into()))
        .unwrap();
    p.insert_connector_profile(profile()).unwrap();
    p.upsert_connection_label(label()).unwrap();
    p
}
