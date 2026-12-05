//! Deterministic bounded-distance snap queries; linear scanning is explicit in this first slice.

use super::DrawingDocument;
use crate::*;

impl DrawingRectangle {
    /// Centre in micrometres, rounding each half-unit toward the smaller coordinate.
    pub fn centre(self) -> DrawingPoint {
        let [a, b] = self.corners();
        a.midpoint(b)
    }

    /// Axis extrema of the ellipse inscribed in these bounds, in clockwise order.
    pub fn quadrants(self) -> [(SnapQuadrant, DrawingPoint); 4] {
        let [a, b] = self.corners();
        let centre = self.centre();
        [
            (SnapQuadrant::Top, DrawingPoint { y: a.y, ..centre }),
            (SnapQuadrant::Right, DrawingPoint { x: b.x, ..centre }),
            (SnapQuadrant::Bottom, DrawingPoint { y: b.y, ..centre }),
            (SnapQuadrant::Left, DrawingPoint { x: a.x, ..centre }),
        ]
    }
}
fn grid_coordinate(point: i64, origin: i64, spacing: u32) -> i64 {
    let spacing = i128::from(spacing);
    let lower =
        i128::from(origin) + (i128::from(point) - i128::from(origin)).div_euclid(spacing) * spacing;
    let upper = lower + spacing;
    let (preferred, other) = if i128::from(point) - lower <= upper - i128::from(point) {
        (lower, upper)
    } else {
        (upper, lower)
    };
    i64::try_from(preferred)
        .or_else(|_| i64::try_from(other))
        .expect("at least one neighboring grid line is representable")
}
impl DrawingGrid {
    /// Nearest representable grid point; half ties choose smaller coordinates independently per axis.
    /// Uses wide integer arithmetic, including when the origin and point span the i64 range.
    pub fn nearest(&self, point: DrawingPoint) -> DrawingPoint {
        DrawingPoint {
            x: grid_coordinate(point.x, self.origin.x, self.spacing.micrometres()),
            y: grid_coordinate(point.y, self.origin.y, self.spacing.micrometres()),
        }
    }
}
#[derive(Default)]
struct CrossingPrimitives(Vec<((ObjectRef, usize), SnapPrimitive)>);

impl CrossingPrimitives {
    fn add(&mut self, id: (ObjectRef, usize), shape: SnapPrimitive, query: &SnapQuery) {
        let (min, max) = shape.bounds();
        let p = query.position;
        let radius = u64::from(query.settings.tolerance_um);
        if p.x.abs_diff(p.x.clamp(min.x, max.x)) <= radius
            && p.y.abs_diff(p.y.clamp(min.y, max.y)) <= radius
        {
            self.0.push((id, shape));
        }
    }
    fn collect(&mut self, object: ObjectRef, points: &[DrawingPoint], query: &SnapQuery) {
        for (i, p) in points.windows(2).enumerate() {
            self.add((object, i), SnapPrimitive::Segment(p[0], p[1]), query);
        }
    }
    fn offer(self, mut offer: impl FnMut(SnapTarget, DrawingPoint)) {
        visit_drafting_intersections(self.0, |first, second, p| {
            offer(
                SnapTarget::Intersection {
                    first,
                    second,
                    position: (p.x, p.y),
                },
                p,
            )
        });
    }
}

impl DrawingDocument {
    /// Query all enabled candidates in one view without changing geometry or connectivity.
    ///
    /// Rank terminal anchors, endpoints, geometric references, then grid; within each class use
    /// exact squared distance then typed target identity. Distances are filtered per
    /// axis before squaring, avoiding overflow even across the full coordinate span.
    /// Coincident targets remain visible for explicit cycling. This implementation
    /// scans the view's objects and vertices; no spatial index or hysteresis is implied.
    /// # Errors
    /// Rejects an unavailable view. Exclusions may contain absent identities harmlessly.
    pub fn snap_candidates(&self, query: &SnapQuery) -> Result<Vec<SnapCandidate>, DrawingError> {
        if self.view(query.view).is_none() {
            return Err(DrawingError::MissingView(query.view));
        }
        let mut crossings = CrossingPrimitives::default();
        let mut candidates = Vec::new();
        let tolerance = u128::from(query.settings.tolerance_um);
        let mut offer = |target, position: DrawingPoint| {
            let dx = (i128::from(query.position.x) - i128::from(position.x)).unsigned_abs();
            let dy = (i128::from(query.position.y) - i128::from(position.y)).unsigned_abs();
            if dx > tolerance || dy > tolerance {
                return;
            }
            let distance = dx * dx + dy * dy;
            if distance <= tolerance * tolerance {
                candidates.push(SnapCandidate {
                    target,
                    position,
                    distance_squared_um: distance,
                });
            }
        };
        if query.settings.terminals {
            for anchor in self.terminal_anchors().filter(|a| {
                a.view == query.view && !query.excluded.contains(&ObjectRef::Anchor(a.id))
            }) {
                offer(SnapTarget::Terminal(anchor.id), anchor.position);
            }
        }
        for route in self
            .routes()
            .filter(|r| r.view == query.view && !query.excluded.contains(&ObjectRef::Route(r.id)))
        {
            if query.settings.intersections {
                crossings.collect(ObjectRef::Route(route.id), &route.points, query);
            }
            if query.settings.endpoints {
                for (index, end) in [SnapEnd::First, SnapEnd::Last].into_iter().enumerate() {
                    if route.anchors[index]
                        .is_some_and(|id| query.excluded.contains(&ObjectRef::Anchor(id)))
                    {
                        continue;
                    }
                    let position = if index == 0 {
                        route.points[0]
                    } else {
                        *route.points.last().expect("validated route")
                    };
                    offer(
                        SnapTarget::RouteEndpoint {
                            route: route.id,
                            end,
                        },
                        position,
                    );
                }
            }
            if query.settings.midpoints {
                for (segment, pair) in route.points.windows(2).enumerate() {
                    offer(
                        SnapTarget::RouteMidpoint {
                            route: route.id,
                            segment,
                        },
                        pair[0].midpoint(pair[1]),
                    );
                }
            }
        }
        for line in self.polylines().filter(|p| {
            p.view == query.view && !query.excluded.contains(&ObjectRef::Polyline(p.id))
        }) {
            if line.arc {
                if query.settings.endpoints {
                    for (end, i) in [(SnapEnd::First, 0), (SnapEnd::Last, 2)] {
                        offer(
                            SnapTarget::PolylineEndpoint {
                                polyline: line.id,
                                end,
                            },
                            line.points[i],
                        );
                    }
                }
                continue;
            }
            if line.ellipse {
                let a = line.points[0];
                let b = line.points[1];
                let bounds = DrawingRectangle::from_corners(a, b).expect("validated ellipse");
                if query.settings.intersections {
                    crossings.add(
                        (ObjectRef::Polyline(line.id), 0),
                        SnapPrimitive::Ellipse(a, b),
                        query,
                    );
                }
                if query.settings.centres {
                    offer(SnapTarget::ArtworkCentre(line.id), bounds.centre());
                }
                if query.settings.quadrants {
                    for (quadrant, position) in bounds.quadrants() {
                        offer(
                            SnapTarget::EllipseQuadrant {
                                polyline: line.id,
                                quadrant,
                            },
                            position,
                        );
                    }
                }
                continue;
            }
            if let Some(sides) = DrawingRectangle::rounded_sides(&line.points, line.corner_radii) {
                if query.settings.centres {
                    offer(
                        SnapTarget::ArtworkCentre(line.id),
                        line.points[0].midpoint(line.points[2]),
                    );
                }
                for (side, (straight, arc)) in sides.into_iter().enumerate() {
                    let SnapPrimitive::Segment(a, b) = straight else {
                        unreachable!()
                    };
                    if query.settings.endpoints {
                        for (end, point) in [(SnapEnd::First, a), (SnapEnd::Last, b)] {
                            offer(
                                SnapTarget::ArtworkSideEnd {
                                    polyline: line.id,
                                    side,
                                    end,
                                },
                                point,
                            );
                        }
                    }
                    if query.settings.midpoints && a != b {
                        offer(
                            SnapTarget::PolylineMidpoint {
                                polyline: line.id,
                                segment: side,
                            },
                            a.midpoint(b),
                        );
                    }
                    if query.settings.intersections {
                        if a != b {
                            crossings.add((ObjectRef::Polyline(line.id), side), straight, query);
                        }
                        if let Some(arc) = arc {
                            crossings.add((ObjectRef::Polyline(line.id), 4 + side), arc, query);
                        }
                    }
                }
                continue;
            }
            if query.settings.intersections {
                crossings.collect(ObjectRef::Polyline(line.id), &line.points, query);
            }
            if query.settings.centres
                && let Some(bounds) = DrawingRectangle::from_outline(&line.points)
            {
                offer(SnapTarget::ArtworkCentre(line.id), bounds.centre());
            }
            if query.settings.endpoints {
                offer(
                    SnapTarget::PolylineEndpoint {
                        polyline: line.id,
                        end: SnapEnd::First,
                    },
                    line.points[0],
                );
                offer(
                    SnapTarget::PolylineEndpoint {
                        polyline: line.id,
                        end: SnapEnd::Last,
                    },
                    *line.points.last().expect("validated path"),
                );
            }
            if query.settings.midpoints {
                for (segment, pair) in line.points.windows(2).enumerate() {
                    offer(
                        SnapTarget::PolylineMidpoint {
                            polyline: line.id,
                            segment,
                        },
                        pair[0].midpoint(pair[1]),
                    );
                }
            }
        }
        crossings.offer(&mut offer);
        if let Some(grid) = query.settings.grid {
            offer(SnapTarget::Grid, grid.nearest(query.position));
        }
        candidates.sort_by_key(|c| (c.target.priority(), c.distance_squared_um, c.target));
        Ok(candidates)
    }
}
