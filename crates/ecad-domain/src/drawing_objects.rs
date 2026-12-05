//! Minimal real drawing carriers for styles; no electrical routing is implied.

use crate::{
    Appearance, DrawingError, DrawingPoint, DrawingRole, LabelId, PolylineId, StylePatch, ViewId,
};

/// A drawing scope, independent of electrical subsystem containment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawingView {
    /// Stable view identity.
    pub id: ViewId,
    /// Display name; document insertion validates nonblank values.
    pub name: String,
    /// Per-property view overrides, shared across applicable graphical roles.
    pub overrides: StylePatch,
}
/// A free-standing text annotation. Device-linked/live labels are later work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawingLabel {
    /// Stable annotation identity.
    pub id: LabelId,
    /// Existing drawing view.
    pub view: ViewId,
    /// Annotation text; insertion requires a nonblank value.
    pub text: String,
    /// Document location in micrometres.
    pub position: DrawingPoint,
    /// Style link and explicit per-property intent.
    pub appearance: Appearance,
}
/// One retained graphical path; it does not establish electrical connectivity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawingPolyline {
    /// Circular arc through three ordered controls: start, point on the curve, end.
    pub arc: bool,
    /// Circular corner radii in micrometres, in outline vertex order (templates start at top left clockwise).
    pub corner_radii: [u32; 4],
    /// Stable graphical path identity.
    pub id: PolylineId,
    /// Existing drawing view.
    pub view: ViewId,
    /// True for an analytic ellipse represented by two opposite bounding corners.
    pub ellipse: bool,
    /// Ordered whole-object geometry in document units.
    pub points: Vec<DrawingPoint>,
    /// Stroke style link and explicit per-property intent.
    pub appearance: Appearance,
}
impl DrawingLabel {
    pub(crate) fn validate(&self) -> Result<(), DrawingError> {
        if self.text.trim().is_empty() {
            return Err(DrawingError::EmptyName);
        }
        self.appearance.overrides.validate_role(DrawingRole::Text)
    }
}
impl DrawingPolyline {
    /// Three distinct, noncollinear integer points define one directed circular arc.
    pub fn valid_arc(points: &[DrawingPoint]) -> bool {
        let [a, b, c] = points else { return false };
        let dx = i128::from(b.x) - i128::from(a.x);
        let dy = i128::from(b.y) - i128::from(a.y);
        let ex = i128::from(c.x) - i128::from(a.x);
        let ey = i128::from(c.y) - i128::from(a.y);
        // Compare the signed cross products without overflowing even at opposite i64 extremes.
        (
            dx.signum() * ey.signum(),
            dx.unsigned_abs() * ey.unsigned_abs(),
        ) != (
            dy.signum() * ex.signum(),
            dy.unsigned_abs() * ex.unsigned_abs(),
        )
    }
    pub(crate) fn validate(&self) -> Result<(), DrawingError> {
        if self.arc
            && (self.ellipse || self.corner_radii != [0; 4] || !Self::valid_arc(&self.points))
        {
            return Err(DrawingError::InvalidPath);
        }
        if self.corner_radii != [0; 4]
            && (self.ellipse
                || !crate::DrawingRectangle::fits_corner_radii(&self.points, self.corner_radii))
        {
            return Err(DrawingError::InvalidPath);
        }
        if self.ellipse && !matches!(self.points.as_slice(), [a,b] if a.x != b.x && a.y != b.y) {
            return Err(DrawingError::InvalidPath);
        }
        crate::validate_graphic_path(&self.points)?;
        self.appearance.overrides.validate_role(DrawingRole::Stroke)
    }
}
