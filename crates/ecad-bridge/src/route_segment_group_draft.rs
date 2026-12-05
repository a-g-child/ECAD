//! Group updates retain original indices and one common offset, including grid snapping.
use super::*;
impl RouteSegmentDraft {
    pub(super) fn prepare_group(
        &mut self,
        session: &Session,
        offset: DrawingPoint,
    ) -> Result<(), BridgeError> {
        let preview = preview_route_segments(
            session,
            self.context.view.expect("captured view"),
            self.segments.clone(),
            offset,
        )
        .map_err(|e| {
            BridgeError::new(
                "route_segment",
                crate::wire_feedback::model(session.project(), e),
            )
        })?;
        self.row.scene = preview
            .routes()
            .iter()
            .map(|r| crate::projection::route(session.project(), r))
            .collect();
        self.row.position = [offset.x.to_string(), offset.y.to_string()];
        self.row.token = self.key();
        self.proposal = Some(preview);
        Ok(())
    }
    pub(super) fn update_group(
        &mut self,
        session: &Session,
        placement: Placement,
    ) -> Result<Response, BridgeError> {
        let overflow = || {
            BridgeError::new(
                "coordinate",
                "Segment movement exceeds the coordinate range",
            )
        };
        let offset = match placement {
            Placement::Position { point: p } => point(p)?,
            Placement::Pointer {
                point: p,
                grid,
                suppressed,
                tolerance_um,
            } => {
                let start = self.start.ok_or_else(|| {
                    BridgeError::new("route_segment", "This edit uses exact offset input")
                })?;
                let p = point(p)?;
                let origin = session
                    .project()
                    .drawing()
                    .route(self.route)
                    .expect("captured route")
                    .points[self.segment];
                let mut desired = DrawingPoint {
                    x: i64::try_from(i128::from(origin.x) + i128::from(p.x) - i128::from(start.x))
                        .map_err(|_| overflow())?,
                    y: i64::try_from(i128::from(origin.y) + i128::from(p.y) - i128::from(start.y))
                        .map_err(|_| overflow())?,
                };
                if let Some(grid) = grid {
                    desired = grid.snap_point(desired, tolerance_um, suppressed)?;
                }
                DrawingPoint {
                    x: desired.x.checked_sub(origin.x).ok_or_else(overflow)?,
                    y: desired.y.checked_sub(origin.y).ok_or_else(overflow)?,
                }
            }
            _ => {
                return Err(BridgeError::new(
                    "route_segment",
                    "Use X/Y offsets or drag to move the selected segments",
                ));
            }
        };
        self.prepare_group(session, offset)?;
        Ok(self.response())
    }
}
