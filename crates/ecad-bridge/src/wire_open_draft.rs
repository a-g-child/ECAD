//! Floating creation and free-end continuation of a retained wire tool.
use super::*;
impl WireDraft {
    pub(super) fn open_preview(
        &mut self,
        session: &Session,
        input: Input,
        source: Option<&TerminalAnchor>,
        destination: Option<&TerminalAnchor>,
        cursor: DrawingPoint,
    ) -> Result<Response, BridgeError> {
        let project = session.project();
        let view = self.context.view.expect("captured view");
        if let Some((route, end)) = self.extension {
            let original = project.drawing().route(route).expect("captured route");
            let origin = if end == End::A {
                original.points[0]
            } else {
                *original.points.last().expect("valid route")
            };
            let mut points = vec![origin];
            for waypoint in input.points {
                extend(&mut points, point(waypoint.point)?, waypoint.vertical_first);
            }
            extend(
                &mut points,
                destination.map_or(cursor, |a| a.position),
                input.vertical_first,
            );
            if points.len() < 2 {
                return Ok(self.response());
            }
            let preview =
                preview_extend_wire(session, route, end, points, destination.map(|a| a.id))
                    .map_err(|error| {
                        let message = match error {
                            ConnectionError::Model(ModelError::Route(RouteError::LayoutRouteSetMismatch)) =>
                                "This wire is drawn on other sheets. Use Review wire endpoints to connect it.".into(),
                            error => crate::wire_feedback::connection(project, error),
                        };
                        BridgeError::new("wire", message)
                    })?;
            let candidate = preview.candidate(session).map_err(|e| {
                BridgeError::new("wire", crate::wire_feedback::connection(project, e))
            })?;
            self.row.scene = vec![crate::projection::route(
                &candidate,
                candidate.drawing().route(route).expect("proposed route"),
            )];
            self.row.valid = true;
            self.row.message="Continue routing · click to add bends · Enter or double-click to finish · Escape cancels".into();
            self.proposal = Some(preview);
            return Ok(self.response());
        }
        let origin = source
            .map(|a| a.position)
            .or(input.origin.map(point).transpose()?);
        self.row.origin = origin.map(|p| [p.x.to_string(), p.y.to_string()]);
        if let Some(source) = source {
            let mut marker = crate::symbol_rows::anchor(project, source);
            marker.colour = "#176ca3".into();
            self.row.scene.push(marker);
        }
        {
            if self.row.route_existing && source.is_none() {
                return Ok(self.response());
            }
            let Some(origin) = origin else {
                self.row.message =
                    "Click anywhere to start, including an empty position or a terminal pin".into();
                return Ok(self.response());
            };
            let mut points = vec![origin];
            for waypoint in input.points {
                extend(&mut points, point(waypoint.point)?, waypoint.vertical_first);
            }
            extend(
                &mut points,
                destination.map_or(cursor, |a| a.position),
                input.vertical_first,
            );
            if points.len() < 2 {
                return Ok(self.response());
            }
            if self.row.route_existing {
                // Existing conductor-first routing keeps its explicit terminal-binding contract.
                let mut candidate = project.clone();
                candidate
                    .insert_conductor(Conductor::new(
                        self.conductor,
                        source.map(|a| a.terminal),
                        None,
                    ))
                    .map_err(|e| {
                        BridgeError::new("wire", crate::wire_feedback::model(project, e))
                    })?;
                candidate
                    .insert_drawing_route(DrawingRoute {
                        id: self.route,
                        view,
                        conductor: self.conductor,
                        anchors: [source.map(|a| a.id), None],
                        points,
                        mode: RouteMode::Orthogonal,
                        appearance: project.drawing().settings().route_creation.clone(),
                    })
                    .map_err(|e| {
                        BridgeError::new("wire", crate::wire_feedback::model(project, e))
                    })?;
                self.row.scene.push(crate::projection::route(
                    &candidate,
                    candidate.drawing().route(self.route).expect("preview"),
                ));
                return Ok(self.response());
            }
            let preview = preview_open_wire(
                session,
                view,
                [source.map(|a| a.id), destination.map(|a| a.id)],
                points,
                self.route,
                self.conductor,
            )
            .map_err(|e| BridgeError::new("wire", crate::wire_feedback::connection(project, e)))?;
            let candidate = preview.candidate(session).map_err(|e| {
                BridgeError::new("wire", crate::wire_feedback::connection(project, e))
            })?;
            self.row.scene.push(crate::projection::route(
                &candidate,
                candidate.drawing().route(self.route).expect("preview"),
            ));
            self.row.valid = true;
            self.row.message="Click to add bends · Click a terminal to connect · Enter or double-click to finish floating".into();
            self.proposal = Some(preview);
            Ok(self.response())
        }
    }
}
