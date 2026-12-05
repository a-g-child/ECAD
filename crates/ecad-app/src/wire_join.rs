//! Explicit wire-end merging and real mid-span junctions; geometry alone never establishes continuity.
use super::*;
use std::collections::BTreeSet;
#[path = "wire_merge.rs"]
mod merge;
/// Captured actual route target in one view. Exact points are document micrometres.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WireJoinTarget {
    /// Join two genuinely free ends into one continuous physical conductor.
    FreeEnd {
        /// Existing target route.
        route: RouteId,
        /// Actual A/B end.
        end: End,
    },
    /// Split a standalone wire at an exact point and create a real branching junction.
    Section {
        /// Existing target route.
        route: RouteId,
        /// Original zero-based segment index.
        index: usize,
        /// Exact point on that segment, excluding outer endpoints.
        point: DrawingPoint,
    },
}
/// Fresh identities retained for a tool lifetime, not regenerated on hover or commit.
#[derive(Clone, Copy, Debug)]
pub struct WireJoinIds {
    /// New junction occurrence.
    pub device: DeviceId,
    /// Junction's real common terminal.
    pub terminal: TerminalId,
    /// Active-view junction placement.
    pub anchor: AnchorId,
    /// New unnumbered B-side physical wire for a branch.
    pub conductor: ConductorId,
    /// B-side route.
    pub route: RouteId,
}
/// Join cannot be represented without discarding intent or violating ordinary model rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WireJoinError {
    /// Explanation of an unsupported/conflicting target, with no mutation.
    Invalid(&'static str),
    /// Underlying ownership, cable, hierarchy or layout validation.
    Model(ModelError),
    /// Invalid or stale source proposal.
    Connection(ConnectionError),
}
impl From<ModelError> for WireJoinError {
    fn from(e: ModelError) -> Self {
        Self::Model(e)
    }
}
impl fmt::Display for WireJoinError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(s) => f.write_str(s),
            Self::Model(e) => e.fmt(f),
            Self::Connection(e) => e.fmt(f),
        }
    }
}
impl Error for WireJoinError {}
/// Closed join proposal plus explicit review of physical/numbering consequences.
#[derive(Clone, Debug)]
pub struct WireJoinPreview {
    connection: ConnectionPreview,
    notices: Vec<String>,
}
impl WireJoinPreview {
    /// Consequences to display before accepting a join.
    pub fn notices(&self) -> &[String] {
        &self.notices
    }
    /// Consume into the existing electrical connection dispatcher. Geometry-only actions reject it.
    pub fn into_connection(self) -> ConnectionPreview {
        self.connection
    }
}
/// Prepare an explicit join from the current closed floating path, preserving its fixed end.
/// End joins merge compatible physical values and retain an allocated core's identity if present.
/// Branches keep the target A-side identity/number and create an unnumbered standalone B-side wire.
/// # Errors
/// Rejects self-joins, occupied ends, out-of-view/off-segment targets, hidden representations,
/// pinned changes, conflicting physical values/numbers and unsupported cable mid-span taps.
pub fn preview_wire_join(
    session: &Session,
    source: ConnectionPreview,
    end: End,
    target: WireJoinTarget,
    ids: WireJoinIds,
) -> Result<WireJoinPreview, WireJoinError> {
    let base = source
        .candidate(session)
        .map_err(WireJoinError::Connection)?;
    let source_route = base
        .drawing()
        .route(source.route)
        .ok_or(WireJoinError::Invalid("Source wire is unavailable"))?;
    let target_id = match target {
        WireJoinTarget::FreeEnd { route, .. } | WireJoinTarget::Section { route, .. } => route,
    };
    let target_route = base
        .drawing()
        .route(target_id)
        .ok_or(WireJoinError::Invalid("Target wire is unavailable"))?;
    if source_route.conductor == target_route.conductor || source_route.view != target_route.view {
        return Err(WireJoinError::Invalid("Choose another wire in this view"));
    }
    for route in [source_route, target_route] {
        base.require_editable_conductor(route.conductor)?;
        if base.drawing().conductor_routes(route.conductor).count() != 1 {
            return Err(WireJoinError::Invalid(
                "This wire is drawn on other sheets. Resolve those paths before joining.",
            ));
        }
    }
    let source_wire = base.conductor(source_route.conductor).expect("route wire");
    if source_wire.endpoint(end).is_some() {
        return Err(WireJoinError::Invalid("Continue from a free wire end"));
    }
    let tip = if end == End::A {
        source_route.points[0]
    } else {
        *source_route.points.last().expect("route")
    };
    let (commands, kept, notices) = match target {
        WireJoinTarget::FreeEnd {
            end: target_end, ..
        } => merge::ends(
            session.project(),
            &base,
            source_route,
            end,
            target_route,
            target_end,
        )?,
        WireJoinTarget::Section { index, point, .. } => {
            if tip != point {
                return Err(WireJoinError::Invalid("Route to the junction point."));
            }
            branch(&base, source_route, end, target_route, index, point, ids)?
        }
    };
    let mut all = source.commands;
    all.extend(commands);
    let connection = ConnectionPreview {
        revision: source.revision,
        view: source.view,
        route: kept,
        commands: all,
        existing: None,
    };
    connection
        .candidate(session)
        .map_err(WireJoinError::Connection)?;
    Ok(WireJoinPreview {
        connection,
        notices,
    })
}
fn branch(
    project: &Project,
    source: &DrawingRoute,
    end: End,
    target: &DrawingRoute,
    index: usize,
    point: DrawingPoint,
    ids: WireJoinIds,
) -> Result<(Vec<Command>, RouteId, Vec<String>), WireJoinError> {
    for r in [source, target] {
        if project.conductor_cable(r.conductor).is_some() {
            return Err(WireJoinError::Invalid(
                "Use a splice to branch from a cable core.",
            ));
        }
    }
    let a = *target
        .points
        .get(index)
        .ok_or(WireJoinError::Invalid("Wire section changed"))?;
    let b = *target
        .points
        .get(index + 1)
        .ok_or(WireJoinError::Invalid("Wire section changed"))?;
    if !on_segment(a, b, point) || point == target.points[0] || Some(&point) == target.points.last()
    {
        return Err(WireJoinError::Invalid(
            "Choose a point along the wire, between its ends.",
        ));
    }
    let original = project.conductor(target.conductor).expect("wire");
    let device = junction_device(project, source, target, ids)?;
    let mut left = target.clone();
    left.points = target.points[..=index].to_vec();
    if left.points.last() != Some(&point) {
        left.points.push(point);
    };
    left.anchors[1] = Some(ids.anchor);
    let mut right = target.clone();
    right.id = ids.route;
    right.conductor = ids.conductor;
    right.points = target.points[index + 1..].to_vec();
    if right.points.first() != Some(&point) {
        right.points.insert(0, point);
    };
    right.anchors[0] = Some(ids.anchor);
    let mut arriving = source.clone();
    arriving.anchors[slot(end)] = Some(ids.anchor);
    let mut physical = original.physical().clone();
    physical.core_mark = None;
    let commands = vec![
        Command::Route(RouteCommand::Remove(source.id)),
        Command::Route(RouteCommand::Remove(target.id)),
        Command::InsertDevice(device),
        Command::Route(RouteCommand::InsertAnchor(TerminalAnchor {
            label_offset: Default::default(),
            id: ids.anchor,
            view: target.view,
            terminal: ids.terminal,
            position: point,
        })),
        Command::SetTermination {
            conductor: source.conductor,
            end,
            terminal: Some(ids.terminal),
        },
        Command::SetTermination {
            conductor: target.conductor,
            end: End::B,
            terminal: Some(ids.terminal),
        },
        Command::InsertConductor(
            Conductor::new(ids.conductor, Some(ids.terminal), original.endpoint(End::B))
                .with_physical(physical),
        ),
        Command::Route(RouteCommand::Insert(left)),
        Command::Route(RouteCommand::Insert(right)),
        Command::Route(RouteCommand::Insert(arriving)),
    ];
    let mut notices=vec!["Create a real junction dot and split the target wire. Keep its A-side identity and appearance; the new B-side wire is unnumbered.".into()];
    if let Some(number) = project.wire_number(original.id()) {
        notices.push(format!("Keep wire number {number} on the A-side only."));
    }
    if original.physical().core_mark.is_some() {
        notices.push("Keep the original core marking on the A-side only; copy insulation and area to the new wire.".into());
    }
    Ok((commands, source.id, notices))
}
pub(super) fn slot(end: End) -> usize {
    if end == End::A { 0 } else { 1 }
}
fn opposite(end: End) -> End {
    if end == End::A { End::B } else { End::A }
}
/// Exact inclusive point-on-segment predicate in document micrometres.
/// Returns false when intermediate wide integer products cannot be represented.
pub fn wire_join_point_on_segment(a: DrawingPoint, b: DrawingPoint, p: DrawingPoint) -> bool {
    on_segment(a, b, p)
}
fn on_segment(a: DrawingPoint, b: DrawingPoint, p: DrawingPoint) -> bool {
    if p.x < a.x.min(b.x) || p.x > a.x.max(b.x) || p.y < a.y.min(b.y) || p.y > a.y.max(b.y) {
        return false;
    }
    let cross1 = (i128::from(p.x) - i128::from(a.x)).checked_mul(i128::from(b.y) - i128::from(a.y));
    let cross2 = (i128::from(p.y) - i128::from(a.y)).checked_mul(i128::from(b.x) - i128::from(a.x));
    cross1.zip(cross2).is_some_and(|(a, b)| a == b)
}

#[cfg(test)]
#[path = "wire_join_tests.rs"]
mod tests;

fn junction_device(
    project: &Project,
    source: &DrawingRoute,
    target: &DrawingRoute,
    ids: WireJoinIds,
) -> Result<Device, WireJoinError> {
    let scopes: BTreeSet<_> = [source.conductor, target.conductor]
        .into_iter()
        .flat_map(|id| {
            [End::A, End::B]
                .into_iter()
                .filter_map(move |e| project.conductor(id).unwrap().endpoint(e))
        })
        .filter_map(|t| project.terminal_owner(t))
        .map(|d| project.device(d).unwrap().subsystem())
        .collect();
    let mut device = Device::new(
        ids.device,
        format!("-J{}", &ids.device.to_string()[26..]),
        [Terminal::new(ids.terminal, "1")?],
    )?
    .with_kind(DeviceKind::Junction);
    if scopes.len() == 1
        && let Some(Some(scope)) = scopes.first()
    {
        device = device.in_subsystem(*scope);
    }
    Ok(device)
}
