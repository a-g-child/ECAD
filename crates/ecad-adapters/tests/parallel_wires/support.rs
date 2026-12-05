//! Coordinated parallel-wire bends use pin spacing and retain exact electrical/history state.
use ecad_app::*;
use ecad_domain::*;
use std::sync::Arc;

pub(super) fn point(u: i64, v: i64, vertical: bool) -> DrawingPoint {
    if vertical {
        DrawingPoint { x: v, y: u }
    } else {
        DrawingPoint { x: u, y: v }
    }
}
pub(super) fn symbol(id: u128) -> SymbolRepresentationId {
    SymbolRepresentationId::new(id).unwrap()
}
pub(super) fn route(id: u128) -> RouteId {
    RouteId::new(id).unwrap()
}
pub(super) fn fixture(
    vertical: bool,
    reverse: bool,
    pitch: [i64; 3],
    bank_u: i64,
    offset: i64,
    collapsed: bool,
) -> Session {
    let view = ViewId::new(1).unwrap();
    let mut project =
        new_project(ProjectId::new(1).unwrap(), SheetId::new(1).unwrap(), view).unwrap();
    let reference = SymbolRef {
        definition: SymbolDefinitionId::new(1).unwrap(),
        revision: SymbolRevisionId::new(1).unwrap(),
    };
    let body = Arc::new(
        SymbolRevision::new(
            reference,
            "Three-pin connector".into(),
            vec![vec![
                point(-20_000, -5_000, vertical),
                point(-5_000, -5_000, vertical),
                point(-5_000, 25_000, vertical),
            ]],
            pitch
                .iter()
                .enumerate()
                .map(|(i, v)| SymbolPin {
                    id: SymbolPinId::new(i as u128 + 1).unwrap(),
                    label: (i + 1).to_string(),
                    position: point(0, *v, vertical),
                })
                .collect(),
        )
        .unwrap(),
    );
    project.insert_symbol_revision(body).unwrap();
    for device in [1, 2] {
        project
            .insert_device(
                Device::new(
                    DeviceId::new(device).unwrap(),
                    format!("-X{device}"),
                    (1..=3).map(|i| {
                        Terminal::new(TerminalId::new(device * 10 + i).unwrap(), i.to_string())
                            .unwrap()
                    }),
                )
                .unwrap(),
            )
            .unwrap();
        project
            .insert_symbol_representation(SymbolRepresentation {
                overview_device: None,
                label_offset: Default::default(),
                connector: None,
                id: symbol(device),
                symbol: reference,
                device: DeviceId::new(device).unwrap(),
                view,
                origin: if device == 1 {
                    DrawingPoint::default()
                } else {
                    point(bank_u, offset, vertical)
                },
                mirrored: if device == 1 {
                    [false; 2]
                } else if vertical {
                    [false, true]
                } else {
                    [true, false]
                },
                pins: (1..=3)
                    .map(|i| {
                        (
                            SymbolPinId::new(i).unwrap(),
                            SymbolTerminal {
                                terminal: TerminalId::new(device * 10 + i).unwrap(),
                                anchor: AnchorId::new(device * 10 + i).unwrap(),
                            },
                        )
                    })
                    .collect(),
                appearance: Appearance::default(),
                text_appearance: Appearance::default(),
            })
            .unwrap();
    }
    insert_routes(
        &mut project,
        vertical,
        reverse,
        pitch,
        bank_u,
        offset,
        collapsed,
    );
    project.validate().unwrap();
    Session::new(project)
}
pub(super) fn move_to(session: &mut Session, device: u128, destination: DrawingPoint) {
    let reference = ObjectRef::Symbol(symbol(device));
    let preview = preview_move(
        session,
        [reference],
        reference,
        MovePlacement::Exact(destination),
    )
    .unwrap();
    session.apply_layout_preview(preview.into_layout()).unwrap();
}
pub(super) fn expected(
    u: i64,
    v: i64,
    lane: i64,
    to_u: i64,
    to_v: i64,
    vertical: bool,
    reverse: bool,
) -> Vec<DrawingPoint> {
    let mut points = Vec::new();
    for p in [
        point(u, v, vertical),
        point(lane, v, vertical),
        point(lane, to_v, vertical),
        point(to_u, to_v, vertical),
    ] {
        if points.last() != Some(&p) {
            points.push(p);
        }
    }
    if reverse {
        points.reverse();
    }
    points
}

fn insert_routes(
    project: &mut Project,
    vertical: bool,
    reverse: bool,
    pitch: [i64; 3],
    bank_u: i64,
    offset: i64,
    collapsed: bool,
) {
    let view = ViewId::new(1).unwrap();
    for (i, v) in pitch.into_iter().enumerate() {
        // Identity order deliberately differs from graphical pin order.
        let id = [3, 1, 2][i];
        let mut terminals = [
            TerminalId::new(11 + i as u128).unwrap(),
            TerminalId::new(21 + i as u128).unwrap(),
        ];
        let mut anchors = [
            Some(AnchorId::new(11 + i as u128).unwrap()),
            Some(AnchorId::new(21 + i as u128).unwrap()),
        ];
        let mut points = vec![point(0, v, vertical)];
        if offset != 0 {
            let lane = if collapsed {
                0
            } else {
                (30_000 - i as i64 * 10_000) * bank_u.signum()
            };
            if lane != 0 {
                points.push(point(lane, v, vertical));
            }
            points.push(point(lane, v + offset, vertical));
        }
        points.push(point(bank_u, v + offset, vertical));
        if reverse {
            terminals.reverse();
            anchors.reverse();
            points.reverse();
        }
        let conductor = ConductorId::new(id).unwrap();
        project
            .insert_conductor(Conductor::new(
                conductor,
                Some(terminals[0]),
                Some(terminals[1]),
            ))
            .unwrap();
        project
            .insert_drawing_route(DrawingRoute {
                id: route(id),
                view,
                conductor,
                anchors,
                points,
                mode: RouteMode::Orthogonal,
                appearance: Appearance::default(),
            })
            .unwrap();
    }
}
