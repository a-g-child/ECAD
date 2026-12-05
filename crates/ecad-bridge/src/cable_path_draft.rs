//! Revision-bound cable span/bend editing, using the established path-edit transport and panel.
use crate::{dto::*, route_segment_draft::Placement, route_segment_requests::RouteSegmentRow};
use ecad_app::*;
use ecad_domain::*;
fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("cable_path", e)
}
fn point(p: [String; 2]) -> Result<DrawingPoint, BridgeError> {
    Ok(DrawingPoint {
        x: p[0].parse().map_err(error)?,
        y: p[1].parse().map_err(error)?,
    })
}
pub(crate) struct CablePathDraft {
    context: ActionContext,
    cable: CableId,
    path: ConnectionPath,
    start: Option<DrawingPoint>,
    serial: u64,
    row: RouteSegmentRow,
    proposal: Option<CablePathPreview>,
}
impl CablePathDraft {
    pub fn begin(
        session: &Session,
        context: ActionContext,
        start: Option<[String; 2]>,
        vertex: Option<usize>,
        tolerance: u32,
        serial: u64,
    ) -> Result<Self, BridgeError> {
        let Some(ObjectRef::Cable(cable)) = context
            .selection
            .first()
            .copied()
            .filter(|_| context.selection.len() == 1)
        else {
            return Err(error("Select one cable path"));
        };
        let view = context
            .view
            .ok_or_else(|| error("Choose a drawing sheet"))?;
        let path = session.project().cable_path(view, cable).map_err(error)?;
        let start = start.map(point).transpose()?;
        if vertex.is_some_and(|i| i == 0 || i >= path.points.len() - 1) {
            return Err(error(
                "Move connector symbols to move cable ends; only interior bends can move independently",
            ));
        }
        if let (Some(index), Some(p)) = (vertex, start) {
            let fixed = path.points[index];
            let dx = (i128::from(fixed.x) - i128::from(p.x)).unsigned_abs();
            let dy = (i128::from(fixed.y) - i128::from(p.y)).unsigned_abs();
            let t = u128::from(tolerance);
            if dx > t || dy > t || dx * dx + dy * dy > t * t {
                return Err(error("Grab the selected cable bend handle"));
            }
        }
        let segment = if let Some(p) = start.filter(|_| vertex.is_none()) {
            path.nearest_segment(p, tolerance)
                .map_err(error)?
                .ok_or_else(|| error("Grab a cable segment"))?
        } else {
            0
        };
        let mut draft = Self {
            context,
            cable,
            path: path.clone(),
            start,
            serial: 0,
            proposal: None,
            row: RouteSegmentRow {
                cable: true,
                group_count: 0,
                session: format!(
                    "cable-path:{}:{}:{serial}",
                    session.revision().epoch().get(),
                    session.revision().get()
                ),
                token: String::new(),
                segment,
                vertex,
                position: ["0".into(), "0".into()],
                segments: path.points.len() - 1,
                horizontal: true,
                coordinate: "0".into(),
                scene: vec![],
            },
        };
        let p = path.points[vertex.unwrap_or(segment)];
        draft.prepare(
            session,
            if let Some(index) = vertex {
                RouteEdit::MoveWaypoint { index, position: p }
            } else {
                RouteEdit::MoveSegment {
                    index: segment,
                    coordinate_um: if path.points[segment].y == path.points[segment + 1].y {
                        p.y
                    } else {
                        p.x
                    },
                }
            },
        )?;
        Ok(draft)
    }
    pub(crate) fn key(&self) -> String {
        format!("{}:{}", self.row.session, self.serial)
    }
    pub fn response(&self) -> Response {
        Response {
            route_segment: Some(self.row.clone()),
            ..Default::default()
        }
    }
    fn invalidate(&mut self, s: &Session, id: &str) -> Result<(), BridgeError> {
        self.proposal = None;
        if id != self.row.session || self.context.revision != Some(s.revision()) {
            return Err(error("The cable drawing changed; reopen the path editor"));
        }
        self.serial = self
            .serial
            .checked_add(1)
            .ok_or_else(|| error("Path preview identity exhausted"))?;
        self.row.token = self.key();
        Ok(())
    }
    fn prepare(&mut self, s: &Session, edit: RouteEdit) -> Result<(), BridgeError> {
        let pair = &self.path.points[self.row.segment..=self.row.segment + 1];
        self.row.horizontal = pair[0].y == pair[1].y;
        let preview =
            preview_cable_path_edit(s, self.context.view.expect("captured"), self.cable, edit)
                .map_err(error)?;
        self.row.scene = vec![crate::connector_edits::cable_row(
            s.project(),
            preview.link(),
        )];
        self.row.coordinate = if self.row.horizontal {
            self.path.points[self.row.segment].y
        } else {
            self.path.points[self.row.segment].x
        }
        .to_string();
        let p = self.path.points[self.row.vertex.unwrap_or(self.row.segment)];
        self.row.position = [p.x.to_string(), p.y.to_string()];
        self.row.token = self.key();
        self.proposal = Some(preview);
        Ok(())
    }
    pub fn choose(
        &mut self,
        s: &Session,
        id: &str,
        index: usize,
        vertex: bool,
    ) -> Result<Response, BridgeError> {
        self.invalidate(s, id)?;
        if vertex {
            if index == 0 || index >= self.path.points.len() - 1 {
                return Err(error("Choose an interior cable bend"));
            }
            self.row.vertex = Some(index);
        } else {
            if index >= self.path.points.len() - 1 {
                return Err(error("Choose a current cable segment"));
            }
            self.row.vertex = None;
            self.row.segment = index;
        }
        self.start = None;
        let p = self.path.points[index];
        self.prepare(
            s,
            if vertex {
                RouteEdit::MoveWaypoint { index, position: p }
            } else {
                RouteEdit::MoveSegment {
                    index,
                    coordinate_um: if self.path.points[index].y == self.path.points[index + 1].y {
                        p.y
                    } else {
                        p.x
                    },
                }
            },
        )?;
        Ok(self.response())
    }
    pub fn update(
        &mut self,
        s: &Session,
        id: &str,
        value: serde_json::Value,
    ) -> Result<Response, BridgeError> {
        self.invalidate(s, id)?;
        let placement: Placement = serde_json::from_value(value).map_err(error)?;
        let edit = match placement {
            Placement::Remove => {
                if self.row.vertex.is_some() {
                    return Err(error("Choose a cable segment to collapse"));
                }
                RouteEdit::RemoveSegment {
                    index: self.row.segment,
                }
            }
            Placement::Position { point: p } => RouteEdit::MoveWaypoint {
                index: self
                    .row
                    .vertex
                    .ok_or_else(|| error("Choose a bend for X/Y input"))?,
                position: point(p)?,
            },
            Placement::Coordinate { value } => {
                if self.row.vertex.is_some() {
                    return Err(error("A bend needs X and Y coordinates"));
                }
                RouteEdit::MoveSegment {
                    index: self.row.segment,
                    coordinate_um: value.parse().map_err(error)?,
                }
            }
            Placement::Pointer {
                point: p,
                grid,
                suppressed,
                tolerance_um,
            } => {
                let start = self
                    .start
                    .ok_or_else(|| error("This edit uses exact coordinate input"))?;
                let p = point(p)?;
                let original = self.path.points[self.row.vertex.unwrap_or(self.row.segment)];
                let mut p = DrawingPoint {
                    x: i64::try_from(
                        i128::from(original.x) + i128::from(p.x) - i128::from(start.x),
                    )
                    .map_err(error)?,
                    y: i64::try_from(
                        i128::from(original.y) + i128::from(p.y) - i128::from(start.y),
                    )
                    .map_err(error)?,
                };
                if let Some(grid) = grid {
                    if self.row.vertex.is_some() {
                        p = grid.snap_point(p, tolerance_um, suppressed)?;
                    } else {
                        let axis = if self.row.horizontal {
                            DrawingPoint { x: 0, y: p.y }
                        } else {
                            DrawingPoint { x: p.x, y: 0 }
                        };
                        let snapped = grid.snap_point(axis, tolerance_um, suppressed)?;
                        if self.row.horizontal {
                            p.y = snapped.y;
                        } else {
                            p.x = snapped.x;
                        }
                    }
                }
                if let Some(index) = self.row.vertex {
                    RouteEdit::MoveWaypoint { index, position: p }
                } else {
                    RouteEdit::MoveSegment {
                        index: self.row.segment,
                        coordinate_um: if self.row.horizontal { p.y } else { p.x },
                    }
                }
            }
        };
        let position = match edit {
            RouteEdit::MoveWaypoint { position, .. } => Some(position),
            _ => None,
        };
        let coordinate = match edit {
            RouteEdit::MoveSegment { coordinate_um, .. } => Some(coordinate_um),
            _ => None,
        };
        self.prepare(s, edit)?;
        if let Some(p) = position {
            self.row.position = [p.x.to_string(), p.y.to_string()];
        }
        if let Some(c) = coordinate {
            self.row.coordinate = c.to_string();
        }
        Ok(self.response())
    }
    pub fn take(&mut self, token: &str) -> Result<(ActionContext, ActionParameters), BridgeError> {
        if token != self.row.token {
            return Err(error("Cable path preview was superseded"));
        }
        let p = self
            .proposal
            .take()
            .ok_or_else(|| error("Prepare a valid cable path first"))?;
        Ok((
            self.context.clone(),
            ActionParameters::CablePath(Box::new(p)),
        ))
    }
}
