//! Closed multi-span geometry proposals and shared captured-selection validation.
use crate::{RouteSegmentPreview, Session};
use ecad_domain::*;
use std::collections::{BTreeMap, BTreeSet};
/// Validate exact original segment indices and their complete same-view owning route selection.
/// # Errors
/// Rejects empty/mismatched targets, missing routes, nonorthogonal paths and unavailable indices.
pub fn validate_route_segments(
    project: &Project,
    view: ViewId,
    selection: &BTreeSet<ObjectRef>,
    segments: &BTreeMap<RouteId, BTreeSet<usize>>,
) -> Result<(), RouteError> {
    if segments.is_empty()
        || selection != &segments.keys().map(|id| ObjectRef::Route(*id)).collect()
    {
        return Err(RouteError::LayoutRouteSetMismatch);
    }
    for (id, indices) in segments {
        let route = project
            .drawing()
            .route(*id)
            .ok_or(RouteError::MissingRoute(*id))?;
        if route.view != view {
            return Err(RouteError::LayoutRouteSetMismatch);
        }
        if route.mode != RouteMode::Orthogonal {
            return Err(RouteError::OrthogonalRequired(*id));
        }
        if indices.is_empty()
            || indices
                .iter()
                .any(|i| *i >= route.points.len().saturating_sub(1))
        {
            return Err(RouteError::InvalidIndex(*id));
        }
    }
    Ok(())
}
/// Offset original spans simultaneously and validate one complete geometry-only proposal.
/// # Errors
/// Rejects invalid selection, overflow or attachment/geometry conflicts without session edits.
pub fn preview_route_segments(
    session: &Session,
    view: ViewId,
    segments: BTreeMap<RouteId, BTreeSet<usize>>,
    offset: DrawingPoint,
) -> Result<RouteSegmentPreview, ModelError> {
    let project = session.project();
    validate_route_segments(
        project,
        view,
        &segments.keys().map(|id| ObjectRef::Route(*id)).collect(),
        &segments,
    )?;
    let routes = segments
        .iter()
        .map(|(id, indices)| {
            project
                .drawing()
                .route(*id)
                .expect("validated route")
                .nudged_segments(indices, offset)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut candidate = project.clone();
    for route in &routes {
        candidate.replace_drawing_route(route.clone())?;
    }
    candidate.validate()?;
    Ok(RouteSegmentPreview::group(
        session.revision(),
        routes,
        segments,
    ))
}
