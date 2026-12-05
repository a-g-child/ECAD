//! Simultaneous original-index segment offsets; geometry never changes electrical bindings.
use crate::{DrawingError, DrawingPoint, DrawingRoute, ModelError, RouteMode};
use std::collections::BTreeSet;
impl DrawingRoute {
    /// Offset original spans together through shared connection geometry; electrical bindings remain fixed.
    /// # Errors
    /// Rejects invalid spans, nonorthogonal geometry and coordinate overflow.
    pub fn nudged_segments(
        &self,
        indices: &BTreeSet<usize>,
        offset: DrawingPoint,
    ) -> Result<Self, ModelError> {
        let path = crate::ConnectionPath {
            points: self.points.clone(),
            mode: self.mode,
            attached: self.anchors.map(|a| a.is_some()),
        };
        let next = path.nudged_segments(indices, offset).map_err(|e| match e {
            crate::PathError::CoordinateOverflow => {
                ModelError::from(DrawingError::CoordinateOverflow)
            }
            e => ModelError::from(e.route(self.id)),
        })?;
        let mut result = self.clone();
        result.points = next.points;
        Ok(result)
    }
}
impl crate::ConnectionPath {
    /// Offset selected orthogonal spans together, perpendicular to each span.
    /// Horizontal spans use `offset.y`; vertical spans use `offset.x`, in micrometres.
    /// Shared corners are updated once from original indices. Attached endpoints stay
    /// fixed with local exit elbows; free endpoints follow their incident selected span.
    /// A zero offset retains authored geometry exactly. Actual changes simplify only
    /// after the complete proposal, so inserted/removed bends cannot retarget later spans.
    /// # Errors
    /// Rejects empty/invalid indices, free-mode paths, overflow and invalid geometry.
    pub fn nudged_segments(
        &self,
        indices: &BTreeSet<usize>,
        offset: DrawingPoint,
    ) -> Result<Self, crate::PathError> {
        self.validate_geometry()?;
        if self.mode != RouteMode::Orthogonal {
            return Err(crate::PathError::OrthogonalRequired);
        }
        if indices.is_empty() || indices.iter().any(|i| *i >= self.points.len() - 1) {
            return Err(crate::PathError::InvalidIndex);
        }
        let horizontal = |i: usize| self.points[i].y == self.points[i + 1].y;
        let mut moved = self.points.clone();
        for (i, point) in moved.iter_mut().enumerate() {
            let adjacent = [i.checked_sub(1), (i + 1 < self.points.len()).then_some(i)];
            let selected: Vec<_> = adjacent
                .into_iter()
                .flatten()
                .filter(|j| indices.contains(j))
                .collect();
            if selected.iter().any(|j| !horizontal(*j)) {
                point.x = point
                    .x
                    .checked_add(offset.x)
                    .ok_or(crate::PathError::CoordinateOverflow)?;
            }
            if selected.iter().any(|j| horizontal(*j)) {
                point.y = point
                    .y
                    .checked_add(offset.y)
                    .ok_or(crate::PathError::CoordinateOverflow)?;
            }
        }
        if moved == self.points {
            return Ok(self.clone());
        }
        let mut points = Vec::new();
        let mut append = |point| {
            if points.last() != Some(&point) {
                points.push(point);
            }
        };
        if self.attached[0] {
            append(self.points[0]);
        }
        append(moved[0]);
        for i in 0..self.points.len() - 1 {
            let a = moved[i];
            let b = moved[i + 1];
            // Explicit collinear authored spans can have independently selected neighbours.
            // Connect their displaced endpoints through the span's original supporting line.
            if a.x != b.x && a.y != b.y {
                if horizontal(i) {
                    let y = self.points[i].y;
                    append(DrawingPoint { x: a.x, y });
                    append(DrawingPoint { x: b.x, y });
                } else {
                    let x = self.points[i].x;
                    append(DrawingPoint { x, y: a.y });
                    append(DrawingPoint { x, y: b.y });
                }
            }
            append(b);
        }
        if self.attached[1] {
            append(*self.points.last().expect("validated route"));
        }
        let mut result = self.clone();
        result.points = points;
        result.points = crate::route_simplification::simplified(&result.points);
        result.validate_geometry()?;
        Ok(result)
    }
}
