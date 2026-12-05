//! Renderer-independent primitive geometry shared by every visual editor.
use crate::{DrawingError, DrawingPoint};
/// Axis-aligned rectangular geometry in exact micrometres.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawingRectangle {
    min: DrawingPoint,
    max: DrawingPoint,
}
impl DrawingRectangle {
    /// Build circle bounds from the centre and rim, rounding radius to micrometres.
    /// # Errors
    /// Rejects a zero radius or bounds outside the drawing range.
    pub fn from_radius_point(
        centre: DrawingPoint,
        rim: DrawingPoint,
    ) -> Result<Self, DrawingError> {
        let dx = u128::from(centre.x.abs_diff(rim.x));
        let dy = u128::from(centre.y.abs_diff(rim.y));
        let squared = (dx * dx)
            .checked_add(dy * dy)
            .ok_or(DrawingError::CoordinateOverflow)?;
        if squared == 0 {
            return Err(DrawingError::InvalidPath);
        }
        let floor = squared.isqrt();
        let radius = i64::try_from(floor + u128::from(squared - floor * floor > floor))
            .map_err(|_| DrawingError::CoordinateOverflow)?;
        Ok(Self {
            min: centre.translated(DrawingPoint {
                x: -radius,
                y: -radius,
            })?,
            max: centre.translated(DrawingPoint {
                x: radius,
                y: radius,
            })?,
        })
    }
    /// Minimum and maximum corners in document coordinates.
    pub fn corners(self) -> [DrawingPoint; 2] {
        [self.min, self.max]
    }

    /// Construct from opposite corners in either order. A collapsed axis has no area.
    pub fn from_corners(a: DrawingPoint, b: DrawingPoint) -> Option<Self> {
        (a.x != b.x && a.y != b.y).then_some(Self {
            min: DrawingPoint {
                x: a.x.min(b.x),
                y: a.y.min(b.y),
            },
            max: DrawingPoint {
                x: a.x.max(b.x),
                y: a.y.max(b.y),
            },
        })
    }

    /// Recognise a closed rectangle in either winding without rewriting the source path.
    pub fn from_outline(points: &[DrawingPoint]) -> Option<Self> {
        let [a, b, c, d, end] = points else {
            return None;
        };
        if a != end
            || !((a.x == b.x && b.y == c.y && c.x == d.x && d.y == a.y)
                || (a.y == b.y && b.x == c.x && c.y == d.y && d.x == a.x))
        {
            return None;
        }
        Self::from_corners(*a, *c)
    }

    /// Validate circular fillets in authored vertex order; adjacent tangent lengths must fit their edge.
    pub fn fits_corner_radii(points: &[DrawingPoint], radii: [u32; 4]) -> bool {
        Self::from_outline(points).is_some()
            && (0..4).all(|i| {
                let next = (i + 1) % 4;
                let edge = points[i]
                    .x
                    .abs_diff(points[next].x)
                    .max(points[i].y.abs_diff(points[next].y));
                u64::from(radii[i]) + u64::from(radii[next]) <= edge
            })
    }

    /// Finite straight sides and quarter circles of a rounded outline, in authored corner order.
    /// Each pair contains the outgoing straight side and the optional arc at its starting corner.
    pub fn rounded_sides(
        points: &[DrawingPoint],
        radii: [u32; 4],
    ) -> Option<[(crate::SnapPrimitive, Option<crate::SnapPrimitive>); 4]> {
        if radii == [0; 4] || !Self::fits_corner_radii(points, radii) {
            return None;
        }
        let inset = |i: usize, j: usize| {
            let step = |a: i64, b: i64| {
                if a < b {
                    a + i64::from(radii[i])
                } else if a > b {
                    a - i64::from(radii[i])
                } else {
                    a
                }
            };
            DrawingPoint {
                x: step(points[i].x, points[j].x),
                y: step(points[i].y, points[j].y),
            }
        };
        Some(std::array::from_fn(|i| {
            let next = (i + 1) % 4;
            let corner = points[i];
            let a = inset(i, (i + 3) % 4);
            let b = inset(i, next);
            let centre = DrawingPoint {
                x: if a.x == corner.x { b.x } else { a.x },
                y: if a.y == corner.y { b.y } else { a.y },
            };
            (
                crate::SnapPrimitive::Segment(b, inset(next, i)),
                (radii[i] > 0).then_some(crate::SnapPrimitive::QuarterCircle { centre, corner }),
            )
        }))
    }

    /// Clockwise rendering outline, starting at the minimum coordinate.
    pub fn outline(self) -> [DrawingPoint; 5] {
        [
            self.min,
            DrawingPoint {
                x: self.max.x,
                y: self.min.y,
            },
            self.max,
            DrawingPoint {
                x: self.min.x,
                y: self.max.y,
            },
            self.min,
        ]
    }
}

/// Visual primitive intent; adapters retain their editor's coordinates and storage carrier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphicPrimitive {
    /// Anchored multiline text.
    Text,
    /// Ordered endpoints, including horizontal and vertical lines.
    Line,
    /// Ordered graphical path.
    Polyline,
    /// Closed rectangular outline.
    Rectangle,
    /// Regular polygon defined by its side count, centre and first vertex.
    Polygon(u8),
    /// Circle defined by centre and rim.
    Circle,
    /// Ellipse within two corner bounds.
    Ellipse,
}
impl GraphicPrimitive {
    /// Build line, rectangle or regular polygon vertices from two document-space points.
    /// Reverse input preserves line A/B identity; rectangles use top-left clockwise order.
    /// # Errors
    /// Rejects unsupported carriers, collapsed lines and zero-width/height rectangles.
    /// Polygon vertices rotate about the centre and round to whole micrometres.
    pub fn vertices(
        self,
        a: DrawingPoint,
        b: DrawingPoint,
    ) -> Result<Vec<DrawingPoint>, DrawingError> {
        match self {
            Self::Polygon(sides) => regular_polygon(a, b, sides),
            Self::Line | Self::Polyline if a != b => Ok(vec![a, b]),
            Self::Rectangle => DrawingRectangle::from_corners(a, b)
                .map(|r| r.outline().to_vec())
                .ok_or(DrawingError::InvalidPath),
            _ => Err(DrawingError::InvalidPath),
        }
    }
}

/// Build a closed regular polygon, starting at the chosen rim point in clockwise screen order.
/// Coordinates are rounded to micrometres. Reject collapsed corners and out-of-range geometry.
pub fn regular_polygon(
    centre: DrawingPoint,
    rim: DrawingPoint,
    sides: u8,
) -> Result<Vec<DrawingPoint>, DrawingError> {
    if !(3..=32).contains(&sides) || centre == rim {
        return Err(DrawingError::InvalidPath);
    }
    let dx = i128::from(rim.x) - i128::from(centre.x);
    let dy = i128::from(rim.y) - i128::from(centre.y);
    if dx.abs().max(dy.abs()) > (1i128 << 52) {
        return Err(DrawingError::CoordinateOverflow);
    }
    let mut vertices = vec![rim];
    for i in 1..sides {
        let (sin, cos) = (std::f64::consts::TAU * f64::from(i) / f64::from(sides)).sin_cos();
        let at = |origin, delta: f64| {
            i64::try_from(i128::from(origin) + delta.round() as i128)
                .map_err(|_| DrawingError::CoordinateOverflow)
        };
        vertices.push(DrawingPoint {
            x: at(centre.x, dx as f64 * cos - dy as f64 * sin)?,
            y: at(centre.y, dx as f64 * sin + dy as f64 * cos)?,
        });
    }
    for i in 0..vertices.len() {
        let a = vertices[i];
        let b = vertices[(i + 1) % vertices.len()];
        let c = vertices[(i + 2) % vertices.len()];
        let diff = |a: i64, b: i64| i128::from(a) - i128::from(b);
        if diff(b.x, a.x) * diff(c.y, b.y) <= diff(b.y, a.y) * diff(c.x, b.x) {
            return Err(DrawingError::InvalidPath);
        }
    }
    vertices.push(rim);
    Ok(vertices)
}

/// Validate a retained graphical stroke without imposing electrical or editor-specific meaning.
/// # Errors
/// Rejects fewer than two vertices or consecutive duplicate points.
pub fn validate_graphic_path(points: &[DrawingPoint]) -> Result<(), DrawingError> {
    if points.len() < 2 || points.windows(2).any(|pair| pair[0] == pair[1]) {
        Err(DrawingError::InvalidPath)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regular_polygon_checks_limits_and_keeps_exact_vertex() {
        let centre = DrawingPoint {
            x: i64::MAX - 10,
            y: 40,
        };
        let rim = DrawingPoint { x: centre.x, y: 35 };
        for sides in 3..=8 {
            let path = regular_polygon(centre, rim, sides).unwrap();
            assert_eq!(path.len(), sides as usize + 1);
            assert_eq!(path.first(), Some(&rim));
            assert_eq!(path.last(), Some(&rim));
        }
        assert!(regular_polygon(centre, rim, 2).is_err());
        assert!(regular_polygon(centre, centre, 6).is_err());
        assert!(regular_polygon(centre, DrawingPoint { y: 41, ..centre }, 32).is_err());
        assert!(regular_polygon(centre, DrawingPoint { y: 60, ..centre }, 4).is_err());
    }

    #[test]
    fn rectangle_outline_preserves_bounds_across_winding_and_extreme_coordinates() {
        let a = DrawingPoint { x: i64::MIN, y: 3 };
        let b = DrawingPoint { x: i64::MAX, y: -7 };
        let rect = DrawingRectangle::from_corners(a, b).unwrap();
        let mut outline = rect.outline();
        outline.reverse();
        assert_eq!(DrawingRectangle::from_outline(&outline), Some(rect));
        outline[1].y = 2;
        assert_eq!(DrawingRectangle::from_outline(&outline), None);
        assert_eq!(DrawingRectangle::from_corners(a, a), None);
    }
}
