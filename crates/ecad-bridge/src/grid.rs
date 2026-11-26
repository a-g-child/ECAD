//! Workspace grid preference input, separate from document data and validated before snap queries.
use crate::dto::BridgeError;
use ecad_domain::{DrawingGrid, DrawingLength, DrawingPoint};
use serde::Deserialize;
/// Exact drawing-grid settings captured with an individual pointer proposal.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GridInput {
    /// Whether grid candidates are enabled; other snap sources remain independent.
    pub enabled: bool,
    /// Positive spacing in integer micrometres, encoded as text.
    pub spacing: String,
}
impl Default for GridInput {
    fn default() -> Self {
        Self {
            enabled: true,
            spacing: "5000".into(),
        }
    }
}
impl GridInput {
    pub(crate) fn snap_point(
        &self,
        point: DrawingPoint,
        tolerance_um: u32,
        suppressed: bool,
    ) -> Result<DrawingPoint, BridgeError> {
        let Some(grid) = self.resolve()?.filter(|_| !suppressed) else {
            return Ok(point);
        };
        let candidate = grid.nearest(point);
        let dx = (i128::from(point.x) - i128::from(candidate.x)).unsigned_abs();
        let dy = (i128::from(point.y) - i128::from(candidate.y)).unsigned_abs();
        let t = u128::from(tolerance_um);
        Ok(if dx <= t && dy <= t && dx * dx + dy * dy <= t * t {
            candidate
        } else {
            point
        })
    }
    pub(crate) fn resolve(&self) -> Result<Option<DrawingGrid>, BridgeError> {
        let length = self
            .spacing
            .parse::<u32>()
            .ok()
            .and_then(|n| DrawingLength::new(n).ok())
            .ok_or_else(|| {
                BridgeError::new("grid", "Grid spacing must be between 1 and 4294967295 µm")
            })?;
        Ok(self.enabled.then_some(DrawingGrid {
            origin: DrawingPoint { x: 0, y: 0 },
            spacing: length,
        }))
    }
}

impl crate::DesktopBridge {
    pub(crate) fn grid_action(
        &mut self,
        invocation: ecad_app::ActionInvocation,
    ) -> Result<crate::dto::Response, BridgeError> {
        if self.has_active_tools()
            || self.templates.gesture.is_some()
            || self.templates.pending
            || self.symbols.current.pending
        {
            return Err(BridgeError::new(
                "grid",
                "Finish the current editor operation before changing the grid",
            ));
        }
        let outcome = self
            .dispatcher
            .invoke(&self.registry, invocation, Some(&mut self.document))
            .map_err(|e| BridgeError::new("action", e))?;
        self.outcome(outcome)
    }
}

/// Preserve existing margin priority; callers use this only when no margin won.
pub(crate) fn snap_table_drag(
    grid: &GridInput,
    drag: ecad_domain::TableBorderDrag,
    tolerance: u32,
) -> Result<ecad_domain::TableBorderDrag, BridgeError> {
    use ecad_domain::{MarginEdge, TableBorderDrag};
    Ok(match drag {
        TableBorderDrag::Move { x, y } => {
            let p = grid.snap_point(DrawingPoint { x, y }, tolerance, false)?;
            TableBorderDrag::Move { x: p.x, y: p.y }
        }
        TableBorderDrag::Resize { edge, coordinate } => {
            let horizontal = matches!(edge, MarginEdge::Left | MarginEdge::Right);
            let point = if horizontal {
                DrawingPoint {
                    x: coordinate,
                    y: 0,
                }
            } else {
                DrawingPoint {
                    x: 0,
                    y: coordinate,
                }
            };
            let p = grid.snap_point(point, tolerance, false)?;
            TableBorderDrag::Resize {
                edge,
                coordinate: if horizontal { p.x } else { p.y },
            }
        }
    })
}
