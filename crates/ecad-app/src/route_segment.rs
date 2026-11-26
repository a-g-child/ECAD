//! Geometry-only wire segment and waypoint proposals, preserving exact endpoint bindings and document history.
use crate::{Revision, Session};
use ecad_domain::*;

/// An immutable, validated segment or waypoint edit at its originating session revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteSegmentPreview {
    revision: Revision,
    route: DrawingRoute,
}
impl RouteSegmentPreview {
    /// Captured original session revision, including for a no-op.
    pub fn revision(&self) -> Revision {
        self.revision
    }
    /// Complete proposed route; electrical identity, anchors, view and appearance are unchanged.
    pub fn route(&self) -> &DrawingRoute {
        &self.route
    }
}
/// Find the nearest orthogonal segment within an inclusive document-space tolerance.
/// Ties choose the lowest original segment index; large signed coordinates use checked wide distances.
/// # Errors
/// Rejects invalid route geometry and non-orthogonal routes.
pub fn nearest_route_segment(
    route: &DrawingRoute,
    position: DrawingPoint,
    tolerance_um: u32,
) -> Result<Option<usize>, RouteError> {
    if route.mode != RouteMode::Orthogonal {
        return Err(RouteError::OrthogonalRequired(route.id));
    }
    route.validate_geometry()?;
    let tolerance = u128::from(tolerance_um);
    Ok(route
        .points
        .windows(2)
        .enumerate()
        .filter_map(|(index, pair)| {
            let a = pair[0];
            let b = pair[1];
            let x = position.x.clamp(a.x.min(b.x), a.x.max(b.x));
            let y = position.y.clamp(a.y.min(b.y), a.y.max(b.y));
            let dx = (i128::from(position.x) - i128::from(x)).unsigned_abs();
            let dy = (i128::from(position.y) - i128::from(y)).unsigned_abs();
            if dx > tolerance || dy > tolerance {
                return None;
            }
            let distance = dx * dx + dy * dy;
            (distance <= tolerance * tolerance).then_some((distance, index))
        })
        .min()
        .map(|(_, index)| index))
}
/// Preview perpendicular segment movement with local elbows and fixed attached endpoints.
/// Uses the domain's existing MoveSegment rule and validates the complete resulting project.
/// # Errors
/// Rejects missing routes, invalid indices/modes, invalid geometry and electrical attachment changes.
pub fn preview_route_segment(
    session: &Session,
    route: RouteId,
    index: usize,
    coordinate_um: i64,
) -> Result<RouteSegmentPreview, ModelError> {
    preview_edit(
        session,
        route,
        RouteEdit::MoveSegment {
            index,
            coordinate_um,
        },
    )
}
/// Preview an interior waypoint movement with local elbows and fixed neighboring vertices.
/// Electrical bindings and all other views remain unchanged.
/// # Errors
/// Rejects endpoint indices, invalid geometry and invalid project attachments.
pub fn preview_route_waypoint(
    session: &Session,
    route: RouteId,
    index: usize,
    position: DrawingPoint,
) -> Result<RouteSegmentPreview, ModelError> {
    preview_edit(session, route, RouteEdit::MoveWaypoint { index, position })
}
/// Preview removal of one section with a connected replacement and fixed endpoint positions.
/// # Errors
/// Rejects unavailable routes/indices and sections without a shorter valid connected replacement.
pub fn preview_remove_route_segment(
    session: &Session,
    route: RouteId,
    index: usize,
) -> Result<RouteSegmentPreview, ModelError> {
    preview_edit(session, route, RouteEdit::RemoveSegment { index })
}
fn preview_edit(
    session: &Session,
    route: RouteId,
    edit: RouteEdit,
) -> Result<RouteSegmentPreview, ModelError> {
    let original = session
        .project()
        .drawing()
        .route(route)
        .ok_or(RouteError::MissingRoute(route))?;
    let changed = original.edited(&edit)?;
    let mut candidate = session.project().clone();
    candidate.replace_drawing_route(changed.clone())?;
    candidate.validate()?;
    Ok(RouteSegmentPreview {
        revision: session.revision(),
        route: changed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn route(points: &[(i64, i64)]) -> DrawingRoute {
        DrawingRoute {
            id: RouteId::new(1).unwrap(),
            view: ViewId::new(1).unwrap(),
            conductor: ConductorId::new(1).unwrap(),
            anchors: [
                Some(AnchorId::new(1).unwrap()),
                Some(AnchorId::new(2).unwrap()),
            ],
            points: points.iter().map(|&(x, y)| DrawingPoint { x, y }).collect(),
            mode: RouteMode::Orthogonal,
            appearance: Appearance::default(),
        }
    }
    #[test]
    fn segment_pick_is_inclusive_nearest_and_stable_at_elbow_ties() {
        let r = route(&[(0, 0), (100, 0), (100, 100)]);
        assert_eq!(
            nearest_route_segment(&r, DrawingPoint { x: 50, y: 10 }, 10).unwrap(),
            Some(0)
        );
        assert_eq!(
            nearest_route_segment(&r, DrawingPoint { x: 50, y: 11 }, 10).unwrap(),
            None
        );
        assert_eq!(
            nearest_route_segment(&r, DrawingPoint { x: 98, y: 3 }, 10).unwrap(),
            Some(1)
        );
        assert_eq!(
            nearest_route_segment(&r, DrawingPoint { x: 100, y: 0 }, 0).unwrap(),
            Some(0)
        );
        assert_eq!(
            nearest_route_segment(&r, DrawingPoint { x: 103, y: -4 }, 5).unwrap(),
            Some(0)
        );
    }
    #[test]
    fn pick_handles_full_integer_span_and_rejects_free_or_invalid_routes() {
        let mut r = route(&[(i64::MIN, i64::MIN), (i64::MAX, i64::MIN)]);
        assert_eq!(
            nearest_route_segment(
                &r,
                DrawingPoint {
                    x: i64::MAX,
                    y: i64::MAX
                },
                u32::MAX
            )
            .unwrap(),
            None
        );
        assert_eq!(
            nearest_route_segment(&r, DrawingPoint { x: 0, y: i64::MIN }, 0).unwrap(),
            Some(0)
        );
        r.mode = RouteMode::Free;
        assert!(nearest_route_segment(&r, DrawingPoint { x: 0, y: 0 }, 1).is_err());
        r.mode = RouteMode::Orthogonal;
        r.points[1] = r.points[0];
        assert!(nearest_route_segment(&r, DrawingPoint { x: 0, y: 0 }, 1).is_err());
    }
}
