//! Retained original wire segment and grab offset; every proposal is rebuilt from unchanged document data.
use crate::{dto::*, route_segment_requests::RouteSegmentRow};
use ecad_app::*;
use ecad_domain::*;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
#[path = "route_segment_group_draft.rs"]
mod group;
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Placement {
    Pointer {
        point: [String; 2],
        #[serde(default)]
        grid: Option<crate::GridInput>,
        #[serde(default)]
        suppressed: bool,
        #[serde(default)]
        tolerance_um: u32,
    },
    Position {
        point: [String; 2],
    },
    Remove,
    Coordinate {
        value: String,
    },
}
pub(crate) struct RouteSegmentDraft {
    context: ActionContext,
    segments: BTreeMap<RouteId, BTreeSet<usize>>,
    route: RouteId,
    segment: usize,
    serial: u64,
    start: Option<DrawingPoint>,
    original: i64,
    row: RouteSegmentRow,
    proposal: Option<RouteSegmentPreview>,
}
impl RouteSegmentDraft {
    pub fn begin(
        session: &Session,
        context: ActionContext,
        start: Option<[String; 2]>,
        reference: Option<String>,
        vertex: Option<usize>,
        tolerance: u32,
        serial: u64,
    ) -> Result<Self, BridgeError> {
        let reference = reference
            .map(|id| id.parse::<RouteId>())
            .transpose()
            .map_err(|e| BridgeError::new("route_segment", e))?;
        let target = reference
            .map(ObjectRef::Route)
            .or_else(|| context.selection.iter().next().copied());
        let Some(ObjectRef::Route(route)) = target.filter(|t| context.selection.contains(t)) else {
            return Err(BridgeError::new(
                "route_segment",
                "Select one orthogonal wire route",
            ));
        };
        let original = session.project().drawing().route(route).ok_or_else(|| {
            BridgeError::new("route_segment", "That wire is no longer available.")
        })?;
        let start = start.map(point).transpose()?;
        let segments = context.route_segments.clone();
        if !segments.is_empty() && vertex.is_some() {
            return Err(BridgeError::new(
                "route_segment",
                "Segment groups do not move vertex handles",
            ));
        }
        if vertex.is_some_and(|index| index == 0 || index >= original.points.len() - 1) {
            return Err(BridgeError::new(
                "route_segment",
                "Only interior wire vertices can move",
            ));
        }
        if let (Some(index), Some(start)) = (vertex, start) {
            let p = original.points[index];
            let dx = (i128::from(p.x) - i128::from(start.x)).unsigned_abs();
            let dy = (i128::from(p.y) - i128::from(start.y)).unsigned_abs();
            let t = u128::from(tolerance);
            if dx > t || dy > t || dx * dx + dy * dy > t * t {
                return Err(BridgeError::new(
                    "route_segment",
                    "Grab the selected vertex handle",
                ));
            }
        }
        let segment = if vertex.is_some() {
            0
        } else if let Some(start) = start {
            nearest_route_segment(original, start, tolerance)
                .map_err(|e| BridgeError::new("route_segment", crate::wire_feedback::route(e)))?
                .ok_or_else(|| BridgeError::new("route_segment", "Grab the wire segment itself"))?
        } else {
            segments
                .get(&route)
                .and_then(|indices| indices.first().copied())
                .or(context.route_segment)
                .unwrap_or(0)
        };
        if !segments.is_empty()
            && !segments
                .get(&route)
                .is_some_and(|indices| indices.contains(&segment))
        {
            return Err(BridgeError::new(
                "route_segment",
                "Drag one of the selected wire segments",
            ));
        }
        let horizontal = original.points[segment].y == original.points[segment + 1].y;
        let coordinate = if horizontal {
            original.points[segment].y
        } else {
            original.points[segment].x
        };
        let identity = format!(
            "route-segment:{}:{}:{serial}",
            session.revision().epoch().get(),
            session.revision().get()
        );
        let mut draft = Self {
            context,
            segments: segments.clone(),
            route,
            segment,
            start,
            original: coordinate,
            serial: 0,
            proposal: None,
            row: RouteSegmentRow {
                cable: false,
                group_count: segments.values().map(|s| s.len()).sum(),
                session: identity,
                token: String::new(),
                segment,
                vertex,
                position: [
                    original.points[vertex.unwrap_or(0)].x.to_string(),
                    original.points[vertex.unwrap_or(0)].y.to_string(),
                ],
                segments: original.points.len() - 1,
                horizontal,
                coordinate: coordinate.to_string(),
                scene: vec![],
            },
        };
        if !segments.is_empty() {
            draft.prepare_group(session, DrawingPoint { x: 0, y: 0 })?;
        } else if let Some(index) = vertex {
            draft.prepare_vertex(session, original.points[index])?;
        } else {
            draft.prepare(session, coordinate)?;
        }
        Ok(draft)
    }
    pub fn key(&self) -> String {
        format!("{}:{}", self.row.session, self.serial)
    }
    pub fn response(&self) -> Response {
        Response {
            route_segment: Some(self.row.clone()),
            ..Response::default()
        }
    }
    fn invalidate(&mut self, session: &Session, identity: &str) -> Result<(), BridgeError> {
        if identity != self.row.session {
            return Err(BridgeError::new("route_segment", "Wire edit was replaced"));
        }
        self.proposal = None;
        self.serial = self
            .serial
            .checked_add(1)
            .ok_or_else(|| BridgeError::new("route_segment", "Preview identity exhausted"))?;
        self.row.token = self.key();
        if self.context.revision != Some(session.revision()) {
            return Err(BridgeError::new(
                "stale",
                "Drawing changed during wire editing",
            ));
        }
        Ok(())
    }
    fn prepare(&mut self, session: &Session, coordinate: i64) -> Result<(), BridgeError> {
        let preview = preview_route_segment(session, self.route, self.segment, coordinate)
            .map_err(|e| {
                BridgeError::new(
                    "route_segment",
                    crate::wire_feedback::model(session.project(), e),
                )
            })?;
        self.row.scene = vec![crate::projection::route(session.project(), preview.route())];
        self.row.coordinate = coordinate.to_string();
        self.row.token = self.key();
        self.proposal = Some(preview);
        Ok(())
    }
    pub fn choose(
        &mut self,
        session: &Session,
        identity: &str,
        index: usize,
        vertex: bool,
    ) -> Result<Response, BridgeError> {
        self.invalidate(session, identity)?;
        if !self.segments.is_empty() {
            return Err(BridgeError::new(
                "route_segment",
                "Keep the captured segment group or cancel before choosing another span",
            ));
        }
        let route = session
            .project()
            .drawing()
            .route(self.route)
            .expect("captured revision");
        if vertex {
            if index == 0 || index >= route.points.len() - 1 {
                return Err(BridgeError::new(
                    "route_segment",
                    "Only interior wire vertices can move",
                ));
            }
            self.row.vertex = Some(index);
            self.start = None;
            self.prepare_vertex(session, route.points[index])?;
            return Ok(self.response());
        }
        self.row.vertex = None;
        let pair = route
            .points
            .windows(2)
            .nth(index)
            .ok_or_else(|| BridgeError::new("route_segment", "Segment index is unavailable"))?;
        self.segment = index;
        self.row.segment = index;
        self.row.horizontal = pair[0].y == pair[1].y;
        self.start = None;
        self.original = if self.row.horizontal {
            pair[0].y
        } else {
            pair[0].x
        };
        self.prepare(session, self.original)?;
        Ok(self.response())
    }
    pub fn update(
        &mut self,
        session: &Session,
        identity: &str,
        value: serde_json::Value,
    ) -> Result<Response, BridgeError> {
        self.invalidate(session, identity)?;
        let placement: Placement =
            serde_json::from_value(value).map_err(|e| BridgeError::new("route_segment", e))?;
        if !self.segments.is_empty() {
            return self.update_group(session, placement);
        }
        if matches!(placement, Placement::Remove) {
            if self.row.vertex.is_some() {
                return Err(BridgeError::new(
                    "route_segment",
                    "Choose a segment to remove",
                ));
            }
            let preview =
                preview_remove_route_segment(session, self.route, self.segment).map_err(|e| {
                    BridgeError::new(
                        "route_segment",
                        crate::wire_feedback::model(session.project(), e),
                    )
                })?;
            self.row.scene = vec![crate::projection::route(session.project(), preview.route())];
            self.proposal = Some(preview);
            return Ok(self.response());
        }
        if self.row.vertex.is_some() {
            return self.update_vertex(session, placement);
        }
        let coordinate = match placement {
            Placement::Remove => unreachable!("handled above"),
            Placement::Position { .. } => {
                return Err(BridgeError::new(
                    "route_segment",
                    "Choose a vertex for X/Y input",
                ));
            }
            Placement::Coordinate { value } => value
                .parse::<i64>()
                .map_err(|e| BridgeError::new("coordinate", e))?,
            Placement::Pointer {
                point: p,
                grid,
                suppressed,
                tolerance_um,
            } => {
                let start = self.start.ok_or_else(|| {
                    BridgeError::new("route_segment", "This edit uses exact coordinate input")
                })?;
                let p = point(p)?;
                let (start, end) = if self.row.horizontal {
                    (start.y, p.y)
                } else {
                    (start.x, p.x)
                };
                let coordinate =
                    i64::try_from(i128::from(self.original) + i128::from(end) - i128::from(start))
                        .map_err(|_| {
                            BridgeError::new(
                                "coordinate",
                                "Segment movement exceeds the coordinate range",
                            )
                        })?;
                if let Some(grid) = grid {
                    let grid = grid.resolve()?;
                    if !suppressed {
                        let position = if self.row.horizontal {
                            DrawingPoint {
                                x: 0,
                                y: coordinate,
                            }
                        } else {
                            DrawingPoint {
                                x: coordinate,
                                y: 0,
                            }
                        };
                        let candidates = session
                            .project()
                            .drawing()
                            .snap_candidates(&SnapQuery {
                                view: self.context.view.expect("captured view"),
                                position,
                                excluded: Default::default(),
                                settings: SnapSettings {
                                    tolerance_um,
                                    grid,
                                    ..Default::default()
                                },
                            })
                            .map_err(|e| BridgeError::new("grid", e))?;
                        if let Some(candidate) = candidates.first() {
                            return self
                                .prepare(
                                    session,
                                    if self.row.horizontal {
                                        candidate.position.y
                                    } else {
                                        candidate.position.x
                                    },
                                )
                                .map(|()| self.response());
                        }
                    }
                }
                coordinate
            }
        };
        self.prepare(session, coordinate)?;
        Ok(self.response())
    }
    fn prepare_vertex(
        &mut self,
        session: &Session,
        position: DrawingPoint,
    ) -> Result<(), BridgeError> {
        let preview = preview_route_waypoint(
            session,
            self.route,
            self.row.vertex.expect("vertex edit"),
            position,
        )
        .map_err(|e| {
            BridgeError::new(
                "route_segment",
                crate::wire_feedback::model(session.project(), e),
            )
        })?;
        self.row.position = [position.x.to_string(), position.y.to_string()];
        self.row.scene = vec![crate::projection::route(session.project(), preview.route())];
        self.row.token = self.key();
        self.proposal = Some(preview);
        Ok(())
    }
    fn update_vertex(
        &mut self,
        session: &Session,
        placement: Placement,
    ) -> Result<Response, BridgeError> {
        let position = match placement {
            Placement::Position { point: p } => point(p)?,
            Placement::Remove => unreachable!("handled above"),
            Placement::Coordinate { .. } => {
                return Err(BridgeError::new(
                    "route_segment",
                    "Vertex editing requires X and Y",
                ));
            }
            Placement::Pointer {
                point: p,
                grid,
                suppressed,
                tolerance_um,
            } => {
                let start = self.start.ok_or_else(|| {
                    BridgeError::new("route_segment", "This edit uses exact coordinate input")
                })?;
                let pointer = point(p)?;
                let original = session
                    .project()
                    .drawing()
                    .route(self.route)
                    .expect("captured route")
                    .points[self.row.vertex.expect("vertex edit")];
                let mut position = DrawingPoint {
                    x: i64::try_from(
                        i128::from(original.x) + i128::from(pointer.x) - i128::from(start.x),
                    )
                    .map_err(|e| BridgeError::new("coordinate", e))?,
                    y: i64::try_from(
                        i128::from(original.y) + i128::from(pointer.y) - i128::from(start.y),
                    )
                    .map_err(|e| BridgeError::new("coordinate", e))?,
                };
                if let Some(grid) = grid {
                    position = grid.snap_point(position, tolerance_um, suppressed)?;
                }
                position
            }
        };
        self.prepare_vertex(session, position)?;
        Ok(self.response())
    }
    pub fn take(
        &mut self,
        token: &str,
    ) -> Result<(ActionContext, RouteSegmentPreview), BridgeError> {
        if self.row.token != token {
            return Err(BridgeError::new(
                "route_segment",
                "Wire edit preview was superseded",
            ));
        }
        Ok((
            self.context.clone(),
            self.proposal
                .take()
                .ok_or_else(|| BridgeError::new("route_segment", "No valid wire edit proposal"))?,
        ))
    }
}
fn point(p: [String; 2]) -> Result<DrawingPoint, BridgeError> {
    Ok(DrawingPoint {
        x: p[0]
            .parse()
            .map_err(|e| BridgeError::new("coordinate", e))?,
        y: p[1]
            .parse()
            .map_err(|e| BridgeError::new("coordinate", e))?,
    })
}
