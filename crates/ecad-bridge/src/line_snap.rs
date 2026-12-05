//! Resolve graphical line relations against the active sheet or symbol definition.
use crate::{dto::BridgeError, placement::Cursor};
use ecad_domain::*;
use serde::Deserialize;
use serde_json::Value;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Mode {
    Perpendicular,
    Tangent,
    Nearest,
    Ortho,
    Polar15,
    Polar30,
    Polar45,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LineSnap {
    mode: Mode,
    tolerance_um: u32,
}
impl LineSnap {
    pub fn take(value: &mut Value) -> Result<Option<Self>, BridgeError> {
        value
            .as_object_mut()
            .and_then(|v| v.remove("line_snap"))
            .map(serde_json::from_value)
            .transpose()
            .map_err(|e| BridgeError::new("snap", e))
    }
    fn resolve(
        &self,
        start: DrawingPoint,
        pointer: DrawingPoint,
        visit: impl FnOnce(&mut LineCapture),
    ) -> Result<Option<DrawingPoint>, BridgeError> {
        let tracking = |mode: LineTracking| {
            mode.endpoint(start, pointer).map(Some).ok_or_else(|| {
                BridgeError::new("coordinate", "Tracked endpoint exceeds drawing bounds")
            })
        };
        let relation = match self.mode {
            Mode::Ortho => return tracking(LineTracking::Ortho),
            Mode::Polar15 => return tracking(LineTracking::Polar15),
            Mode::Polar30 => return tracking(LineTracking::Polar30),
            Mode::Polar45 => return tracking(LineTracking::Polar45),
            Mode::Perpendicular => LineRelation::Perpendicular,
            Mode::Tangent => LineRelation::Tangent,
            Mode::Nearest => LineRelation::Nearest,
        };
        let mut query = LineCapture::new(relation, start, pointer, self.tolerance_um);
        visit(&mut query);
        Ok(query.position())
    }
    pub fn label(&self) -> &'static str {
        match self.mode {
            Mode::Perpendicular => "Perpendicular",
            Mode::Tangent => "Tangent",
            Mode::Nearest => "Nearest",
            Mode::Ortho => "Ortho",
            Mode::Polar15 => "Polar 15°",
            Mode::Polar30 => "Polar 30°",
            Mode::Polar45 => "Polar 45°",
        }
    }
    pub fn sheet(
        &self,
        drawing: &DrawingDocument,
        view: ViewId,
        start: DrawingPoint,
        p: DrawingPoint,
    ) -> Result<Option<Cursor>, BridgeError> {
        let position = self.resolve(start, p, |query| {
            for r in drawing.routes().filter(|r| r.view == view) {
                query.path(&r.points);
            }
            for l in drawing.polylines().filter(|l| l.view == view) {
                if l.ellipse {
                    query.consider(SnapPrimitive::Ellipse(l.points[0], l.points[1]));
                } else if !l.arc {
                    query.artwork_path(&l.points, l.corner_radii);
                }
            }
        })?;
        Ok(position.map(|position| Cursor {
            position,
            snap: Some(self.label().into()),
            snap_sources: Vec::new(),
            held: None,
            chosen: Some(0),
            candidates: 1,
        }))
    }
    pub fn symbol(
        &self,
        body: &SymbolContent,
        start: DrawingPoint,
        p: DrawingPoint,
    ) -> Result<Option<DrawingPoint>, BridgeError> {
        self.resolve(start, p, |query| {
            for a in body.artwork() {
                match &a.shape {
                    SymbolArtworkShape::Path(points) => query.artwork_path(points, a.corner_radii),
                    SymbolArtworkShape::Ellipse { a, b } => {
                        query.consider(SnapPrimitive::Ellipse(*a, *b))
                    }
                    SymbolArtworkShape::Text(_) => (),
                }
            }
        })
    }
}
