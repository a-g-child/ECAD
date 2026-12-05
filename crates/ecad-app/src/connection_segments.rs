//! Closed simultaneous wire/cable span offsets, preserving every physical attachment.
use crate::*;
use ecad_domain::*;
use std::collections::{BTreeMap, BTreeSet};
/// One captured geometry-only group; all paths are validated together before commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionSegmentsPreview {
    pub(crate) revision: Revision,
    pub(crate) view: ViewId,
    pub(crate) selection: BTreeSet<ObjectRef>,
    pub(crate) wires: BTreeMap<RouteId, BTreeSet<usize>>,
    pub(crate) cables: BTreeMap<CableId, BTreeSet<usize>>,
    pub(crate) commands: Vec<Command>,
    /// Exact projected wire routes.
    pub(crate) routes: Vec<DrawingRoute>,
    /// Exact projected cable depictions.
    pub(crate) links: Vec<SymbolCableLink>,
}
/// Validate a captured mixed span selection in one drawing view.
/// # Errors
/// Rejects missing/mismatched targets, stale span indices and nonorthogonal paths.
pub fn validate_connection_segments(p: &Project, c: &ActionContext) -> Result<(), ModelError> {
    let view = c
        .view
        .ok_or_else(|| ConnectorError("Choose a drawing sheet".into()))?;
    let expected: BTreeSet<_> = c
        .route_segments
        .keys()
        .map(|id| ObjectRef::Route(*id))
        .chain(c.cable_segments.keys().map(|id| ObjectRef::Cable(*id)))
        .collect();
    if expected.is_empty() || expected != c.selection {
        return Err(ConnectorError("Keep the exact selected connection spans".into()).into());
    }
    if !c.route_segments.is_empty() {
        crate::validate_route_segments(
            p,
            view,
            &c.route_segments
                .keys()
                .map(|id| ObjectRef::Route(*id))
                .collect(),
            &c.route_segments,
        )?;
    }
    for (id, indices) in &c.cable_segments {
        let path = p.cable_path(view, *id)?;
        if path.points
            != p.symbol_cable_points(p.symbol_cable_link(view, *id).expect("validated depiction"))?
        {
            return Err(ConnectorError(
                "Edit this cable path into horizontal and vertical spans before grouping it".into(),
            )
            .into());
        }
        if indices.is_empty() || indices.iter().any(|i| *i >= path.points.len() - 1) {
            return Err(
                ConnectorError("Choose current cable segments on this sheet".into()).into(),
            );
        }
    }
    Ok(())
}
/// Prepare one common X/Y nudge across original wire and cable segments.
/// # Errors
/// Rejects invalid captured targets, overflow and invalid geometry without partial edits.
pub fn preview_connection_segments(
    s: &Session,
    c: &ActionContext,
    offset: DrawingPoint,
) -> Result<ConnectionSegmentsPreview, ModelError> {
    if c.revision != Some(s.revision()) {
        return Err(ConnectorError(
            "The drawing changed; select the connection spans again".into(),
        )
        .into());
    }
    let p = s.project();
    validate_connection_segments(p, c)?;
    let view = c.view.expect("validated view");
    let mut result = ConnectionSegmentsPreview {
        revision: s.revision(),
        view,
        selection: c.selection.clone(),
        wires: c.route_segments.clone(),
        cables: c.cable_segments.clone(),
        commands: vec![],
        routes: vec![],
        links: vec![],
    };
    for (id, indices) in &c.route_segments {
        let route = p
            .drawing()
            .route(*id)
            .expect("validated route")
            .nudged_segments(indices, offset)?;
        result
            .commands
            .push(Command::Route(RouteCommand::Replace(route.clone())));
        result.routes.push(route);
    }
    for (id, indices) in &c.cable_segments {
        let original = p.cable_path(view, *id)?;
        let points = original
            .nudged_segments(indices, offset)
            .map_err(|e| ConnectorError(e.to_string()))?
            .points;
        let mut link = p
            .symbol_cable_link(view, *id)
            .expect("validated cable")
            .clone();
        if points != original.points {
            link.points = points;
        }
        result.commands.push(Command::SymbolCableLink {
            view,
            cable: *id,
            link: Some(link.clone()),
        });
        result.links.push(link);
    }
    let mut candidate = p.clone();
    for command in &result.commands {
        command.apply(&mut candidate)?;
    }
    candidate.validate()?;
    Ok(result)
}

impl ConnectionSegmentsPreview {
    /// Exact projected wire routes, retaining their identities and attachments.
    pub fn routes(&self) -> &[DrawingRoute] {
        &self.routes
    }
    /// Exact projected cable paths, retaining per-view appearance and real core mappings.
    pub fn links(&self) -> &[SymbolCableLink] {
        &self.links
    }
    /// Apply the closed proposal at its original revision as one undo step.
    /// # Errors
    /// Stale sessions or invalid geometry reject without a partial edit.
    pub fn commit<S: VersionedProjectStore>(self, d: &mut Document<S>) -> Result<bool, EditError> {
        d.execute_batch(self.revision, self.commands)
    }
}
