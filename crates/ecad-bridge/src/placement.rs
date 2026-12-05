//! Shared view-local cursor resolution for creation tools, never electrical attachment.
use crate::dto::{BridgeError, Target};
use ecad_app::Session;
use ecad_domain::*;
use serde::Deserialize;
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CursorInput {
    #[serde(default)]
    pub grid: crate::GridInput,
    pub x: String,
    pub y: String,
    pub exact: bool,
    pub suppressed: bool,
    pub candidate: Option<usize>,
    pub tolerance_um: u32,
}
/// An acquired object point within the current, revision-checked placement draft.
#[derive(Clone, Copy, Debug)]
pub(crate) struct HeldSnap {
    target: SnapTarget,
    position: DrawingPoint,
}
impl HeldSnap {
    fn within_release(self, position: DrawingPoint, tolerance_um: u32) -> bool {
        let radius = u64::from(tolerance_um) * 3 / 2;
        let dx = self.position.x.abs_diff(position.x);
        let dy = self.position.y.abs_diff(position.y);
        dx <= radius
            && dy <= radius
            && u128::from(dx).pow(2) + u128::from(dy).pow(2) <= u128::from(radius).pow(2)
    }
}
#[derive(Clone, Debug)]
pub(crate) struct Cursor {
    pub position: DrawingPoint,
    pub candidates: usize,
    pub chosen: Option<usize>,
    pub snap: Option<String>,
    pub snap_sources: Vec<Target>,
    pub held: Option<HeldSnap>,
}
pub(crate) fn resolve(
    session: &Session,
    view: ViewId,
    input: CursorInput,
    held: Option<HeldSnap>,
) -> Result<Cursor, BridgeError> {
    let parse = |text: &str| {
        text.parse::<i64>().map_err(|_| {
            BridgeError::new(
                "coordinate",
                "Enter a valid coordinate within the supported range",
            )
        })
    };
    let mut position = DrawingPoint {
        x: parse(&input.x)?,
        y: parse(&input.y)?,
    };
    let grid = input.grid.resolve()?;
    let candidates = if input.exact || input.suppressed {
        vec![]
    } else {
        session
            .project()
            .drawing()
            .snap_candidates(&SnapQuery {
                view,
                position,
                excluded: Default::default(),
                settings: SnapSettings {
                    tolerance_um: input.tolerance_um,
                    terminals: true,
                    endpoints: true,
                    midpoints: true,
                    centres: true,
                    quadrants: true,
                    intersections: true,
                    grid,
                },
            })
            .map_err(|e| BridgeError::new("snap", e))?
    };
    let retained = held.filter(|snap| {
        !input.exact
            && !input.suppressed
            && candidates.is_empty()
            && snap.within_release(position, input.tolerance_um)
    });
    let count = candidates.len() + usize::from(retained.is_some());
    let chosen = if input.exact || input.suppressed {
        None
    } else {
        match input.candidate {
            Some(index) if index >= count => {
                return Err(BridgeError::new(
                    "snap",
                    "Snap candidate is no longer available",
                ));
            }
            Some(index) => Some(index),
            None => (count != 0).then_some(0),
        }
    };
    let snap = chosen.and_then(|index| {
        candidates
            .get(index)
            .map(|candidate| HeldSnap {
                target: candidate.target,
                position: candidate.position,
            })
            .or(retained)
    });
    let target = snap.map(|snap| {
        position = snap.position;
        snap.target
    });
    Ok(Cursor {
        position,
        candidates: count,
        chosen,
        snap: target.map(|target| snap_label(target).to_string()),
        snap_sources: target.map_or_else(Vec::new, snap_sources),
        held: snap.filter(|snap| snap.target != SnapTarget::Grid),
    })
}

pub(crate) fn snap_label(target: SnapTarget) -> &'static str {
    match target {
        SnapTarget::Terminal(_) => "Terminal",
        SnapTarget::RouteEndpoint { .. }
        | SnapTarget::PolylineEndpoint { .. }
        | SnapTarget::ArtworkSideEnd { .. } => "Endpoint",
        SnapTarget::RouteMidpoint { .. } | SnapTarget::PolylineMidpoint { .. } => "Midpoint",
        SnapTarget::ArtworkCentre(_) => "Centre",
        SnapTarget::EllipseQuadrant { .. } => "Quadrant",
        SnapTarget::Intersection { .. } => "Intersection",
        SnapTarget::Grid => "Grid",
    }
}

/// Drawing representations involved in the captured snap, independent of its display text.
pub(crate) fn snap_sources(target: SnapTarget) -> Vec<Target> {
    let object = match target {
        SnapTarget::Terminal(anchor) => ObjectRef::Anchor(anchor),
        SnapTarget::RouteEndpoint { route, .. } | SnapTarget::RouteMidpoint { route, .. } => {
            ObjectRef::Route(route)
        }
        SnapTarget::PolylineEndpoint { polyline, .. }
        | SnapTarget::ArtworkSideEnd { polyline, .. }
        | SnapTarget::PolylineMidpoint { polyline, .. }
        | SnapTarget::ArtworkCentre(polyline)
        | SnapTarget::EllipseQuadrant { polyline, .. } => ObjectRef::Polyline(polyline),
        SnapTarget::Intersection { first, second, .. } => {
            let mut sources = vec![first.0.into()];
            if first.0 != second.0 {
                sources.push(second.0.into());
            }
            return sources;
        }
        SnapTarget::Grid => return Vec::new(),
    };
    vec![object.into()]
}
