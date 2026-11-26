//! Open-ended wire creation and identity-preserving continuation at a genuinely free end.
use super::*;

/// Prepare a new partly/fully floating wire and its exact route, without inferring connectivity.
/// Real terminal-to-terminal proposals retain the existing explicit parallel-wire choice contract.
/// # Errors
/// Rejects invalid geometry/anchors, reused identities, ownership and cable/hierarchy violations.
pub fn preview_open_wire(
    session: &Session,
    view: ViewId,
    anchors: [Option<AnchorId>; 2],
    points: Vec<DrawingPoint>,
    route: RouteId,
    conductor: ConductorId,
) -> Result<ConnectionPreview, ConnectionError> {
    if let [Some(a), Some(b)] = anchors {
        return preview_connection(
            session,
            view,
            [a, b],
            points,
            route,
            conductor,
            ConnectionChoice::New { parallel: false },
        );
    }
    let mut terminals = [None, None];
    for (index, id) in anchors.into_iter().enumerate() {
        if let Some(id) = id {
            let anchor = session
                .project()
                .drawing()
                .terminal_anchor(id)
                .filter(|a| a.view == view)
                .ok_or(ConnectionError::Endpoints)?;
            terminals[index] = Some(anchor.terminal);
        }
    }
    let commands = vec![
        Command::InsertConductor(Conductor::new(conductor, terminals[0], terminals[1])),
        Command::Route(RouteCommand::Create {
            id: route,
            view,
            conductor,
            anchors,
            points,
            mode: RouteMode::Orthogonal,
        }),
    ];
    let preview = ConnectionPreview {
        revision: session.revision(),
        view,
        route,
        commands,
        existing: None,
    };
    preview.candidate(session)?;
    Ok(preview)
}

/// Extend one free end without changing conductor/route identity, physical values or appearance.
/// `extension` starts at the captured original endpoint; the original path remains exact.
/// A terminal attachment is explicit and currently requires this to be the only drawing view:
/// other-view electrical resolution remains in the endpoint review rather than being inferred.
/// # Errors
/// Rejects attached/missing ends, wrong original position, invalid geometry/anchors, stale ownership
/// and any electrical/cable/hierarchy conflict. Floating extensions leave other views untouched.
pub fn preview_extend_wire(
    session: &Session,
    route: RouteId,
    end: End,
    extension: Vec<DrawingPoint>,
    destination: Option<AnchorId>,
) -> Result<ConnectionPreview, ConnectionError> {
    let project = session.project();
    let original = project
        .drawing()
        .route(route)
        .ok_or(ConnectionError::Endpoints)?;
    let wire = project
        .conductor(original.conductor)
        .ok_or(ConnectionError::Endpoints)?;
    let slot = if end == End::A { 0 } else { 1 };
    if wire.endpoint(end).is_some() || original.anchors[slot].is_some() {
        return Err(ConnectionError::Endpoints);
    }
    let mut changed = original.clone();
    if end == End::A {
        changed.points.reverse();
    }
    if extension.first() != changed.points.last() {
        return Err(ConnectionError::Endpoints);
    }
    for point in extension.into_iter().skip(1) {
        if changed.points.last() != Some(&point) {
            changed.points.push(point);
        }
    }
    if end == End::A {
        changed.points.reverse();
    }
    let mut commands = Vec::new();
    if let Some(id) = destination {
        if project
            .drawing()
            .conductor_routes(wire.id())
            .any(|r| r.id != route)
        {
            return Err(ConnectionError::Model(
                RouteError::LayoutRouteSetMismatch.into(),
            ));
        }
        let anchor = project
            .drawing()
            .terminal_anchor(id)
            .filter(|a| a.view == original.view)
            .ok_or(ConnectionError::Endpoints)?;
        changed.anchors[slot] = Some(id);
        commands.push(Command::Route(RouteCommand::Remove(route)));
        commands.push(Command::SetTermination {
            conductor: wire.id(),
            end,
            terminal: Some(anchor.terminal),
        });
        commands.push(Command::Route(RouteCommand::Insert(changed)));
    } else {
        commands.push(Command::Route(RouteCommand::Replace(changed)));
    }
    let preview = ConnectionPreview {
        revision: session.revision(),
        view: original.view,
        route,
        commands,
        // Only floating extension is eligible for the geometry-only routing action.
        existing: destination.is_none().then_some(wire.id()),
    };
    preview.candidate(session)?;
    Ok(preview)
}
