//! Freeform single-contact cable depictions and reversible wire conversions.
use crate::{Command, ConnectorPreview, RouteCommand, Session};
use ecad_domain::*;

fn invalid(message: &str) -> ModelError {
    ConnectorError(message.into()).into()
}
fn single(
    p: &Project,
    view: ViewId,
    id: SymbolRepresentationId,
) -> Result<&SymbolRepresentation, ModelError> {
    p.symbol_representation(id)
        .filter(|s| s.view == view && s.pins.len() == 1)
        .ok_or_else(|| invalid("Choose a symbol with one contact on this sheet"))
}
/// Capture a single-contact overview stroke, optionally converting an existing routed wire.
/// The converted conductor retains its identity and terminations. New cables start empty.
/// # Errors
/// Invalid symbol or route bindings and occupied cable membership reject atomically.
pub fn preview_overview_cable(
    session: &Session,
    view: ViewId,
    symbols: [SymbolRepresentationId; 2],
    id: CableId,
    name: String,
    route: Option<RouteId>,
) -> Result<ConnectorPreview, ModelError> {
    let p = session.project();
    let [a, b] = symbols;
    let left = single(p, view, a)?;
    let right = single(p, view, b)?;
    if a == b {
        return Err(invalid("Choose two different overview symbols"));
    }
    let mut commands = Vec::new();
    let mut members = Vec::new();
    let mut link = SymbolCableLink {
        overview: true,
        label_offset: Default::default(),
        appearance: p.drawing().settings().route_creation.clone(),
        view,
        cable: id,
        a,
        b,
        points: vec![],
    };
    if let Some(route) = route {
        let r = p
            .drawing()
            .route(route)
            .filter(|r| r.view == view)
            .ok_or(RouteError::MissingRoute(route))?;
        let anchors =
            [left, right].map(|s| Some(s.pins.values().next().expect("single pin").anchor));
        if r.anchors != anchors {
            return Err(invalid("Choose a wire joining two single-contact symbols"));
        }
        link.points = r.points.clone();
        link.appearance = r.appearance.clone();
        commands.push(Command::Route(RouteCommand::Remove(route)));
        members.push(r.conductor);
    }
    commands.push(Command::InsertCable(Cable::new(
        id,
        name,
        CableEndpoint::Device(if route.is_some() {
            left.device
        } else {
            left.overview_device.unwrap_or(left.device)
        }),
        CableEndpoint::Device(if route.is_some() {
            right.device
        } else {
            right.overview_device.unwrap_or(right.device)
        }),
        members,
    )?));
    commands.push(Command::SymbolCableLink {
        view,
        cable: id,
        link: Some(link),
    });
    ConnectorPreview::prepare(session, view, commands)
}

/// Assign or clear the detailed device depicted by a single-contact overview symbol.
/// All incident overview paths change together without changing pin wiring.
/// # Errors
/// A missing device or an ineligible symbol rejects.
pub fn preview_overview_assignment(
    session: &Session,
    view: ViewId,
    symbol: SymbolRepresentationId,
    device: Option<DeviceId>,
) -> Result<ConnectorPreview, ModelError> {
    let p = session.project();
    let overview = single(p, view, symbol)?;
    let mut commands = vec![crate::SymbolCommand::AssignOverview { symbol, device }.into()];
    // An empty local assembly can follow the assignment. Keep established physical
    // wiring, other depictions and hierarchy placements available for comparison.
    let mut changes = std::collections::BTreeMap::new();
    for link in p
        .symbol_cable_links()
        .filter(|l| l.overview && (l.a == symbol || l.b == symbol))
    {
        let cable = p.cable(link.cable).expect("validated cable");
        let end = if link.a == symbol { End::A } else { End::B };
        let next = CableEndpoint::Device(device.unwrap_or(overview.device));
        if cable.endpoint(end) != next
            && cable.conductors().len() == 0
            && cable.connector(end).is_none()
            && cable.structure().bonds().len() == 0
            && p.symbol_cable_links()
                .filter(|l| l.cable == link.cable)
                .count()
                == 1
            && !p
                .hierarchy_drawings()
                .values()
                .any(|h| h.cables.contains_key(&link.cable))
            && p.cable_part_state(link.cable).is_none()
        {
            let replacement = Some(cable.clone().with_endpoint(end, next));
            if p.clone()
                .replace_cables([(link.cable, replacement.clone())].into())
                .is_ok()
            {
                changes.insert(link.cable, replacement);
            }
        }
    }
    if !changes.is_empty() {
        commands.push(Command::ReplaceCables(changes));
    }
    ConnectorPreview::prepare(session, view, commands)
}

/// Convert an overview to a wire between the two actual single-contact pins.
/// # Errors
/// Rejects assemblies with additional construction or multiple cores to avoid losing physical records.
pub fn preview_overview_wire(
    session: &Session,
    view: ViewId,
    id: CableId,
    route: RouteId,
    new_wire: ConductorId,
) -> Result<ConnectorPreview, ModelError> {
    let p = session.project();
    let link = p
        .symbol_cable_link(view, id)
        .filter(|l| l.overview)
        .ok_or_else(|| invalid("Choose an overview cable between two single-contact symbols"))?;
    let cable = p.cable(id).expect("validated depiction");
    if cable.conductors().len() > 1
        || cable.structure() != &CableStructure::default()
        || !cable.class().is_empty()
    {
        return Err(invalid(
            "Resolve this cable’s cores and construction before converting it to one wire",
        ));
    }
    let pins = [link.a, link.b].map(|id| {
        p.symbol_representation(id)
            .expect("validated symbol")
            .pins
            .values()
            .next()
            .expect("single pin")
    });
    let mut commands = vec![
        Command::SymbolCableLink {
            view,
            cable: id,
            link: None,
        },
        Command::RemoveCable(id),
    ];
    let wire = if let Some(w) = cable.conductors().next() {
        w
    } else {
        commands.push(Command::InsertConductor(Conductor::new(
            new_wire,
            Some(pins[0].terminal),
            Some(pins[1].terminal),
        )));
        new_wire
    };
    let points = p.symbol_cable_points(link)?;
    let mode = if points
        .windows(2)
        .all(|w| w[0].x == w[1].x || w[0].y == w[1].y)
    {
        RouteMode::Orthogonal
    } else {
        RouteMode::Free
    };
    commands.push(Command::Route(RouteCommand::Insert(DrawingRoute {
        id: route,
        view,
        conductor: wire,
        anchors: pins.map(|pin| Some(pin.anchor)),
        points,
        mode,
        appearance: link.appearance.clone(),
    })));
    ConnectorPreview::prepare(session, view, commands)
}

/// First available cable designation in the current project.
pub fn next_cable_name(p: &Project) -> String {
    let names: std::collections::BTreeSet<_> = p.cables().map(|c| c.designation()).collect();
    (1..)
        .map(|n| format!("-W{n}"))
        .find(|s| !names.contains(s.as_str()))
        .expect("finite project")
}
/// Resolve both actual single-contact symbol placements of a wire for conversion.
pub(crate) fn overview_route_symbols(
    p: &Project,
    view: ViewId,
    id: RouteId,
) -> Option<[SymbolRepresentationId; 2]> {
    let r = p.drawing().route(id).filter(|r| r.view == view)?;
    let [a, b] = r.anchors.map(|a| {
        let s = p.symbol_representation(p.symbol_anchor_owner(a?)?)?;
        (s.pins.len() == 1).then_some(s.id)
    });
    Some([a?, b?])
}

pub(crate) fn convert_selected(
    session: &Session,
    context: &crate::ActionContext,
    id: CableId,
    route: RouteId,
    wire: ConductorId,
) -> Result<(ObjectRef, ConnectorPreview), ModelError> {
    let p = session.project();
    let view = context
        .view
        .ok_or_else(|| invalid("Choose a drawing sheet"))?;
    match context
        .selection
        .first()
        .copied()
        .filter(|_| context.selection.len() == 1)
    {
        Some(ObjectRef::Cable(c)) => Ok((
            ObjectRef::Route(route),
            preview_overview_wire(session, view, c, route, wire)?,
        )),
        Some(ObjectRef::Route(r)) => {
            let symbols = overview_route_symbols(p, view, r)
                .ok_or_else(|| invalid("Choose a wire joining two single-contact symbols"))?;
            Ok((
                ObjectRef::Cable(id),
                preview_overview_cable(session, view, symbols, id, next_cable_name(p), Some(r))?,
            ))
        }
        _ => Err(invalid("Select one wire or overview cable on this sheet")),
    }
}
