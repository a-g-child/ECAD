//! Local endpoint adjustment shared by wire and cable paths.
use crate::route_geometry::{append, elbow};
use crate::{ConnectionPath, DrawingPoint, PathError, RouteMode};
pub(crate) fn move_end(route: &mut crate::ConnectionPath, end: usize, point: DrawingPoint) {
    if end == 1 {
        route.points.reverse();
    }
    let old = route.points[0];
    let neighbor = route.points[1];
    let mut points = vec![point];
    if route.mode == RouteMode::Free {
        for point in &route.points[1..] {
            append(&mut points, *point);
        }
    } else {
        // Treat the terminal's complete straight leg as the affected region, including
        // explicit collinear waypoints. Move its first bend, preserving the rest of the
        // path. This avoids accumulating a fresh elbow on every up/down anchor move.
        let horizontal = old.y == neighbor.y;
        let mut bend = 1;
        while bend + 1 < route.points.len() {
            let a = route.points[bend];
            let b = route.points[bend + 1];
            if (horizontal && a.y != b.y) || (!horizontal && a.x != b.x) {
                break;
            }
            bend += 1;
        }
        let shifted = |mut p: DrawingPoint| {
            if horizontal {
                p.y = point.y;
            } else {
                p.x = point.x;
            }
            p
        };
        for p in &route.points[1..bend] {
            append(&mut points, shifted(*p));
        }
        if bend + 1 == route.points.len() {
            let fixed = route.points[bend];
            if let Some(elbow) = elbow(point, fixed, old, neighbor) {
                append(&mut points, elbow);
            }
            append(&mut points, fixed);
        } else {
            append(&mut points, shifted(route.points[bend]));
            for p in &route.points[bend + 1..] {
                append(&mut points, *p);
            }
        }
    }
    route.points = points;
    if end == 1 {
        route.points.reverse();
    }
}
impl ConnectionPath {
    /// Move attached ends together, translating every bend for a common offset.
    /// # Errors
    /// Rejects overflow and collapsed/invalid resulting paths without changing this value.
    pub fn reanchored(&self, ends: [DrawingPoint; 2]) -> Result<Self, PathError> {
        self.validate_geometry()?;
        let old = [self.points[0], *self.points.last().expect("validated")];
        let delta = [0, 1].map(|i| {
            (
                i128::from(ends[i].x) - i128::from(old[i].x),
                i128::from(ends[i].y) - i128::from(old[i].y),
            )
        });
        let mut next = self.clone();
        if delta[0] == delta[1] {
            for p in &mut next.points {
                p.x = i64::try_from(i128::from(p.x) + delta[0].0)
                    .map_err(|_| PathError::CoordinateOverflow)?;
                p.y = i64::try_from(i128::from(p.y) + delta[0].1)
                    .map_err(|_| PathError::CoordinateOverflow)?;
            }
        } else {
            for i in 0..2 {
                if old[i] != ends[i] {
                    move_end(&mut next, i, ends[i]);
                }
            }
        }
        next.validate_geometry()?;
        Ok(next)
    }
}
