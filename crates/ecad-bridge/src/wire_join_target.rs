//! Deterministic typed wire-end/section targets in exact document coordinates.
use crate::{
    dto::*,
    placement::{self, CursorInput},
    wire_connector::WireConnector,
};
use ecad_app::*;
use ecad_domain::*;
use serde::Deserialize;
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum JoinInput {
    FreeEnd {
        route: String,
        end: String,
        position: [String; 2],
    },
    Section {
        route: String,
        segment: usize,
        position: [String; 2],
    },
}
#[derive(Clone)]
pub(crate) struct JoinTarget {
    pub target: WireJoinTarget,
    pub row: WireConnector,
}
impl JoinTarget {
    pub(super) fn blocked_message(&self, project: &Project, error: WireJoinError) -> String {
        let WireJoinTarget::Section { route, .. } = self.target else {
            return crate::wire_feedback::join(project, error);
        };
        let is_cable = project
            .drawing()
            .route(route)
            .is_some_and(|route| project.conductor_cable(route.conductor).is_some());
        let target = if is_cable { "cable" } else { "wire" };
        format!(
            "Can’t join to the middle of this {target}. Choose a free end, device pin or junction."
        )
    }
}
fn position(p: &[String; 2]) -> Result<DrawingPoint, BridgeError> {
    Ok(DrawingPoint {
        x: p[0].parse().map_err(|e| BridgeError::new("join", e))?,
        y: p[1].parse().map_err(|e| BridgeError::new("join", e))?,
    })
}
fn end(value: &str) -> Result<End, BridgeError> {
    match value {
        "A" => Ok(End::A),
        "B" => Ok(End::B),
        _ => Err(BridgeError::new("join", "Choose wire end A or B")),
    }
}
fn target(
    project: &Project,
    view: ViewId,
    excluded: Option<ConductorId>,
    id: RouteId,
    which: Option<End>,
    index: Option<usize>,
    p: DrawingPoint,
) -> Option<JoinTarget> {
    let route = project.drawing().route(id)?;
    if route.view != view || Some(route.conductor) == excluded {
        return None;
    }
    let wire = project.conductor(route.conductor)?;
    let (kind, label, target, end, segment) = if let Some(e) = which {
        let slot = usize::from(e == End::B);
        let expected = if slot == 0 {
            route.points[0]
        } else {
            *route.points.last()?
        };
        if wire.endpoint(e).is_some() || route.anchors[slot].is_some() || p != expected {
            return None;
        }
        (
            "free_end",
            "Click to join floating end",
            WireJoinTarget::FreeEnd { route: id, end: e },
            Some(if e == End::A { "A" } else { "B" }.to_owned()),
            None,
        )
    } else {
        let i = index?;
        let a = *route.points.get(i)?;
        let b = *route.points.get(i + 1)?;
        if !wire_join_point_on_segment(a, b, p)
            || p == route.points[0]
            || Some(&p) == route.points.last()
        {
            return None;
        }
        (
            "section",
            "Click to create T junction",
            WireJoinTarget::Section {
                route: id,
                index: i,
                point: p,
            },
            None,
            Some(i),
        )
    };
    let detail = project
        .conductor_cable(wire.id())
        .and_then(|id| project.cable(id))
        .map(|c| format!(" · cable {}", c.designation()))
        .unwrap_or_default();
    let number = project
        .wire_number(wire.id())
        .map(|n| format!(" · wire {n}"))
        .unwrap_or_default();
    Some(JoinTarget {
        target,
        row: WireConnector {
            target: ObjectRef::Route(id).into(),
            position: [p.x.to_string(), p.y.to_string()],
            label: format!("{label}{detail}{number}"),
            kind: kind.into(),
            end,
            segment,
            available: true,
        },
    })
}
pub(crate) fn resolve(
    session: &Session,
    view: ViewId,
    excluded: Option<ConductorId>,
    direct: Option<&JoinInput>,
    input: &CursorInput,
) -> Result<Option<JoinTarget>, BridgeError> {
    let project = session.project();
    if let Some(direct) = direct {
        let (id, which, index, p) = match direct {
            JoinInput::FreeEnd {
                route,
                end: e,
                position: p,
            } => (
                route.parse().map_err(|e| BridgeError::new("join", e))?,
                Some(end(e)?),
                None,
                position(p)?,
            ),
            JoinInput::Section {
                route,
                segment,
                position: p,
            } => (
                route.parse().map_err(|e| BridgeError::new("join", e))?,
                None,
                Some(*segment),
                position(p)?,
            ),
        };
        return target(project, view, excluded, id, which, index, p)
            .map(Some)
            .ok_or_else(|| {
                BridgeError::new(
                    "join",
                    "The captured wire join target is no longer available",
                )
            });
    }
    if input.suppressed || input.exact {
        return Ok(None);
    }
    let raw = placement::resolve(
        session,
        view,
        CursorInput {
            exact: true,
            ..input.clone()
        },
        None,
    )?
    .position;
    let tolerance = u128::from(input.tolerance_um);
    let distance = |p: DrawingPoint| {
        let dx = (i128::from(p.x) - i128::from(raw.x)).unsigned_abs();
        let dy = (i128::from(p.y) - i128::from(raw.y)).unsigned_abs();
        if dx > tolerance || dy > tolerance {
            None
        } else {
            let d = dx * dx + dy * dy;
            (d <= tolerance * tolerance).then_some(d)
        }
    };
    let mut candidates = Vec::new();
    for route in project
        .drawing()
        .routes()
        .filter(|r| r.view == view && Some(r.conductor) != excluded)
    {
        for (e, p) in [
            (End::A, route.points[0]),
            (End::B, *route.points.last().unwrap()),
        ] {
            if let Some(d) = distance(p)
                && let Some(t) = target(project, view, excluded, route.id, Some(e), None, p)
            {
                candidates.push(((0, d, route.id, usize::from(e == End::B)), t));
            }
        }
        for (i, pair) in route.points.windows(2).enumerate() {
            if let Some(p) = closest(pair[0], pair[1], raw)
                && let Some(d) = distance(p)
                && let Some(t) = target(project, view, excluded, route.id, None, Some(i), p)
            {
                candidates.push(((1, d, route.id, i), t));
            }
        }
    }
    candidates.sort_by_key(|(key, _)| *key);
    Ok(candidates.into_iter().next().map(|(_, t)| t))
}
// Nearest integer lattice point on the exact segment; no display floats establish a join.
fn closest(a: DrawingPoint, b: DrawingPoint, p: DrawingPoint) -> Option<DrawingPoint> {
    let dx = i128::from(b.x) - i128::from(a.x);
    let dy = i128::from(b.y) - i128::from(a.y);
    let (mut x, mut y) = (dx.unsigned_abs(), dy.unsigned_abs());
    while y != 0 {
        (x, y) = (y, x % y);
    }
    if x == 0 {
        return None;
    }
    let steps = i128::try_from(x).ok()?;
    let (sx, sy) = (dx / steps, dy / steps);
    let norm = sx.checked_mul(sx)?.checked_add(sy.checked_mul(sy)?)?;
    let dot = (i128::from(p.x) - i128::from(a.x))
        .checked_mul(sx)?
        .checked_add((i128::from(p.y) - i128::from(a.y)).checked_mul(sy)?)?;
    let k = dot.checked_add(norm / 2)?.div_euclid(norm).clamp(0, steps);
    Some(DrawingPoint {
        x: i64::try_from(i128::from(a.x).checked_add(sx.checked_mul(k)?)?).ok()?,
        y: i64::try_from(i128::from(a.y).checked_add(sy.checked_mul(k)?)?).ok()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn p(x: i64, y: i64) -> DrawingPoint {
        DrawingPoint { x, y }
    }
    #[test]
    fn diagonal_projection_is_an_exact_lattice_point_and_extremes_never_wrap() {
        assert_eq!(closest(p(0, 0), p(10, 10), p(6, 5)), Some(p(6, 6)));
        assert_eq!(
            closest(p(i64::MIN, i64::MIN), p(i64::MAX, i64::MAX), p(0, 0)),
            Some(p(0, 0))
        );
        assert_eq!(
            closest(p(i64::MIN, i64::MIN), p(i64::MAX, i64::MAX - 1), p(0, 0)),
            None
        );
        assert_eq!(closest(p(2, 2), p(2, 2), p(2, 2)), None);
    }
}
