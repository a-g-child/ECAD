//! Finite drafting intersections in document micrometres, shared by sheets and symbol artwork.
use crate::DrawingPoint as Point;

/// Geometry used by intersection snaps. Ellipses use two opposite bounding-box corners.
#[derive(Clone, Copy)]
pub enum SnapPrimitive {
    /// Finite straight segment.
    Segment(Point, Point),
    /// Axis-aligned circle or ellipse.
    Ellipse(Point, Point),
    /// Circular fillet limited to the quadrant from its centre toward the original rectangle corner.
    QuarterCircle {
        /// Centre of the circle.
        centre: Point,
        /// Intersection of the extended straight sides.
        corner: Point,
    },
}

/// Visit intersecting primitive pairs whose bounding boxes overlap. Stable source keys order each pair.
pub fn visit_drafting_intersections<K: Copy + Ord>(
    mut shapes: Vec<(K, SnapPrimitive)>,
    mut visit: impl FnMut(K, K, Point),
) {
    shapes.sort_by_key(|(key, p)| (p.bounds().0.x, *key));
    for (i, (key, a)) in shapes.iter().enumerate() {
        let right = a.bounds().1.x;
        for (other, b) in &shapes[i + 1..] {
            if b.bounds().0.x > right {
                break;
            }
            for p in a.intersections(*b) {
                visit(*key.min(other), *key.max(other), p);
            }
        }
    }
}

impl SnapPrimitive {
    /// Inclusive axis-aligned bounds in document coordinates.
    pub fn bounds(self) -> (Point, Point) {
        let (Self::Segment(a, b)
        | Self::Ellipse(a, b)
        | Self::QuarterCircle {
            centre: a,
            corner: b,
        }) = self;
        (
            Point {
                x: a.x.min(b.x),
                y: a.y.min(b.y),
            },
            Point {
                x: a.x.max(b.x),
                y: a.y.max(b.y),
            },
        )
    }

    pub(crate) fn supporting_curve(self) -> Option<Self> {
        if let Self::QuarterCircle { centre, corner } = self {
            let r = i64::try_from(centre.x.abs_diff(corner.x)).ok()?;
            Some(Self::Ellipse(
                centre.translated(Point { x: -r, y: -r }).ok()?,
                centre.translated(Point { x: r, y: r }).ok()?,
            ))
        } else {
            Some(self)
        }
    }
    pub(crate) fn includes_quadrant(self, p: Point) -> bool {
        if !matches!(self, Self::QuarterCircle { .. }) {
            return true;
        }
        let (a, b) = self.bounds();
        (a.x..=b.x).contains(&p.x) && (a.y..=b.y).contains(&p.y)
    }

    /// Isolated crossings and tangencies, rounded to the nearest document micrometre.
    /// Overlaps and shared segment endpoints have no separate intersection target.
    pub fn intersections(self, other: Self) -> Vec<Point> {
        let (a, b) = self.bounds();
        let (c, d) = other.bounds();
        if a.x > d.x || c.x > b.x || a.y > d.y || c.y > b.y {
            return vec![];
        }
        if matches!(self, Self::QuarterCircle { .. }) || matches!(other, Self::QuarterCircle { .. })
        {
            let (Some(first), Some(second)) = (self.supporting_curve(), other.supporting_curve())
            else {
                return vec![];
            };
            return first
                .intersections(second)
                .into_iter()
                .filter(|p| self.includes_quadrant(*p) && other.includes_quadrant(*p))
                .collect();
        }
        match (self, other) {
            (Self::Segment(p, q), Self::Segment(r, s)) => {
                segments(p, q, r, s).into_iter().collect()
            }
            (Self::Ellipse(..), Self::Segment(p, q)) => line_ellipse(p, q, a, b),
            (Self::Segment(p, q), Self::Ellipse(..)) => line_ellipse(p, q, c, d),
            (Self::Ellipse(..), Self::Ellipse(..)) if a == c && b == d => vec![],
            _ => ellipses(a, b, c, d),
        }
    }
}

fn segments(a: Point, b: Point, c: Point, d: Point) -> Option<Point> {
    if a == c || a == d || b == c || b == d || a == b || c == d {
        return None;
    }
    // Preserve exact axis crossings even at opposite ends of the signed coordinate range.
    if a.x == b.x && c.y == d.y {
        return Some(Point { x: a.x, y: c.y });
    }
    if a.y == b.y && c.x == d.x {
        return Some(Point { x: c.x, y: a.y });
    }
    let delta = |a: Point, b: Point| {
        (
            i128::from(b.x) - i128::from(a.x),
            i128::from(b.y) - i128::from(a.y),
        )
    };
    let cross = |(x, y): (i128, i128), (u, v): (i128, i128)| {
        x.checked_mul(v)?.checked_sub(y.checked_mul(u)?)
    };
    let ab = delta(a, b);
    let cd = delta(c, d);
    let ac = delta(a, c);
    let den = cross(ab, cd)?;
    if den == 0 {
        return None;
    }
    let t = cross(ac, cd)?;
    let u = cross(ac, ab)?;
    if !((den.min(0)..=den.max(0)).contains(&t) && (den.min(0)..=den.max(0)).contains(&u)) {
        return None;
    }
    let coord = |base: i64, delta: i128| {
        let num = delta.checked_mul(t)?;
        let (num, den) = if den < 0 {
            (num.checked_neg()?, den.checked_neg()?)
        } else {
            (num, den)
        };
        let rem = num.rem_euclid(den);
        i64::try_from(i128::from(base) + num.div_euclid(den) + i128::from(rem >= den - rem)).ok()
    };
    Some(Point {
        x: coord(a.x, ab.0)?,
        y: coord(a.y, ab.1)?,
    })
}

// Translate before converting to floating point so large document origins keep local precision.
pub(crate) fn diff(a: i64, b: i64) -> f64 {
    (i128::from(a) - i128::from(b)) as f64
}
pub(crate) fn point(origin: Point, x: f64, y: f64) -> Option<Point> {
    let coord =
        |base: i64, d: f64| i64::try_from(i128::from(base) + (d + 0.5).floor() as i128).ok();
    Some(Point {
        x: coord(origin.x, x)?,
        y: coord(origin.y, y)?,
    })
}

fn line_ellipse(p: Point, q: Point, a: Point, b: Point) -> Vec<Point> {
    let rx = diff(b.x, a.x) / 2.;
    let ry = diff(b.y, a.y) / 2.;
    if rx == 0. || ry == 0. || p == q {
        return vec![];
    }
    // Scale the ellipse to the unit circle. Project its centre onto the infinite line.
    let x = diff(p.x, a.x) / rx - 1.;
    let y = diff(p.y, a.y) / ry - 1.;
    let dx = diff(q.x, p.x) / rx;
    let dy = diff(q.y, p.y) / ry;
    let len = dx.hypot(dy);
    let (ux, uy) = (dx / len, dy / len);
    let normal = x.mul_add(-uy, y * ux);
    if normal.abs() > 1. + 8. * f64::EPSILON {
        return vec![];
    }
    let half = ((1. - normal.abs()) * (1. + normal.abs())).max(0.).sqrt();
    let mut result = Vec::new();
    for along in [-half, half] {
        let t = along - x.mul_add(ux, y * uy);
        if t < -8. * f64::EPSILON || t > len + 8. * f64::EPSILON {
            continue;
        }
        if let Some(hit) = point(
            a,
            rx * (1. + along * ux - normal * uy),
            ry * (1. + along * uy + normal * ux),
        ) && !result.contains(&hit)
        {
            result.push(hit);
        }
    }
    result
}

// Isolate polynomial roots on [-1,1]. Derivative roots partition the interval into
// monotone sections and expose even-multiplicity roots (tangencies) without tessellation.
pub(crate) fn roots(coeff: &[f64]) -> Vec<f64> {
    let Some(degree) = coeff.iter().rposition(|v| *v != 0.) else {
        return vec![];
    };
    if degree == 0 {
        return vec![];
    }
    if degree == 1 {
        let t = -coeff[0] / coeff[1];
        return if (-1. ..=1.).contains(&t) {
            vec![t]
        } else {
            vec![]
        };
    }
    let value = |x: f64| {
        coeff[..=degree]
            .iter()
            .rev()
            .fold(0_f64, |v, c| v.mul_add(x, *c))
    };
    let tolerance = 16. * f64::EPSILON * coeff.iter().map(|v| v.abs()).sum::<f64>();
    let derivative = (1..=degree)
        .map(|i| i as f64 * coeff[i])
        .collect::<Vec<_>>();
    let mut cuts = vec![-1.];
    cuts.extend(roots(&derivative));
    cuts.push(1.);
    cuts.sort_by(f64::total_cmp);
    let mut result = Vec::new();
    for &x in &cuts {
        if value(x).abs() <= tolerance {
            result.push(x);
        }
    }
    for pair in cuts.windows(2) {
        let (mut lo, mut hi) = (pair[0], pair[1]);
        let (left, right) = (value(lo), value(hi));
        if left.abs() <= tolerance || right.abs() <= tolerance || left.signum() == right.signum() {
            continue;
        }
        for _ in 0..64 {
            let mid = (lo + hi) / 2.;
            if value(mid).signum() == left.signum() {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        result.push((lo + hi) / 2.);
    }
    result
}

fn ellipses(a: Point, b: Point, c: Point, d: Point) -> Vec<Point> {
    let (rx, ry) = (diff(b.x, a.x) / 2., diff(b.y, a.y) / 2.);
    let (sx, sy) = (diff(d.x, c.x) / 2., diff(d.y, c.y) / 2.);
    if rx * ry * sx * sy == 0. {
        return vec![];
    }
    let x = (diff(a.x, c.x) + rx - sx) / sx;
    let y = (diff(a.y, c.y) + ry - sy) / sy;
    let mut hits = Vec::new();
    // Two bounded rational semicircles cover the ellipse, including the half-angle pole.
    for sign in [1., -1.] {
        let u = sign * rx / sx;
        let v = sign * ry / sy;
        let (l, r) = (x + u, x - u);
        let coeff = [
            l * l + y * y - 1.,
            4. * y * v,
            2. * l * r + 2. * y * y + 4. * v * v - 2.,
            4. * y * v,
            r * r + y * y - 1.,
        ];
        for t in roots(&coeff) {
            let den = 1. + t * t;
            if let Some(hit) = point(
                a,
                rx * (1. + sign * (1. - t * t) / den),
                ry * (1. + sign * 2. * t / den),
            ) && !hits.contains(&hit)
            {
                hits.push(hit);
            }
        }
    }
    hits.sort_by_key(|p| (p.x, p.y));
    hits
}
