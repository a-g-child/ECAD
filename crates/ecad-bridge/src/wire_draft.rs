//! Retained wire identities and closed route proposals. Hover/empty clicks never create equipment.
use crate::{
    dto::*,
    placement::{self, CursorInput},
    wire_requests::{WireMatch, WireRow},
};
use ecad_app::*;
use ecad_domain::*;
use serde::Deserialize;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Waypoint {
    label: Option<String>,
    point: [String; 2],
    vertical_first: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    source_label: Option<String>,
    cursor_label: Option<String>,
    #[serde(default)]
    source_connector: Option<String>,
    #[serde(default)]
    destination_symbol: Option<String>,
    #[serde(default)]
    join: Option<crate::wire_join_target::JoinInput>,
    #[serde(default)]
    origin: Option<[String; 2]>,
    source: Option<String>,
    destination: Option<String>,
    points: Vec<Waypoint>,
    cursor: CursorInput,
    vertical_first: bool,
    choice: Option<String>,
}
pub(crate) struct WireDraft {
    overview: bool,
    cable_proposal: Option<ConnectorPreview>,
    cable_id: CableId,
    cable_cores: Vec<ConductorId>,
    join_ids: Option<WireJoinIds>,
    context: ActionContext,
    extension: Option<(RouteId, End)>,
    conductor: ConductorId,
    existing: Option<ConductorId>,
    route: RouteId,
    serial: u64,
    row: WireRow,
    proposal: Option<ConnectionPreview>,
}
impl WireDraft {
    pub fn begin(
        session: &Session,
        context: ActionContext,
        serial: u64,
        route_existing: bool,
    ) -> Result<Self, BridgeError> {
        let identity = format!(
            "wire:{}:{}:{serial}",
            session.revision().epoch().get(),
            session.revision().get()
        );
        Ok(Self {
            overview: false,
            cable_proposal: None,
            cable_id: ecad_adapters::RandomIds::cable()
                .map_err(|e| BridgeError::new("identity", e))?,
            cable_cores: vec![],
            join_ids: None,
            context: context.clone(),
            extension: None,
            existing: None,
            conductor: ecad_adapters::RandomIds::conductor()
                .map_err(|e| BridgeError::new("identity", e))?,
            route: ecad_adapters::RandomIds::route()
                .map_err(|e| BridgeError::new("identity", e))?,
            serial: 0,
            proposal: None,
            row: WireRow {
                cable: false,
                join_notices: vec![],
                removed: vec![],
                origin: None,
                continuing: false,
                route_choices: if route_existing {
                    crate::route_choices::choices(
                        session.project(),
                        context
                            .view
                            .ok_or_else(|| BridgeError::new("route", "Choose a drawing view"))?,
                    )
                } else {
                    vec![]
                },
                route_existing,
                selected_conductor: None,
                existing_route: None,
                connector: None,
                session: identity,
                token: String::new(),
                scene: vec![],
                cursor: ["0".into(), "0".into()],
                valid: false,
                message: if route_existing {
                    "Choose an existing conductor · Escape cancels"
                } else {
                    "Click a pin, cable connector or empty position · Escape cancels"
                }
                .into(),
                matches: vec![],
            },
        })
    }
    pub fn continuing(
        session: &Session,
        context: ActionContext,
        route: RouteId,
        end: End,
        serial: u64,
        start: [String; 2],
        tolerance_um: u32,
    ) -> Result<Self, BridgeError> {
        let original = session
            .project()
            .drawing()
            .route(route)
            .ok_or_else(|| BridgeError::new("wire", "Wire path is unavailable"))?;
        let wire = session
            .project()
            .conductor(original.conductor)
            .expect("route conductor");
        if context.selection != [ObjectRef::Route(route)].into()
            || context.view != Some(original.view)
            || wire.endpoint(end).is_some()
        {
            return Err(BridgeError::new(
                "wire",
                "Drag a free end of the selected wire",
            ));
        }
        let origin = if end == End::A {
            original.points[0]
        } else {
            *original.points.last().expect("valid route")
        };
        let grabbed = point(start)?;
        let dx = (i128::from(grabbed.x) - i128::from(origin.x)).unsigned_abs();
        let dy = (i128::from(grabbed.y) - i128::from(origin.y)).unsigned_abs();
        let tolerance = u128::from(tolerance_um);
        if dx > tolerance || dy > tolerance || dx * dx + dy * dy > tolerance * tolerance {
            return Err(BridgeError::new("wire", "Grab the free endpoint itself"));
        }
        let mut draft = Self::begin(session, context, serial, false)?;
        draft.extension = Some((route, end));
        draft.route = route;
        draft.conductor = original.conductor;
        draft.row.origin = Some([origin.x.to_string(), origin.y.to_string()]);
        draft.row.continuing = true;
        draft.row.message =
            "Drag to extend, then release and continue with clicks · Escape cancels".into();
        Ok(draft)
    }
    pub fn set_overview(&mut self, enabled: bool) {
        self.overview = enabled;
        if enabled {
            self.row.cable = true;
            self.row.message = "Click a single-contact symbol to start the overview cable".into();
        }
    }
    pub fn action(&self) -> &'static str {
        if self.row.cable {
            "drawing.connectors.edit"
        } else if self.row.route_existing {
            "drawing.route.create"
        } else {
            "drawing.conductor.create"
        }
    }
    pub fn choose(
        &mut self,
        session: &Session,
        identity: &str,
        id: &str,
    ) -> Result<(), BridgeError> {
        if identity != self.row.session
            || self.context.revision != Some(session.revision())
            || !self.row.route_existing
        {
            return Err(BridgeError::new("stale", "Routing context changed"));
        }
        self.proposal = None;
        self.cable_proposal = None;
        self.row.cable = false;
        self.row.valid = false;
        self.row.scene.clear();
        self.row.removed.clear();
        self.row.join_notices.clear();
        self.row.connector = None;
        self.serial = self
            .serial
            .checked_add(1)
            .ok_or_else(|| BridgeError::new("route", "Preview identity exhausted"))?;
        self.row.token = self.key();
        self.existing = None;
        self.row.selected_conductor = None;
        let id = id.parse().map_err(|e| BridgeError::new("route", e))?;
        let view = self.context.view.expect("checked view");
        if let Some(route) = session
            .project()
            .drawing()
            .conductor_routes(id)
            .find(|r| r.view == view)
        {
            self.proposal = Some(
                ConnectionPreview::existing_route(session, view, id)
                    .map_err(|e| BridgeError::new("route", e))?,
            );
            self.row.existing_route = Some(route.id.to_string());
            self.row.selected_conductor = Some(id.to_string());
            self.row.valid = true;
            return Ok(());
        }
        crate::route_choices::eligibility(session.project(), view, id)?;
        self.existing = Some(id);
        self.row.selected_conductor = Some(id.to_string());
        self.row.message = "Click either endpoint pin of the selected conductor".into();
        Ok(())
    }
    pub fn key(&self) -> String {
        format!("{}:{}", self.row.session, self.serial)
    }
    pub fn response(&self) -> Response {
        Response {
            wire: Some(self.row.clone()),
            ..Response::default()
        }
    }
    pub fn take(&mut self, token: &str) -> Result<(ActionContext, ActionParameters), BridgeError> {
        if token != self.row.token {
            return Err(BridgeError::new(
                "wire",
                "Connection preview was superseded",
            ));
        }
        if let Some(preview) = self.cable_proposal.take() {
            return Ok((
                self.context.clone(),
                ActionParameters::Connector(Box::new(preview)),
            ));
        }
        let preview = self.proposal.take().ok_or_else(|| {
            BridgeError::new(
                "wire",
                "Choose a different destination pin and resolve the connection choice",
            )
        })?;
        Ok((
            self.context.clone(),
            ActionParameters::Connection(Box::new(preview)),
        ))
    }
    pub fn update(
        &mut self,
        session: &Session,
        identity: &str,
        value: serde_json::Value,
    ) -> Result<Response, BridgeError> {
        if identity != self.row.session {
            return Err(BridgeError::new("wire", "Connection tool was replaced"));
        }
        self.proposal = None;
        self.cable_proposal = None;
        self.row.cable = false;
        self.row.valid = false;
        self.row.scene.clear();
        self.row.removed.clear();
        self.row.join_notices.clear();
        self.row.matches.clear();
        self.row.connector = None;
        self.row.message = "Click a pin, cable connector or empty position · Escape cancels".into();
        self.serial = self
            .serial
            .checked_add(1)
            .ok_or_else(|| BridgeError::new("wire", "Preview identity exhausted"))?;
        self.row.token = self.key();
        if self.context.revision != Some(session.revision()) {
            return Err(BridgeError::new(
                "stale",
                "Document changed during connection placement",
            ));
        }
        if self.row.route_existing && self.existing.is_none() {
            return Err(BridgeError::new(
                "route",
                "Choose an existing conductor first",
            ));
        }
        let mut input: Input =
            serde_json::from_value(value).map_err(|e| BridgeError::new("wire", e))?;
        let view = self
            .context
            .view
            .ok_or_else(|| BridgeError::new("wire", "Choose an editable sheet"))?;
        let free_tag = |raw: &str| -> Result<_, BridgeError> {
            let id = raw.parse().map_err(|e| BridgeError::new("net", e))?;
            let label = session
                .project()
                .global_labels()
                .get(&id)
                .filter(|l| l.view == view)
                .ok_or_else(|| BridgeError::new("net", "Choose a label on this sheet"))?;
            let NetAttachment::Free(p) = label.attachment else {
                return Err(BridgeError::new(
                    "net",
                    "This label is already attached. Choose a free label.",
                ));
            };
            Ok((id, p))
        };
        let start = input.source_label.as_deref().map(free_tag).transpose()?;
        let tip = input.cursor_label.as_deref().map(free_tag).transpose()?;
        if let Some((_, p)) = start {
            input.origin = Some([p.x.to_string(), p.y.to_string()]);
        }
        if let Some((_, p)) = tip {
            input.cursor.x = p.x.to_string();
            input.cursor.y = p.y.to_string();
            input.cursor.exact = true;
        }
        let mut cable_labels = Vec::new();
        for waypoint in &mut input.points {
            if let Some(raw) = &waypoint.label {
                let (id, p) = free_tag(raw)?;
                waypoint.point = [p.x.to_string(), p.y.to_string()];
                if !cable_labels.contains(&id) {
                    cable_labels.push(id);
                }
            }
        }
        let mut endpoints = Vec::new();
        if let Some((id, _)) = start {
            endpoints.push(id);
        }
        if let Some((id, _)) = tip
            && !endpoints.contains(&id)
        {
            endpoints.push(id);
        }
        let response = self.update_geometry(session, view, input)?;
        if let Some((id, position)) = tip {
            let project = session.project();
            let label = &project.global_labels()[&id];
            self.row.connector = Some(crate::wire_connector::WireConnector {
                kind: "global_label".into(),
                end: None,
                segment: None,
                available: true,
                target: Target {
                    kind: "global_label".into(),
                    id: id.to_string(),
                },
                position: [position.x.to_string(), position.y.to_string()],
                label: project.named_nets()[&label.net].clone(),
            });
        }
        if !endpoints.is_empty()
            && let Some(p) = self.proposal.take()
        {
            self.row.valid = false;
            self.proposal = Some(
                p.with_net_endpoints(session, &endpoints)
                    .map_err(|e| BridgeError::new("net", e))?,
            );
            self.row.valid = true;
        }
        if !cable_labels.is_empty()
            && let Some(proposal) = self.cable_proposal.take()
        {
            self.row.valid = false;
            let cable = self
                .row
                .scene
                .iter()
                .find(|r| r.target.kind == "cable")
                .ok_or_else(|| BridgeError::new("net", "Choose a cable depiction"))?
                .target
                .id
                .parse()
                .map_err(|e| BridgeError::new("net", e))?;
            self.cable_proposal = Some(
                proposal
                    .with_net_waypoints(session, cable, &cable_labels)
                    .map_err(|e| BridgeError::new("net", e))?,
            );
            self.row.valid = true;
        }
        Ok(if tip.is_some() {
            self.response()
        } else {
            response
        })
    }
    fn update_geometry(
        &mut self,
        session: &Session,
        view: ViewId,
        input: Input,
    ) -> Result<Response, BridgeError> {
        let cursor = placement::resolve(session, view, input.cursor.clone(), None)?;
        self.row.cursor = [cursor.position.x.to_string(), cursor.position.y.to_string()];
        if let Some(reply) = self.cable_preview(session, &input)? {
            return Ok(reply);
        }
        let project = session.project();
        let anchor = |id: &str| -> Result<&TerminalAnchor, BridgeError> {
            let id = id.parse().map_err(|e| BridgeError::new("pin", e))?;
            project
                .drawing()
                .terminal_anchor(id)
                .filter(|a| a.view == view)
                .ok_or_else(|| {
                    BridgeError::new("pin", "Choose a real terminal pin in the captured view")
                })
        };
        let allowed = self
            .existing
            .map(|id| crate::route_choices::eligibility(project, view, id))
            .transpose()?;
        let source = input.source.as_deref().map(anchor).transpose()?;
        if source.is_some_and(|a| allowed.is_some_and(|ends| !ends.contains(&a.terminal))) {
            return Err(BridgeError::new(
                "route",
                "Choose an endpoint of the selected conductor",
            ));
        }
        // A captured route target is explicit intent. Hover magnets must not replace it.
        if input.join.is_some() {
            if self.row.route_existing || input.destination.is_some() || input.choice.is_some() {
                return Err(BridgeError::new(
                    "join",
                    "A wire join cannot be combined with another connection choice",
                ));
            }
            if self.extension.is_none() && source.is_none() && input.origin.is_none() {
                return Err(BridgeError::new(
                    "join",
                    "Choose a wire start before accepting a join",
                ));
            }
            let excluded = self
                .extension
                .and_then(|(id, _)| project.drawing().route(id).map(|r| r.conductor));
            let target = crate::wire_join_target::resolve(
                session,
                view,
                excluded,
                input.join.as_ref(),
                &input.cursor,
            )?
            .ok_or_else(|| BridgeError::new("join", "Choose a captured wire target"))?;
            return self.joined_preview(session, &input, source, target);
        }
        let destination = if input.cursor_label.is_some() {
            None
        } else {
            crate::wire_connector::resolve(
                session,
                view,
                source.map(|a| a.terminal),
                input.destination.as_deref(),
                &input.cursor,
            )?
        };
        let destination =
            destination.filter(|a| allowed.is_none_or(|ends| ends.contains(&a.terminal)));
        if let Some(connector) = destination {
            self.row.connector = Some(crate::wire_connector::row(project, connector));
            self.row.cursor = [
                connector.position.x.to_string(),
                connector.position.y.to_string(),
            ];
        }
        if !self.row.route_existing
            && input.cursor_label.is_none()
            && destination.is_none()
            && (self.extension.is_some() || source.is_some() || input.origin.is_some())
        {
            let excluded = self
                .extension
                .and_then(|(id, _)| project.drawing().route(id).map(|r| r.conductor));
            if let Some(join) = crate::wire_join_target::resolve(
                session,
                view,
                excluded,
                input.join.as_ref(),
                &input.cursor,
            )? {
                return self.joined_preview(session, &input, source, join);
            }
        }
        if self.extension.is_some() || source.is_none() || destination.is_none() {
            return self.open_preview(session, input, source, destination, cursor.position);
        }
        let source = source.expect("real-terminal branch");
        let end = destination.map_or(cursor.position, |a| a.position);
        let mut points = vec![source.position];
        for waypoint in input.points {
            extend(&mut points, point(waypoint.point)?, waypoint.vertical_first);
        }
        extend(&mut points, end, input.vertical_first);
        let mut candidate = project.clone();
        let mut displayed_route = self.route;
        self.row.message="Click a destination pin · empty clicks add bends · Flip bend changes the current elbow".into();
        if let Some(destination) = destination {
            if source.terminal == destination.terminal {
                self.row.message = "Choose a different real terminal".into();
                return Ok(self.response());
            }
            let matches = matching_conductors(project, [source.terminal, destination.terminal]);
            self.row.matches = matches
                .iter()
                .map(|id| WireMatch {
                    id: id.to_string(),
                    label: crate::object_caption::conductor(project, *id),
                    route: project
                        .drawing()
                        .conductor_routes(*id)
                        .find(|r| r.view == view)
                        .map(|r| r.id.to_string()),
                })
                .collect();
            let choice = if let Some(id) = self.existing {
                if input.choice.is_some() {
                    return Err(BridgeError::new(
                        "route",
                        "Routing cannot change the selected conductor",
                    ));
                }
                Some(ConnectionChoice::Existing(id))
            } else {
                match input.choice.as_deref() {
                    None if !matches.is_empty() => None,
                    None => Some(ConnectionChoice::New { parallel: false }),
                    Some("new") => Some(ConnectionChoice::New { parallel: true }),
                    Some(id) => Some(ConnectionChoice::Existing(
                        id.parse().map_err(|e| BridgeError::new("wire", e))?,
                    )),
                }
            };
            if let Some(choice) = choice {
                let preview = preview_connection(
                    session,
                    view,
                    [source.id, destination.id],
                    points.clone(),
                    self.route,
                    self.conductor,
                    choice,
                )
                .map_err(|e| {
                    BridgeError::new("wire", crate::wire_feedback::connection(project, e))
                })?;
                displayed_route = preview.route();
                candidate = preview.candidate(session).map_err(|e| {
                    BridgeError::new("wire", crate::wire_feedback::connection(project, e))
                })?;
                self.row.valid = true;
                self.row.message = if displayed_route != self.route {
                    "This conductor already has a route here · Finish selects it"
                } else {
                    "Connection ready · Finish commits once · Escape cancels"
                }
                .into();
                self.proposal = Some(preview);
            } else {
                self.row.message="These terminals are already connected · choose an existing conductor or Create another conductor".into();
            }
        }
        if self.proposal.is_none() && points.len() >= 2 {
            candidate
                .insert_conductor(Conductor::new(self.conductor, Some(source.terminal), None))
                .map_err(|e| BridgeError::new("wire", crate::wire_feedback::model(project, e)))?;
            candidate
                .insert_drawing_route(DrawingRoute {
                    id: self.route,
                    view,
                    conductor: self.conductor,
                    anchors: [Some(source.id), None],
                    points,
                    mode: RouteMode::Orthogonal,
                    appearance: project.drawing().settings().route_creation.clone(),
                })
                .map_err(|e| BridgeError::new("wire", crate::wire_feedback::model(project, e)))?;
        }
        if let Some(route) = candidate.drawing().route(displayed_route) {
            self.row
                .scene
                .push(crate::projection::route(&candidate, route));
        }
        let mut marker = crate::symbol_rows::anchor(project, source);
        marker.colour = "#176ca3".into();
        self.row.scene.push(marker);
        Ok(self.response())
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
fn extend(points: &mut Vec<DrawingPoint>, end: DrawingPoint, vertical: bool) {
    let start = *points.last().expect("source");
    if start == end {
        return;
    }
    let elbow = if vertical {
        DrawingPoint {
            x: start.x,
            y: end.y,
        }
    } else {
        DrawingPoint {
            x: end.x,
            y: start.y,
        }
    };
    if elbow != start && elbow != end {
        points.push(elbow);
    }
    points.push(end);
}

#[path = "wire_open_draft.rs"]
mod open;

#[path = "wire_join_draft.rs"]
mod join;

#[path = "wire_cable_draft.rs"]
mod cable;
