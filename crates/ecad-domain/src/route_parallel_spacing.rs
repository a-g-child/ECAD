//! Separate local orthogonal fan bends after moving one end of a parallel terminal bank.
//!
//! This operates only on the affected route union and simple bank-to-bank corridors.
//! It never changes attachments, interprets crossings as junctions, or reroutes obstacles.
use crate::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Axis {
    Horizontal,
    Vertical,
}
impl Axis {
    fn uv(self, p: DrawingPoint) -> (i128, i128) {
        match self {
            Self::Horizontal => (p.x.into(), p.y.into()),
            Self::Vertical => (p.y.into(), p.x.into()),
        }
    }
    fn point(self, u: i128, v: i128) -> Result<DrawingPoint, DrawingError> {
        let u = i64::try_from(u).map_err(|_| DrawingError::CoordinateOverflow)?;
        let v = i64::try_from(v).map_err(|_| DrawingError::CoordinateOverflow)?;
        Ok(match self {
            Self::Horizontal => DrawingPoint { x: u, y: v },
            Self::Vertical => DrawingPoint { x: v, y: u },
        })
    }
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Bank {
    view: ViewId,
    axis: Axis,
    fixed_u: i128,
    moving_u: i128,
    separation_v: i128,
    delta_u: i128,
    delta_v: i128,
}
struct Member {
    route: usize,
    fixed_end: usize,
    fixed_v: i128,
}

/// Whether the original path is a straight or single fan transition (u-v-u).
/// Collinear authored waypoints may be retained by the ordinary move; classification
/// alone uses simplified geometry. More complex authored detours are not replaced.
fn corridor(route: &DrawingRoute, end: usize, axis: Axis) -> bool {
    let mut points = route.simplified().points;
    if end == 1 {
        points.reverse();
    }
    let (a, b) = (
        axis.uv(points[0]),
        axis.uv(*points.last().expect("valid route")),
    );
    let lane = match points.as_slice() {
        [_, _] => return a.1 == b.1,
        [_, p, _] => {
            let p = axis.uv(*p);
            if (p.1 == a.1 && p.0 == b.0) || (p.0 == a.0 && p.1 == b.1) {
                p.0
            } else {
                return false;
            }
        }
        [_, p, q, _] => {
            let (p, q) = (axis.uv(*p), axis.uv(*q));
            if p.1 != a.1 || q.1 != b.1 || p.0 != q.0 {
                return false;
            }
            p.0
        }
        _ => return false,
    };
    lane >= a.0.min(b.0) && lane <= a.0.max(b.0)
}

/// Axis-aligned segment distance, compared without floating point or overflowing squares.
fn too_close(
    a: DrawingPoint,
    b: DrawingPoint,
    c: DrawingPoint,
    d: DrawingPoint,
    gap: i128,
) -> bool {
    let distance = |a: i64, b: i64, c: i64, d: i64| {
        (i128::from(a.min(b)).max(i128::from(c.min(d)))
            - i128::from(a.max(b)).min(i128::from(c.max(d))))
        .max(0)
        .unsigned_abs()
    };
    let dx = distance(a.x, b.x, c.x, d.x);
    let dy = distance(a.y, b.y, c.y, d.y);
    let gap = gap.unsigned_abs();
    if dx >= gap || dy >= gap {
        return false;
    }
    // Each coordinate difference is smaller than a positive i64-span pitch, so
    // its square fits u128. Subtract before comparing to avoid overflowing a sum.
    dy * dy < gap * gap - dx * dx
}
fn conflict(a: &DrawingRoute, b: &DrawingRoute, gap: i128) -> bool {
    a.points.windows(2).any(|a| {
        b.points
            .windows(2)
            .any(|b| too_close(a[0], a[1], b[0], b[1], gap))
    })
}

/// Repair crowded members together, retaining already separated authored geometry.
/// Actual movement deltas, rather than selection membership, identify the fixed end.
/// All calculations and writes target a transient layout, before atomic validation.
pub(crate) fn separate(
    drawing: &DrawingDocument,
    layout: &mut RouteLayout,
    deltas: &BTreeMap<AnchorId, (i128, i128)>,
) -> Result<(), ModelError> {
    let banks = affected_banks(drawing, layout, deltas);
    for (bank, mut members) in banks {
        if members.len() < 2 {
            continue;
        }
        members.sort_by_key(|m| (m.fixed_v, layout.routes[m.route].id));
        // Shared/coincident terminal positions require an explicit branch policy, not
        // inferred independent channels. They cannot establish a pin-spacing intent.
        if members.windows(2).any(|m| m[0].fixed_v == m[1].fixed_v) {
            continue;
        }
        let gap = members
            .windows(2)
            .map(|m| m[1].fixed_v - m[0].fixed_v)
            .min()
            .expect("parallel bank");
        let mut groups = crowded_components(&members, layout, gap);
        for index in 0..groups.len() {
            if groups[index].is_empty() {
                continue;
            }
            let needs_escape = groups[index]
                .iter()
                .any(|i| short_escape(bank, &members[*i], layout));
            if groups[index].len() < 2 && !needs_escape {
                continue;
            }
            loop {
                spread(bank, &members, &groups[index], layout)?;
                // Adding a straight escape can crowd an otherwise clear neighbouring
                // lane. Bring that component into the same allocation and try again.
                let neighbour = (0..groups.len()).find(|other| {
                    *other != index
                        && groups[index].iter().any(|a| {
                            groups[*other].iter().any(|b| {
                                conflict(
                                    &layout.routes[members[*a].route],
                                    &layout.routes[members[*b].route],
                                    gap,
                                )
                            })
                        })
                });
                let Some(neighbour) = neighbour else { break };
                let added = std::mem::take(&mut groups[neighbour]);
                groups[index].extend(added);
            }
        }
        // A repaired component must not collide with an already authored neighbouring
        // channel in this same bank. Refuse the candidate rather than hiding a new overlap.
        for (index, member) in members.iter().enumerate() {
            if members[index + 1..].iter().any(|other| {
                conflict(
                    &layout.routes[member.route],
                    &layout.routes[other.route],
                    gap,
                )
            }) {
                return Err(RouteError::ParallelClearance.into());
            }
        }
    }
    Ok(())
}

/// Minimum straight run at either end of a generated fan, in drawing micrometres.
const CONNECTOR_ESCAPE_UM: i128 = 5_000;

fn short_escape(bank: Bank, member: &Member, layout: &RouteLayout) -> bool {
    if bank.separation_v + bank.delta_v == 0 {
        return false;
    }
    let mut points = layout.routes[member.route].simplified().points;
    if member.fixed_end == 1 {
        points.reverse();
    }
    let (a, b) = (
        bank.axis.uv(points[0]),
        bank.axis.uv(*points.last().expect("route end")),
    );
    let (next, previous) = (
        bank.axis.uv(points[1]),
        bank.axis.uv(points[points.len() - 2]),
    );
    let direction = (bank.moving_u - bank.fixed_u).signum();
    let departure = if a.1 == next.1 {
        (next.0 - a.0) * direction
    } else {
        0
    };
    let arrival = if b.1 == previous.1 {
        (b.0 - previous.0) * direction
    } else {
        0
    };
    departure < CONNECTOR_ESCAPE_UM || arrival < CONNECTOR_ESCAPE_UM
}

fn crowded_components(members: &[Member], layout: &RouteLayout, gap: i128) -> Vec<Vec<usize>> {
    let mut visited = vec![false; members.len()];
    let mut groups = Vec::new();
    for first in 0..members.len() {
        if visited[first] {
            continue;
        }
        visited[first] = true;
        let mut component = vec![first];
        let mut next = 0;
        while next < component.len() {
            let source = component[next];
            for candidate in 0..members.len() {
                if !visited[candidate]
                    && conflict(
                        &layout.routes[members[source].route],
                        &layout.routes[members[candidate].route],
                        gap,
                    )
                {
                    visited[candidate] = true;
                    component.push(candidate);
                }
            }
            next += 1;
        }
        groups.push(component);
    }
    groups
}

/// Allocate lanes from the terminal pitch, with the longest stub trailing the turn.
fn spread(
    bank: Bank,
    members: &[Member],
    component: &[usize],
    layout: &mut RouteLayout,
) -> Result<(), ModelError> {
    let low = component
        .iter()
        .map(|i| members[*i].fixed_v)
        .min()
        .expect("component");
    let high = component
        .iter()
        .map(|i| members[*i].fixed_v)
        .max()
        .expect("component");
    let direction = (bank.moving_u - bank.fixed_u).signum();
    let available = (bank.moving_u + bank.delta_u - bank.fixed_u) * direction;
    if available < high - low + 2 * CONNECTOR_ESCAPE_UM {
        return Err(RouteError::ParallelClearance.into());
    }
    let separation = bank.separation_v + bank.delta_v;
    // Opposite sides of the turn retain their pin order: the wire trailing
    // the perpendicular movement takes the longest departure stub.
    for &index in component {
        let member = &members[index];
        let offset = if separation > 0 {
            high - member.fixed_v
        } else {
            member.fixed_v - low
        };
        let lane = bank.fixed_u + direction * (CONNECTOR_ESCAPE_UM + offset);
        let mut points = Vec::new();
        for point in [
            bank.axis.point(bank.fixed_u, member.fixed_v)?,
            bank.axis.point(lane, member.fixed_v)?,
            bank.axis.point(lane, member.fixed_v + separation)?,
            bank.axis
                .point(bank.moving_u + bank.delta_u, member.fixed_v + separation)?,
        ] {
            if points.last() != Some(&point) {
                points.push(point);
            }
        }
        if member.fixed_end == 1 {
            points.reverse();
        }
        layout.routes[member.route].points = points;
    }
    Ok(())
}

/// Classify only simple corridors whose moving bank has one common translation.
fn affected_banks(
    drawing: &DrawingDocument,
    layout: &RouteLayout,
    deltas: &BTreeMap<AnchorId, (i128, i128)>,
) -> BTreeMap<Bank, Vec<Member>> {
    let mut banks = BTreeMap::<Bank, Vec<Member>>::new();
    for (index, route) in layout.routes.iter().enumerate() {
        let old = drawing.route(route.id).expect("affected route");
        if old.mode != RouteMode::Orthogonal || old.anchors.iter().any(Option::is_none) {
            continue;
        }
        let moves = old
            .anchors
            .map(|id| id.and_then(|id| deltas.get(&id).copied()).unwrap_or((0, 0)));
        let moving_end = match moves {
            [(0, 0), b] if b != (0, 0) => 1,
            [a, (0, 0)] if a != (0, 0) => 0,
            _ => continue,
        };
        let fixed_end = 1 - moving_end;
        let fixed = old.points[if fixed_end == 0 {
            0
        } else {
            old.points.len() - 1
        }];
        let moving = old.points[if moving_end == 0 {
            0
        } else {
            old.points.len() - 1
        }];
        for axis in [Axis::Horizontal, Axis::Vertical] {
            let (fu, fv) = axis.uv(fixed);
            let (mu, mv) = axis.uv(moving);
            let (du, dv) = match axis {
                Axis::Horizontal => moves[moving_end],
                Axis::Vertical => {
                    let (x, y) = moves[moving_end];
                    (y, x)
                }
            };
            if fu == mu || !corridor(old, fixed_end, axis) {
                continue;
            }
            banks
                .entry(Bank {
                    view: old.view,
                    axis,
                    fixed_u: fu,
                    moving_u: mu,
                    separation_v: mv - fv,
                    delta_u: du,
                    delta_v: dv,
                })
                .or_default()
                .push(Member {
                    route: index,
                    fixed_end,
                    fixed_v: fv,
                });
        }
    }
    banks
}
