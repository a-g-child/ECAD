//! Wire join previews reuse the electrical dispatcher and keep target acceptance explicit.
use super::*;
impl WireDraft {
    pub(super) fn joined_preview(
        &mut self,
        session: &Session,
        input: &Input,
        source: Option<&TerminalAnchor>,
        join: crate::wire_join_target::JoinTarget,
    ) -> Result<Response, BridgeError> {
        let position = point(join.row.position.clone())?;
        let (base, end) = if let Some((route, end)) = self.extension {
            let original = session
                .project()
                .drawing()
                .route(route)
                .expect("captured route");
            let origin = if end == End::A {
                original.points[0]
            } else {
                *original.points.last().unwrap()
            };
            let mut points = vec![origin];
            for w in &input.points {
                extend(&mut points, point(w.point.clone())?, w.vertical_first);
            }
            extend(&mut points, position, input.vertical_first);
            (preview_extend_wire(session, route, end, points, None), end)
        } else {
            let Some(origin) =
                source
                    .map(|a| a.position)
                    .or(input.origin.clone().map(point).transpose()?)
            else {
                return Ok(self.response());
            };
            let mut points = vec![origin];
            for w in &input.points {
                extend(&mut points, point(w.point.clone())?, w.vertical_first);
            }
            extend(&mut points, position, input.vertical_first);
            (
                preview_open_wire(
                    session,
                    self.context.view.unwrap(),
                    [source.map(|a| a.id), None],
                    points,
                    self.route,
                    self.conductor,
                ),
                End::B,
            )
        };
        self.row.connector = Some(join.row.clone());
        self.row.cursor = join.row.position.clone();
        let ids = self.join_ids()?;
        let project = session.project();
        // Keep the valid floating rubber visible when this particular electrical join is blocked.
        if let Ok(base) = &base {
            let candidate = base.candidate(session).map_err(|e| {
                BridgeError::new("join", crate::wire_feedback::connection(project, e))
            })?;
            if let Some(route) = candidate.drawing().route(base.route()) {
                self.row
                    .scene
                    .push(crate::projection::route(&candidate, route));
            }
            if let Some(anchor) = source {
                let mut marker = crate::symbol_rows::anchor(session.project(), anchor);
                marker.colour = "#176ca3".into();
                self.row.scene.push(marker);
            }
        }
        let proposed = base
            .map_err(|e| crate::wire_feedback::connection(project, e))
            .and_then(|base| {
                preview_wire_join(session, base, end, join.target.clone(), ids)
                    .map_err(|e| join.blocked_message(project, e))
            });
        let proposed = match proposed {
            Ok(p) => p,
            Err(reason) => {
                if let Some(c) = &mut self.row.connector {
                    c.available = false;
                    c.label = reason.clone();
                }
                self.row.message = reason;
                return Ok(self.response());
            }
        };
        self.row.join_notices = proposed.notices().to_vec();
        let connection = proposed.into_connection();
        let candidate = connection
            .candidate(session)
            .map_err(|e| BridgeError::new("join", crate::wire_feedback::connection(project, e)))?;
        self.project_join(session, &candidate);
        if let Some(a) = source {
            let mut marker = crate::symbol_rows::anchor(session.project(), a);
            marker.colour = "#176ca3".into();
            self.row.scene.push(marker);
        }
        if input.join.is_some() {
            self.row.valid = true;
            self.row.message = "Connection ready · Escape cancels".into();
            self.proposal = Some(connection);
        } else {
            self.row.message = format!("{} · Alt bypasses connection snapping", join.row.label);
        }
        Ok(self.response())
    }
    fn join_ids(&mut self) -> Result<WireJoinIds, BridgeError> {
        if self.join_ids.is_none() {
            use ecad_adapters::RandomIds as R;
            self.join_ids = Some(WireJoinIds {
                device: R::device().map_err(|e| BridgeError::new("identity", e))?,
                terminal: R::terminal().map_err(|e| BridgeError::new("identity", e))?,
                anchor: R::anchor().map_err(|e| BridgeError::new("identity", e))?,
                conductor: R::conductor().map_err(|e| BridgeError::new("identity", e))?,
                route: R::route().map_err(|e| BridgeError::new("identity", e))?,
            });
        }
        Ok(self.join_ids.expect("allocated join identities"))
    }
    fn project_join(&mut self, session: &Session, candidate: &Project) {
        let project = session.project();
        let view = self.context.view.unwrap();
        self.row.scene = candidate
            .drawing()
            .routes()
            .filter(|r| r.view == view && project.drawing().route(r.id) != Some(*r))
            .map(|r| crate::projection::route(candidate, r))
            .collect();
        self.row.removed = project
            .drawing()
            .routes()
            .filter(|r| r.view == view && candidate.drawing().route(r.id).is_none())
            .map(|r| Target::from(ObjectRef::Route(r.id)))
            .collect();
        self.row.scene.extend(
            candidate
                .drawing()
                .terminal_anchors()
                .filter(|a| a.view == view && project.drawing().terminal_anchor(a.id).is_none())
                .map(|a| crate::symbol_rows::anchor(candidate, a)),
        );
    }
}
