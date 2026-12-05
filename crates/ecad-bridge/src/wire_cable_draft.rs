//! Contextual cable targeting within the shared wire tool; ports never become terminal buses.
use super::*;
use std::collections::BTreeSet;
fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("cable", e)
}
fn symbol<'a>(
    p: &'a Project,
    view: ViewId,
    id: &str,
) -> Result<&'a SymbolRepresentation, BridgeError> {
    p.symbol_representation(id.parse().map_err(error)?)
        .filter(|s| s.view == view)
        .ok_or_else(|| error("Choose a connector on the captured drawing"))
}
fn collapsed(p: &Project, s: &SymbolRepresentation) -> bool {
    s.connector.is_some()
        && p.symbol_revision(s.symbol)
            .is_some_and(|b| b.connector_contacts().is_some())
}
fn row(
    p: &Project,
    s: &SymbolRepresentation,
    available: bool,
    label: String,
) -> crate::wire_connector::WireConnector {
    let position = p.cable_attachment_position(s.id).unwrap_or(s.origin);
    crate::wire_connector::WireConnector {
        kind: "cable_connector".into(),
        end: None,
        segment: None,
        available,
        target: ObjectRef::Symbol(s.id).into(),
        position: [position.x.to_string(), position.y.to_string()],
        label,
    }
}
fn caption(p: &Project, s: &SymbolRepresentation) -> String {
    let d = p.device(s.device).expect("validated symbol");
    if s.pins.len() == 1 {
        return p
            .device(s.overview_device.unwrap_or(s.device))
            .expect("validated device")
            .designation()
            .into();
    }
    let c = d
        .connector(s.connector.expect("collapsed"))
        .expect("validated group");
    if c.standalone {
        d.designation().into()
    } else {
        format!("{}.{}", d.designation(), c.name)
    }
}
impl WireDraft {
    pub(super) fn cable_preview(
        &mut self,
        session: &Session,
        input: &Input,
    ) -> Result<Option<Response>, BridgeError> {
        let p = session.project();
        let view = self.context.view.expect("checked view");
        let source = input
            .source_connector
            .as_deref()
            .map(|id| symbol(p, view, id))
            .transpose()?;
        if input.cursor_label.is_some() && !self.overview && source.is_none() {
            return Ok(None);
        }
        let eligible = |s: &SymbolRepresentation| {
            if self.overview {
                s.pins.len() == 1
            } else {
                collapsed(p, s)
            }
        };
        if source.is_some_and(|s| !eligible(s)) {
            return Err(error("Start a cable at a cable connector symbol"));
        }
        let direct = input
            .destination_symbol
            .as_deref()
            .map(|id| symbol(p, view, id))
            .transpose()?;
        let target = if input.cursor_label.is_some() {
            None
        } else if self.overview && direct.is_none() {
            crate::wire_connector::resolve(
                session,
                view,
                None,
                input.destination.as_deref(),
                &input.cursor,
            )?
            .and_then(|a| p.symbol_anchor_owner(a.id))
            .and_then(|id| p.symbol_representation(id))
        } else if direct.is_some() {
            direct
        } else if input.destination.is_none() && !input.cursor.exact && !input.cursor.suppressed {
            let cursor = point([input.cursor.x.clone(), input.cursor.y.clone()])?;
            let tolerance = u128::from(input.cursor.tolerance_um);
            let nearest = p
                .symbol_representations()
                .filter(|s| {
                    s.view == view && collapsed(p, s) && source.is_none_or(|start| start.id != s.id)
                })
                .filter_map(|s| {
                    let dx = (i128::from(s.origin.x) - i128::from(cursor.x)).unsigned_abs();
                    let dy = (i128::from(s.origin.y) - i128::from(cursor.y)).unsigned_abs();
                    if dx > tolerance || dy > tolerance {
                        return None;
                    }
                    let distance = dx * dx + dy * dy;
                    (distance <= tolerance * tolerance).then_some((distance, s.id, s))
                })
                .min_by_key(|(distance, id, _)| (*distance, *id))
                .map(|(_, _, s)| s);
            if nearest.is_some()
                && crate::wire_connector::resolve(session, view, None, None, &input.cursor)?
                    .is_none()
            {
                nearest
            } else {
                None
            }
        } else {
            None
        };
        let target = target.filter(|t| source.is_none_or(|s| s.id != t.id));
        let cable_target = target.filter(|s| eligible(s));
        if !self.overview && source.is_none() && cable_target.is_none() {
            return Ok(None);
        }
        self.row.cable = true;
        if self.row.route_existing
            || self.extension.is_some()
            || input.join.is_some()
            || input.choice.is_some()
            || input.source.is_some()
            || (source.is_none() && input.origin.is_some())
        {
            self.row.message="Cable fan-out to individual pins is not available yet. Connect cable connector symbols, or use a detailed symbol to wire individual cores.".into();
            if let Some(t) = cable_target {
                self.row.connector = Some(row(p, t, false, self.row.message.clone()));
            }
            return Ok(Some(self.response()));
        }
        let pin = if input.cursor_label.is_none() && source.is_some() && cable_target.is_none() {
            crate::wire_connector::resolve(
                session,
                view,
                None,
                input.destination.as_deref(),
                &input.cursor,
            )?
        } else {
            None
        };
        if source.is_some()
            && (pin.is_some()
                || (input.destination.is_some() && cable_target.is_none())
                || target.is_some_and(|s| !eligible(s)))
        {
            self.row.message="Cable fan-out needs explicit core-to-pin connections. Use a cable connector here; individual pin wiring belongs on a detailed symbol.".into();
            if let Some(pin) = pin {
                let mut feedback = crate::wire_connector::row(p, pin);
                feedback.available = false;
                feedback.label = format!("{} · {}", feedback.label, self.row.message);
                self.row.connector = Some(feedback);
            } else if let Some(t) = target {
                self.row.connector = Some(row(p, t, false, self.row.message.clone()));
            }
            return Ok(Some(self.response()));
        }
        if let Some(t) = cable_target {
            let pos = p.cable_attachment_position(t.id).expect("eligible");
            self.row.cursor = [pos.x.to_string(), pos.y.to_string()];
            self.row.connector = Some(row(
                p,
                t,
                true,
                format!(
                    "{} {}",
                    if source.is_some() {
                        "Connect cable to"
                    } else {
                        "Start cable at"
                    },
                    caption(p, t)
                ),
            ));
        }
        self.row.message = "Click a cable connector to start · Escape cancels".into();
        let Some(source) = source else {
            return Ok(Some(self.response()));
        };
        self.row.message = if self.overview {"Click a single-contact symbol to finish, or click to add a bend"} else {"Click a destination cable connector · reference contacts map automatically · Escape cancels"}.into();
        let end = cable_target
            .and_then(|s| p.cable_attachment_position(s.id))
            .unwrap_or(point(self.row.cursor.clone())?);
        let mut points = vec![
            p.cable_attachment_position(source.id)
                .expect("eligible source"),
        ];
        for waypoint in &input.points {
            extend(
                &mut points,
                point(waypoint.point.clone())?,
                waypoint.vertical_first,
            );
        }
        extend(&mut points, end, input.vertical_first);
        if points.len() > 1 {
            let mut ghost = crate::symbol_rows::symbol(p, source);
            ghost.symbol = None;
            ghost.target = ObjectRef::Cable(self.cable_id).into();
            ghost.shape = "path".into();
            ghost.points = points
                .iter()
                .map(|p| [p.x as f64 / 1000.0, p.y as f64 / 1000.0])
                .collect();
            ghost.label = "Cable preview".into();
            self.row.scene.push(ghost);
        }
        if let Some(target) = cable_target {
            let mut labels = BTreeSet::new();
            for s in [source, target].into_iter().filter(|_| !self.overview) {
                labels.extend(
                    p.device(s.device)
                        .expect("owner")
                        .connector(s.connector.expect("group"))
                        .expect("group")
                        .contacts
                        .values(),
                );
            }
            while self.cable_cores.len() < labels.len() {
                self.cable_cores
                    .push(ecad_adapters::RandomIds::conductor().map_err(error)?);
            }
            let name = next_cable_name(p);
            let proposal = if self.overview {
                preview_overview_cable(
                    session,
                    view,
                    [source.id, target.id],
                    self.cable_id,
                    name,
                    None,
                )
            } else {
                preview_connector_cable(
                    session,
                    view,
                    [source.id, target.id],
                    self.cable_id,
                    name,
                    self.cable_cores[..labels.len()].to_vec(),
                    true,
                )
            }
            .map_err(error)?
            .with_cable_path(session, source.id, points)
            .map_err(error)?;
            let candidate = proposal.candidate(session).map_err(error)?;
            let link = candidate
                .symbol_cable_link(view, self.cable_id)
                .or_else(|| {
                    candidate.symbol_cable_links().find(|l| {
                        l.view == view
                            && ((l.a == source.id && l.b == target.id)
                                || (l.b == source.id && l.a == target.id))
                    })
                })
                .expect("prepared link");
            self.row.scene = vec![crate::connector_edits::cable_row(&candidate, link)];
            self.row.removed = vec![ObjectRef::Cable(link.cable).into()];
            self.row.valid = true;
            self.row.message =
                "Cable ready · click to connect · reference mapping is automatic".into();
            if self.overview {
                self.row.message = "Overview cable ready · click to connect".into();
            }
            self.cable_proposal = Some(proposal);
        }
        Ok(Some(self.response()))
    }
}
