//! Fixed document units and portable style requests, independent of screen/theme values.

use crate::DrawingError;

/// Positive document distance in integer micrometres, never pixels or physical wire area.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawingLength(u32);
impl DrawingLength {
    /// Construct a positive distance; 2,500 micrometres is 2.5 mm.
    /// # Errors
    /// Zero is invalid for text height and visible stroke width.
    pub fn new(micrometres: u32) -> Result<Self, DrawingError> {
        if micrometres == 0 {
            return Err(DrawingError::ZeroLength);
        }
        Ok(Self(micrometres))
    }
    /// Return the exact document distance in micrometres.
    pub fn micrometres(self) -> u32 {
        self.0
    }
}
/// Signed document coordinates in integer micrometres, independent of zoom.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrawingPoint {
    /// Horizontal coordinate in micrometres.
    pub x: i64,
    /// Vertical coordinate in micrometres.
    pub y: i64,
}
impl DrawingPoint {
    /// Integer midpoint in document units, rounding half-micrometres down on each axis.
    pub fn midpoint(self, other: Self) -> Self {
        // The average of two i64 values remains representable; Euclidean division rounds down.
        DrawingPoint {
            x: i64::try_from((i128::from(self.x) + i128::from(other.x)).div_euclid(2))
                .expect("bounded average"),
            y: i64::try_from((i128::from(self.y) + i128::from(other.y)).div_euclid(2))
                .expect("bounded average"),
        }
    }

    /// Translate in integer micrometres without wrapping or saturating coordinates.
    /// # Errors
    /// Returns coordinate overflow if either resulting coordinate cannot fit in i64.
    pub fn translated(self, delta: Self) -> Result<Self, DrawingError> {
        Ok(Self {
            x: self
                .x
                .checked_add(delta.x)
                .ok_or(DrawingError::CoordinateOverflow)?,
            y: self
                .y
                .checked_add(delta.y)
                .ok_or(DrawingError::CoordinateOverflow)?,
        })
    }
}
/// Output RGB colour; application theme/selection colours never enter this value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrawingColour {
    /// Red channel, 0–255.
    pub red: u8,
    /// Green channel, 0–255.
    pub green: u8,
    /// Blue channel, 0–255.
    pub blue: u8,
}
/// A requested font family. Availability/substitution is a future renderer responsibility.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontFamily(String);
impl FontFamily {
    /// Preserve a nonblank family request without consulting personal machine settings.
    /// # Errors
    /// Rejects blank requests.
    pub fn new(name: impl Into<String>) -> Result<Self, DrawingError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(DrawingError::EmptyName);
        }
        Ok(Self(name))
    }
    /// Inspect the requested family without resolving installed font files.
    pub fn name(&self) -> &str {
        &self.0
    }
}
