//! Pointer-local line construction on retained finite segments and axis-aligned ellipses.
use crate::drafting_intersections::{diff, point, roots};
use crate::{DrawingPoint as Point, SnapPrimitive};

/// Relation used to construct the end of a new graphical line.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LineRelation {
    /// Foot of a normal from the accepted line start.
    Perpendicular,
    /// Contact point of a tangent from the accepted line start.
    Tangent,
    /// Point on the finite outline closest to the pointer.
    Nearest,
}

/// Constrain a pointer to the nearest ray through the accepted start, in document units.
#[derive(Clone, Copy)]
pub enum LineTracking {
    /// Horizontal or vertical, retaining the pointer's coordinate on the chosen axis.
    Ortho,
    /// Rays at 15 degree intervals.
    Polar15,
    /// Rays at 30 degree intervals.
    Polar30,
    /// Rays at 45 degree intervals.
    Polar45,
}

impl LineTracking {
    /// Project onto the nearest ray. Return None if the endpoint exceeds drawing coordinates.
    pub fn endpoint(self, start: Point, cursor: Point) -> Option<Point> {
        let step = match self {
            Self::Ortho => 90,
            Self::Polar15 => 15,
            Self::Polar30 => 30,
            Self::Polar45 => 45,
        };
        let dx = diff(cursor.x, start.x);
        let dy = diff(cursor.y, start.y);
        let degrees = (dy.atan2(dx).to_degrees() / f64::from(step)).round() as i32 * step;
        match degrees.rem_euclid(180) {
            0 => Some(Point {
                x: cursor.x,
                y: start.y,
            }),
            90 => Some(Point {
                x: start.x,
                y: cursor.y,
            }),
            diagonal @ (45 | 135) => {
                let sign = if diagonal == 45 { 1 } else { -1 };
                let dx = i128::from(cursor.x) - i128::from(start.x);
                let dy = i128::from(cursor.y) - i128::from(start.y);
                let along = (dx + sign * dy + 1).div_euclid(2);
                Some(Point {
                    x: i64::try_from(i128::from(start.x) + along).ok()?,
                    y: i64::try_from(i128::from(start.y) + sign * along).ok()?,
                })
            }
            _ => {
                let (sin, cos) = f64::from(degrees).to_radians().sin_cos();
                let projection = dx * cos + dy * sin;
                point(start, projection * cos, projection * sin)
            }
        }
    }
}

/// Collect the closest qualifying contact within a circular capture window.
pub struct LineCapture {
    relation: LineRelation,
    start: Point,
    cursor: Point,
    radius: u32,
    best: Option<(u128, i64, i64)>,
}

impl LineCapture {
    /// Begin a transient query in document micrometres.
    pub fn new(relation: LineRelation, start: Point, cursor: Point, radius: u32) -> Self {
        Self {
            relation,
            start,
            cursor,
            radius,
            best: None,
        }
    }
    /// Visit a route or graphical path in the active editor.
    pub fn path(&mut self, points: &[Point]) {
        for pair in points.windows(2) {
            self.consider(SnapPrimitive::Segment(pair[0], pair[1]));
        }
    }
    /// Visit the visible geometry of rectangular or free path artwork.
    pub fn artwork_path(&mut self, points: &[Point], radii: [u32; 4]) {
        if let Some(sides) = crate::DrawingRectangle::rounded_sides(points, radii) {
            for (side, arc) in sides {
                self.consider(side);
                if let Some(arc) = arc {
                    self.consider(arc);
                }
            }
        } else {
            self.path(points);
        }
    }
    /// Visit one primitive. Bounds outside the pointer window need no equation solving.
    pub fn consider(&mut self, shape: SnapPrimitive) {
        let (a, b) = shape.bounds();
        let p = self.cursor;
        let radius = u64::from(self.radius);
        if p.x.abs_diff(p.x.clamp(a.x, b.x)) > radius || p.y.abs_diff(p.y.clamp(a.y, b.y)) > radius
        {
            return;
        }
        let reference = if self.relation == LineRelation::Nearest {
            p
        } else {
            self.start
        };
        let contacts = match shape {
            SnapPrimitive::Segment(s, e) => {
                if self.relation == LineRelation::Tangent || s == e {
                    return;
                }
                let (dx, dy) = (diff(e.x, s.x), diff(e.y, s.y));
                let t = (diff(reference.x, s.x) * dx + diff(reference.y, s.y) * dy)
                    / (dx * dx + dy * dy);
                if self.relation == LineRelation::Perpendicular && !(0. ..=1.).contains(&t) {
                    return;
                }
                let t = t.clamp(0., 1.);
                point(s, t * dx, t * dy).into_iter().collect()
            }
            SnapPrimitive::Ellipse(..) => ellipse_contacts(a, b, reference, p, self.relation),
            SnapPrimitive::QuarterCircle { centre, corner } => {
                let Some(curve) = shape.supporting_curve() else {
                    return;
                };
                let (min, max) = curve.bounds();
                let mut contacts = ellipse_contacts(min, max, reference, p, self.relation);
                contacts.retain(|hit| shape.includes_quadrant(*hit));
                if self.relation == LineRelation::Nearest {
                    contacts.extend([
                        Point {
                            x: centre.x,
                            y: corner.y,
                        },
                        Point {
                            x: corner.x,
                            y: centre.y,
                        },
                    ]);
                }
                contacts
            }
        };
        for hit in contacts {
            if hit == self.start {
                continue;
            }
            let (x, y) = (hit.x.abs_diff(p.x), hit.y.abs_diff(p.y));
            if x > radius || y > radius {
                continue;
            }
            let distance = u128::from(x).pow(2) + u128::from(y).pow(2);
            let rank = (distance, hit.x, hit.y);
            if distance <= u128::from(radius).pow(2) && self.best.is_none_or(|old| rank < old) {
                self.best = Some(rank);
            }
        }
    }
    /// Exact rounded target for the retained preview.
    pub fn position(&self) -> Option<Point> {
        self.best.map(|(_, x, y)| Point { x, y })
    }
}

fn ellipse_contacts(
    a: Point,
    b: Point,
    reference: Point,
    cursor: Point,
    relation: LineRelation,
) -> Vec<Point> {
    let (rx, ry) = (diff(b.x, a.x) / 2., diff(b.y, a.y) / 2.);
    if rx == 0. || ry == 0. {
        return vec![];
    }
    let (x, y) = (diff(reference.x, a.x) - rx, diff(reference.y, a.y) - ry);
    let mut contacts = Vec::new();
    let mut add = |cos: f64, sin: f64| {
        if let Some(hit) = point(a, rx * (1. + cos), ry * (1. + sin)) {
            contacts.push(hit);
        }
    };
    if relation == LineRelation::Tangent {
        // In unit-circle coordinates the tangent contacts satisfy dot(reference, contact) = 1.
        let (u, v) = (x / rx, y / ry);
        let len = u.hypot(v);
        if len <= 1. {
            return contacts;
        }
        let along = 1. / len;
        let across = ((1. - along) * (1. + along)).sqrt();
        for side in [-across, across] {
            add((u * along - v * side) / len, (v * along + u * side) / len);
        }
    } else if rx == ry {
        let (mut u, mut v) = (x, y);
        if u == 0. && v == 0. {
            u = diff(cursor.x, a.x) - rx;
            v = diff(cursor.y, a.y) - ry;
        }
        let len = u.hypot(v);
        if len > 0. {
            add(u / len, v / len);
            if relation == LineRelation::Perpendicular {
                add(-u / len, -v / len);
            }
        }
    } else {
        // Stationary distance requires (curve-reference) dot curve' = 0.
        // Solve on two rational semicircles, including the axis extrema.
        let delta = ry * ry - rx * rx;
        for sign in [1., -1.] {
            let u = sign * rx * x;
            let v = sign * ry * y;
            for t in roots(&[-v, 2. * (delta + u), 0., 2. * (u - delta), v]) {
                let den = 1. + t * t;
                add(sign * (1. - t * t) / den, sign * 2. * t / den);
            }
        }
    }
    contacts
}

#[cfg(test)]
mod tracking_tests {
    use super::*;

    #[test]
    fn projection_uses_the_accepted_origin_and_checked_coordinates() {
        let start = Point { x: 100, y: -20 };
        let project = |mode: LineTracking, x, y| mode.endpoint(start, Point { x, y }).unwrap();
        assert_eq!(
            project(LineTracking::Ortho, 98, -40),
            Point { x: 100, y: -40 }
        );
        assert_eq!(
            project(LineTracking::Polar45, 95, -16),
            Point { x: 96, y: -16 }
        );
        for (mode, x, y) in [
            (LineTracking::Polar15, 966, 259),
            (LineTracking::Polar30, 866, 500),
        ] {
            let expected = Point {
                x: start.x + x,
                y: start.y + y,
            };
            assert_eq!(mode.endpoint(start, expected), Some(expected));
        }
        assert!(
            LineTracking::Polar45
                .endpoint(
                    Point {
                        x: i64::MAX - 4,
                        y: 0
                    },
                    Point { x: i64::MAX, y: 6 }
                )
                .is_none()
        );
    }
}
