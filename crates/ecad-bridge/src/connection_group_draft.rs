//! Captured mixed wire/cable spans share offsets, snapping, preview lifetime and one commit.
use crate::{dto::*, route_segment_draft::Placement, route_segment_requests::RouteSegmentRow};
use ecad_app::*;
use ecad_domain::*;
fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("connection_segments", e)
}
fn point(p: [String; 2]) -> Result<DrawingPoint, BridgeError> {
    Ok(DrawingPoint {
        x: p[0].parse().map_err(error)?,
        y: p[1].parse().map_err(error)?,
    })
}
pub(crate) struct ConnectionGroupDraft {
    context: ActionContext,
    start: Option<DrawingPoint>,
    origin: DrawingPoint,
    serial: u64,
    row: RouteSegmentRow,
    proposal: Option<ConnectionSegmentsPreview>,
}
impl ConnectionGroupDraft {
    pub fn begin(
        s: &Session,
        c: ActionContext,
        start: Option<[String; 2]>,
        reference: Option<String>,
        tolerance: u32,
        serial: u64,
    ) -> Result<Self, BridgeError> {
        validate_connection_segments(s.project(), &c).map_err(error)?;
        let target = if let Some(reference) = reference {
            c.selection
                .iter()
                .find(|t| match t {
                    ObjectRef::Cable(id) => reference == format!("cable:{id}"),
                    ObjectRef::Route(id) => reference == format!("route:{id}"),
                    _ => false,
                })
                .copied()
                .ok_or_else(|| error("Grab one of the selected connection spans"))?
        } else {
            *c.selection.first().expect("validated selection")
        };
        let (path, indices) = match target {
            ObjectRef::Cable(id) => (
                s.project()
                    .cable_path(c.view.expect("validated"), id)
                    .map_err(error)?,
                &c.cable_segments[&id],
            ),
            ObjectRef::Route(id) => {
                let r = s.project().drawing().route(id).expect("validated");
                (
                    ConnectionPath {
                        points: r.points.clone(),
                        mode: r.mode,
                        attached: r.anchors.map(|a| a.is_some()),
                    },
                    &c.route_segments[&id],
                )
            }
            _ => return Err(error("Choose connection spans")),
        };
        let start = start.map(point).transpose()?;
        let segment = if let Some(start) = start {
            path.nearest_segment(start, tolerance)
                .map_err(error)?
                .ok_or_else(|| error("Grab a selected connection span"))?
        } else {
            *indices.first().expect("validated indices")
        };
        if !indices.contains(&segment) {
            return Err(error("Grab a selected connection span"));
        }
        let mut d = Self {
            origin: path.points[segment],
            start,
            serial: 0,
            row: RouteSegmentRow {
                cable: true,
                group_count: c
                    .route_segments
                    .values()
                    .chain(c.cable_segments.values())
                    .map(|s| s.len())
                    .sum(),
                session: format!(
                    "connection-spans:{}:{}:{serial}",
                    s.revision().epoch().get(),
                    s.revision().get()
                ),
                token: String::new(),
                segment,
                vertex: None,
                position: ["0".into(), "0".into()],
                segments: path.points.len() - 1,
                horizontal: true,
                coordinate: "0".into(),
                scene: vec![],
            },
            context: c,
            proposal: None,
        };
        d.prepare(s, DrawingPoint { x: 0, y: 0 })?;
        Ok(d)
    }
    pub fn key(&self) -> String {
        format!("{}:{}", self.row.session, self.serial)
    }
    pub fn response(&self) -> Response {
        Response {
            route_segment: Some(self.row.clone()),
            ..Default::default()
        }
    }
    fn prepare(&mut self, s: &Session, offset: DrawingPoint) -> Result<(), BridgeError> {
        let p = preview_connection_segments(s, &self.context, offset).map_err(error)?;
        self.row.scene = p
            .routes()
            .iter()
            .map(|r| crate::projection::route(s.project(), r))
            .chain(
                p.links()
                    .iter()
                    .map(|l| crate::connector_edits::cable_row(s.project(), l)),
            )
            .collect();
        self.row.position = [offset.x.to_string(), offset.y.to_string()];
        self.row.token = self.key();
        self.proposal = Some(p);
        Ok(())
    }
    pub fn choose(
        &mut self,
        _: &Session,
        _: &str,
        _: usize,
        _: bool,
    ) -> Result<Response, BridgeError> {
        self.proposal = None;
        Err(error(
            "Keep the selected span group or cancel before choosing another path",
        ))
    }
    pub fn update(
        &mut self,
        s: &Session,
        id: &str,
        value: serde_json::Value,
    ) -> Result<Response, BridgeError> {
        self.proposal = None;
        if id != self.row.session || self.context.revision != Some(s.revision()) {
            return Err(error("The drawing changed; select the spans again"));
        }
        self.serial = self
            .serial
            .checked_add(1)
            .ok_or_else(|| error("Preview identity exhausted"))?;
        let p: Placement = serde_json::from_value(value).map_err(error)?;
        let offset = match p {
            Placement::Position { point: p } => point(p)?,
            Placement::Pointer {
                point: p,
                grid,
                suppressed,
                tolerance_um,
            } => {
                let start = self.start.ok_or_else(|| error("Use exact X/Y offsets"))?;
                let p = point(p)?;
                let mut desired = DrawingPoint {
                    x: i64::try_from(
                        i128::from(self.origin.x) + i128::from(p.x) - i128::from(start.x),
                    )
                    .map_err(error)?,
                    y: i64::try_from(
                        i128::from(self.origin.y) + i128::from(p.y) - i128::from(start.y),
                    )
                    .map_err(error)?,
                };
                if let Some(grid) = grid {
                    desired = grid.snap_point(desired, tolerance_um, suppressed)?;
                }
                DrawingPoint {
                    x: desired
                        .x
                        .checked_sub(self.origin.x)
                        .ok_or_else(|| error("Movement exceeds the coordinate range"))?,
                    y: desired
                        .y
                        .checked_sub(self.origin.y)
                        .ok_or_else(|| error("Movement exceeds the coordinate range"))?,
                }
            }
            _ => return Err(error("Use shared X/Y offsets to nudge the selected spans")),
        };
        self.prepare(s, offset)?;
        Ok(self.response())
    }
    pub fn take(&mut self, token: &str) -> Result<(ActionContext, ActionParameters), BridgeError> {
        if token != self.row.token {
            return Err(error("Span preview was superseded"));
        }
        let p = self
            .proposal
            .take()
            .ok_or_else(|| error("Prepare valid span geometry"))?;
        Ok((
            self.context.clone(),
            ActionParameters::ConnectionSegments(Box::new(p)),
        ))
    }
}
