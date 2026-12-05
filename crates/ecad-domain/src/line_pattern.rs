//! Portable stroke patterns; lengths are renderer-resolved multiples of stroke width.
/// Saved pattern intent shared by drawing, symbol and template outlines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LinePattern {
    /// Continuous stroke.
    #[default]
    Solid,
    /// Repeating long strokes and gaps.
    Dashed,
    /// Repeating short strokes and gaps.
    Dotted,
    /// Alternating long and short strokes.
    DashDot,
}
impl LinePattern {
    /// Stable storage and bridge spelling.
    pub fn key(self) -> &'static str {
        match self {
            Self::Solid => "solid",
            Self::Dashed => "dashed",
            Self::Dotted => "dotted",
            Self::DashDot => "dash_dot",
        }
    }
}
impl std::str::FromStr for LinePattern {
    type Err = crate::DrawingError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "solid" => Ok(Self::Solid),
            "dashed" => Ok(Self::Dashed),
            "dotted" => Ok(Self::Dotted),
            "dash_dot" => Ok(Self::DashDot),
            _ => Err(crate::DrawingError::LinePattern),
        }
    }
}
