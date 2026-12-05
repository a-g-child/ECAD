//! Shared two-device symbol/route fixture using real core commands and portable project storage.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use std::{collections::BTreeMap, sync::Arc};
pub fn pin() -> SymbolRef {
    SymbolRef {
        definition: SymbolDefinitionId::new(1).unwrap(),
        revision: SymbolRevisionId::new(1).unwrap(),
    }
}
pub fn body() -> Arc<SymbolRevision> {
    Arc::new(
        SymbolRevision::generic_two_pin(
            pin(),
            [SymbolPinId::new(1).unwrap(), SymbolPinId::new(2).unwrap()],
        )
        .unwrap(),
    )
}
pub fn project() -> Project {
    let p = new_project(
        ProjectId::new(55).unwrap(),
        SheetId::new(1).unwrap(),
        ViewId::new(1).unwrap(),
    )
    .unwrap();
    migrate_template_assignments(&p).unwrap()
}
pub fn device(id: u128) -> Device {
    Device::new(
        DeviceId::new(id).unwrap(),
        format!("-X{id}"),
        [1, 2]
            .map(|n| Terminal::new(TerminalId::new(id * 10 + n).unwrap(), n.to_string()).unwrap()),
    )
    .unwrap()
}
pub fn representation(id: u128, device: u128, origin: DrawingPoint) -> SymbolRepresentation {
    SymbolRepresentation {
        overview_device: None,
        label_offset: Default::default(),
        connector: None,
        id: SymbolRepresentationId::new(id).unwrap(),
        symbol: pin(),
        device: DeviceId::new(device).unwrap(),
        view: ViewId::new(1).unwrap(),
        origin,
        mirrored: [false; 2],
        pins: [1, 2]
            .map(|n| {
                (
                    SymbolPinId::new(n).unwrap(),
                    SymbolTerminal {
                        terminal: TerminalId::new(device * 10 + n).unwrap(),
                        anchor: AnchorId::new(id * 10 + n).unwrap(),
                    },
                )
            })
            .into(),
        appearance: Appearance::default(),
        text_appearance: Appearance::default(),
    }
}
pub fn place(id: u128, x: i64) -> Vec<Command> {
    vec![
        SymbolCommand::InsertRevision(body()).into(),
        Command::InsertDevice(device(id)),
        SymbolCommand::InsertRepresentation(Box::new(representation(
            id,
            id,
            DrawingPoint { x, y: 0 },
        )))
        .into(),
    ]
}
pub fn wired() -> Session {
    let mut s = Session::new(project());
    s.execute_batch(s.revision(), place(1, 0)).unwrap();
    s.execute_batch(s.revision(), place(2, 80_000)).unwrap();
    s.execute_batch(
        s.revision(),
        vec![
            Command::InsertConductor(Conductor::new(
                ConductorId::new(1).unwrap(),
                Some(TerminalId::new(12).unwrap()),
                Some(TerminalId::new(21).unwrap()),
            )),
            Command::Route(RouteCommand::Create {
                id: RouteId::new(1).unwrap(),
                view: ViewId::new(1).unwrap(),
                conductor: ConductorId::new(1).unwrap(),
                anchors: [
                    Some(AnchorId::new(12).unwrap()),
                    Some(AnchorId::new(21).unwrap()),
                ],
                points: vec![
                    DrawingPoint {
                        x: 25_000,
                        y: 5_000,
                    },
                    DrawingPoint {
                        x: 40_000,
                        y: 5_000,
                    },
                    DrawingPoint {
                        x: 40_000,
                        y: 20_000,
                    },
                    DrawingPoint {
                        x: 75_000,
                        y: 20_000,
                    },
                    DrawingPoint {
                        x: 75_000,
                        y: 5_000,
                    },
                ],
                mode: RouteMode::Orthogonal,
            }),
        ],
    )
    .unwrap();
    s
}
pub fn origins(values: &[(u128, i64, i64)]) -> BTreeMap<SymbolRepresentationId, DrawingPoint> {
    values
        .iter()
        .map(|(id, x, y)| {
            (
                SymbolRepresentationId::new(*id).unwrap(),
                DrawingPoint { x: *x, y: *y },
            )
        })
        .collect()
}
