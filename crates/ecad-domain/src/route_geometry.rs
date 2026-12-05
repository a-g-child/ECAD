//! Local deterministic stubs and edits; no global rerouting, snapping, or topology inference.

use crate::{DrawingPoint, DrawingRoute, RouteEdit, RouteError};

pub(crate) fn append(points: &mut Vec<DrawingPoint>, point: DrawingPoint) {
    if points.last() != Some(&point) {
        points.push(point);
    }
}
pub(crate) fn elbow(
    from: DrawingPoint,
    to: DrawingPoint,
    old_from: DrawingPoint,
    old_to: DrawingPoint,
) -> Option<DrawingPoint> {
    if from.x == to.x || from.y == to.y {
        return None;
    }
    Some(if old_from.y == old_to.y {
        DrawingPoint { x: to.x, y: from.y }
    } else {
        DrawingPoint { x: from.x, y: to.y }
    })
}
/// Replace an endpoint and its first straight leg/bend locally, preserving the remaining path.
pub(crate) fn move_end(route: &mut DrawingRoute, end: usize, point: DrawingPoint) {
    let mut path = crate::ConnectionPath {
        points: route.points.clone(),
        mode: route.mode,
        attached: route.anchors.map(|a| a.is_some()),
    };
    crate::connection_path::move_end(&mut path, end, point);
    route.points = path.points;
}

impl DrawingRoute {
    /// Copy a route with duplicate and redundant between-points on straight axis-aligned legs removed.
    /// Electrical anchors, appearance, reversals and diagonal vertices remain exact.
    pub fn simplified(&self) -> Self {
        let mut result = self.clone();
        result.points = crate::route_simplification::simplified(&self.points);
        result
    }

    /// Prepare an explicitly rebound drawing end without changing electrical topology.
    /// A free end retains its exact position; an anchor locally adjusts the original endpoint leg.
    /// The project must validate that the resulting A/B bindings match its actual conductor.
    /// # Errors
    /// Rejects foreign-view anchors and invalid resulting geometry without mutating this route.
    pub fn rebound_endpoint(
        &self,
        end: crate::End,
        anchor: Option<&crate::TerminalAnchor>,
    ) -> Result<Self, RouteError> {
        let index = if end == crate::End::A { 0 } else { 1 };
        let mut result = self.clone();
        if let Some(anchor) = anchor {
            if anchor.view != self.view {
                return Err(RouteError::AttachmentConflict(self.id));
            }
            let point_index = if index == 0 {
                0
            } else {
                self.points.len().saturating_sub(1)
            };
            self.validate_geometry()?;
            if self.points[point_index] != anchor.position {
                move_end(&mut result, index, anchor.position);
            }
        }
        result.anchors[index] = anchor.map(|a| a.id);
        result.validate_geometry()?;
        Ok(result)
    }

    /// Prepare a geometry-only edit without changing this route or any electrical data.
    /// Anchor/view/conductor/appearance identities are retained; commit validates attachment positions.
    /// # Errors
    /// Rejects invalid indices, attached endpoint moves, unsupported segment modes, or invalid geometry.
    pub fn edited(&self, edit: &RouteEdit) -> Result<Self, RouteError> {
        let path = crate::ConnectionPath {
            points: self.points.clone(),
            mode: self.mode,
            attached: self.anchors.map(|a| a.is_some()),
        }
        .edited(edit)
        .map_err(|e| e.route(self.id))?;
        let mut result = self.clone();
        result.points = path.points;
        Ok(result)
    }
}
