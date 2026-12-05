//! Shared connection-path geometry, independent of wires, cables and drawing identities.
use super::route_geometry::{append, elbow};
use crate::{DrawingPoint, RouteEdit, RouteError, RouteId, RouteMode};
/// A geometric connection path with explicit fixed endpoint policy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionPath {
    /// Ordered document-space points in integer micrometres.
    pub points: Vec<DrawingPoint>,
    /// Orthogonal or arbitrary-angle policy.
    pub mode: RouteMode,
    /// Whether each end is attached and cannot be edited as a free vertex.
    pub attached: [bool; 2],
}
/// Invalid geometry or an edit incompatible with its fixed endpoints.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathError {
    /// Fewer than two points, a zero-length leg or invalid orthogonality.
    InvalidGeometry,
    /// A vertex or segment index is outside the original path.
    InvalidIndex,
    /// A fixed endpoint cannot move independently.
    AttachedEndpoint,
    /// Segment movement requires an orthogonal path.
    OrthogonalRequired,
    /// Collapsing a span cannot retain a valid shorter path.
    SegmentRequired,
    /// Movement exceeds signed document coordinates.
    CoordinateOverflow,
}
impl std::fmt::Display for PathError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidGeometry => {
                "Choose a nonzero connected path with valid segment directions"
            }
            Self::InvalidIndex => "Choose a segment or interior bend of the current path",
            Self::AttachedEndpoint => "Move the connected symbol to move this endpoint",
            Self::OrthogonalRequired => "This edit requires horizontal or vertical segments",
            Self::SegmentRequired => "This section cannot collapse while preserving both endpoints",
            Self::CoordinateOverflow => "Path movement exceeds the document coordinate range",
        })
    }
}
impl std::error::Error for PathError {}
impl PathError {
    pub(crate) fn route(self, id: RouteId) -> RouteError {
        match self {
            Self::InvalidIndex => RouteError::InvalidIndex(id),
            Self::AttachedEndpoint => RouteError::AttachedEndpoint(id),
            Self::OrthogonalRequired => RouteError::OrthogonalRequired(id),
            Self::SegmentRequired => RouteError::SegmentRequired(id),
            _ => RouteError::InvalidGeometry(id),
        }
    }
}
impl ConnectionPath {
    /// Validate nonzero legs and the chosen direction policy.
    /// # Errors
    /// Rejects degenerate or nonorthogonal geometry.
    pub fn validate_geometry(&self) -> Result<(), PathError> {
        if self.points.len() < 2
            || self.points.windows(2).any(|p| {
                p[0] == p[1]
                    || (self.mode == RouteMode::Orthogonal && p[0].x != p[1].x && p[0].y != p[1].y)
            })
        {
            return Err(PathError::InvalidGeometry);
        }
        Ok(())
    }
    /// Apply the same segment, bend and collapse rules to any connection path.
    /// # Errors
    /// Rejects invalid indices, fixed endpoint edits and invalid resulting geometry.
    pub fn edited(&self, edit: &RouteEdit) -> Result<Self, PathError> {
        self.validate_geometry()?;
        let mut result = self.clone();
        match *edit {
            RouteEdit::MoveVertex { index, position } => {
                if index >= self.points.len() {
                    return Err(PathError::InvalidIndex);
                }
                if ((index == 0 && self.attached[0])
                    || (index + 1 == self.points.len() && self.attached[1]))
                    && self.points[index] != position
                {
                    return Err(PathError::AttachedEndpoint);
                }
                result.points[index] = position;
            }
            RouteEdit::MoveWaypoint { index, position } => {
                if index == 0 || index >= self.points.len().saturating_sub(1) {
                    return Err(PathError::InvalidIndex);
                }
                if position != self.points[index] {
                    if self.mode == RouteMode::Free {
                        result.points[index] = position;
                    } else {
                        let previous = self.points[index - 1];
                        let old = self.points[index];
                        let next = self.points[index + 1];
                        let mut points = self.points[..index].to_vec();
                        if let Some(bend) = elbow(previous, position, previous, old) {
                            append(&mut points, bend);
                        }
                        append(&mut points, position);
                        if let Some(bend) = elbow(position, next, old, next) {
                            append(&mut points, bend);
                        }
                        for p in &self.points[index + 1..] {
                            append(&mut points, *p);
                        }
                        result.points = points;
                    }
                }
            }
            RouteEdit::InsertVertex { index, position } => {
                if index == 0 || index >= self.points.len() {
                    return Err(PathError::InvalidIndex);
                }
                result.points.insert(index, position);
            }
            RouteEdit::RemoveVertex { index } => {
                if index == 0 || index >= self.points.len().saturating_sub(1) {
                    return Err(PathError::InvalidIndex);
                }
                result.points.remove(index);
            }
            RouteEdit::RemoveSegment { index } => {
                result.points = crate::route_simplification::remove_segment(self, index)?;
            }
            RouteEdit::MoveSegment {
                index,
                coordinate_um,
            } => {
                if self.mode != RouteMode::Orthogonal {
                    return Err(PathError::OrthogonalRequired);
                }
                if index >= self.points.len().saturating_sub(1) {
                    return Err(PathError::InvalidIndex);
                }
                let old_a = self.points[index];
                let old_b = self.points[index + 1];
                let (mut a, mut b) = (old_a, old_b);
                if old_a.y == old_b.y {
                    a.y = coordinate_um;
                    b.y = coordinate_um;
                } else {
                    a.x = coordinate_um;
                    b.x = coordinate_um;
                }
                let mut points = self.points[..index].to_vec();
                if index > 0 {
                    let previous = self.points[index - 1];
                    if let Some(bend) = elbow(previous, a, previous, old_a) {
                        append(&mut points, bend);
                    }
                } else if self.attached[0] {
                    append(&mut points, old_a);
                }
                append(&mut points, a);
                append(&mut points, b);
                if index + 2 < self.points.len() {
                    let next = self.points[index + 2];
                    if let Some(bend) = elbow(b, next, old_b, next) {
                        append(&mut points, bend);
                    }
                } else if self.attached[1] {
                    append(&mut points, old_b);
                }
                for point in &self.points[index + 2..] {
                    append(&mut points, *point);
                }
                result.points = points;
            }
        }
        // A literal no-op retains explicit geometry and redo. Actual direct edits
        // shed redundant waypoints; endpoint/anchor records are never rewritten.
        if result.points != self.points
            && matches!(
                edit,
                RouteEdit::MoveSegment { .. } | RouteEdit::MoveWaypoint { .. }
            )
        {
            result.points = crate::route_simplification::simplified(&result.points);
        }
        result.validate_geometry()?;
        Ok(result)
    }
}

#[path = "connection_path_movement.rs"]
mod movement;
pub(crate) use movement::move_end;

impl ConnectionPath {
    /// Pick the nearest finite orthogonal segment, retaining source order at ties.
    /// # Errors
    /// Invalid or nonorthogonal geometry rejects before selection.
    pub fn nearest_segment(
        &self,
        position: DrawingPoint,
        tolerance_um: u32,
    ) -> Result<Option<usize>, PathError> {
        if self.mode != RouteMode::Orthogonal {
            return Err(PathError::OrthogonalRequired);
        }
        self.validate_geometry()?;
        let tolerance = u128::from(tolerance_um);
        Ok(self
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
}
