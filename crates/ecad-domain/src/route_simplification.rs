//! Cosmetic path reduction and connected segment removal; electrical topology is untouched.
use crate::{DrawingPoint, DrawingRoute, RouteError, RouteMode};

/// Remove duplicates and between-points on straight legs without erasing reversals.
/// Axis comparisons avoid cross-product overflow at the full signed coordinate range.
pub(crate) fn simplified(source: &[DrawingPoint]) -> Vec<DrawingPoint> {
    let mut points: Vec<DrawingPoint> = Vec::new();
    for &point in source {
        if points.last() == Some(&point) {
            continue;
        }
        while points.len() >= 2 {
            let a = points[points.len() - 2];
            let b = points[points.len() - 1];
            let between = (a.x == b.x
                && b.x == point.x
                && b.y >= a.y.min(point.y)
                && b.y <= a.y.max(point.y))
                || (a.y == b.y
                    && b.y == point.y
                    && b.x >= a.x.min(point.x)
                    && b.x <= a.x.max(point.x));
            if !between {
                break;
            }
            points.pop();
        }
        points.push(point);
    }
    points
}

pub(crate) fn remove_segment(
    route: &DrawingRoute,
    index: usize,
) -> Result<Vec<DrawingPoint>, RouteError> {
    if index >= route.points.len().saturating_sub(1) {
        return Err(RouteError::InvalidIndex(route.id));
    }
    let left = index.saturating_sub(1);
    let right = (index + 2).min(route.points.len() - 1);
    let a = route.points[left];
    let b = route.points[right];
    let mut candidates = Vec::new();
    // Incoming direction is the deterministic tie-breaker. Both elbows are tried
    // so removal never silently reconstructs the very section being removed.
    let horizontal = route.points[left].y == route.points[left + 1].y;
    for horizontal in [horizontal, !horizontal] {
        let mut points = route.points[..=left].to_vec();
        if route.mode == RouteMode::Orthogonal && a.x != b.x && a.y != b.y {
            points.push(if horizontal {
                DrawingPoint { x: b.x, y: a.y }
            } else {
                DrawingPoint { x: a.x, y: b.y }
            });
        }
        points.extend_from_slice(&route.points[right..]);
        let points = simplified(&points);
        if points.len() >= 2 && points.len() < route.points.len() {
            let mut candidate = route.clone();
            candidate.points = points.clone();
            if candidate.validate_geometry().is_ok() {
                candidates.push(points);
            }
        }
    }
    candidates
        .into_iter()
        .min_by_key(Vec::len)
        .ok_or(RouteError::SegmentRequired(route.id))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn p(x: i64, y: i64) -> DrawingPoint {
        DrawingPoint { x, y }
    }
    #[test]
    fn reductions_preserve_endpoints_and_reversals_at_extreme_coordinates() {
        assert_eq!(
            simplified(&[p(i64::MIN, 0), p(0, 0), p(i64::MAX, 0)]),
            [p(i64::MIN, 0), p(i64::MAX, 0)]
        );
        assert_eq!(
            simplified(&[p(0, i64::MIN), p(0, 0), p(0, i64::MAX)]),
            [p(0, i64::MIN), p(0, i64::MAX)]
        );
        let reversal = [p(0, 0), p(-10, 0), p(20, 0)];
        assert_eq!(simplified(&reversal), reversal);
        let diagonal = [p(0, 0), p(10, 10), p(20, 20)];
        assert_eq!(simplified(&diagonal), diagonal);
        assert_eq!(
            simplified(&[p(0, 0), p(0, 0), p(5, 0), p(10, 0), p(10, 10)]),
            [p(0, 0), p(10, 0), p(10, 10)]
        );
    }
}
