//! Shared sparse emphasis and typed paragraph anchors for every graphical text carrier.
/// Invalid paragraph attribute supplied at a text adapter boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextFormatError {
    /// Unknown horizontal alignment.
    Horizontal,
    /// Unknown vertical alignment.
    Vertical,
}
impl std::fmt::Display for TextFormatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Horizontal => "Invalid horizontal text alignment",
            Self::Vertical => "Invalid vertical text alignment",
        })
    }
}
impl std::error::Error for TextFormatError {}

/// Optional attributes. Absence inherits; explicit false/default-valued overrides retain intent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextFormat {
    /// Bold intent, including explicitly normal weight.
    pub bold: Option<bool>,
    /// Italic intent, including explicitly upright text.
    pub italic: Option<bool>,
    /// Horizontal paragraph anchor.
    pub horizontal: Option<TextHorizontal>,
    /// Vertical text-block anchor.
    pub vertical: Option<TextVertical>,
}
impl TextFormat {
    /// Resolve each attribute independently over lower-priority values.
    pub fn over(&self, base: &Self) -> Self {
        Self {
            bold: self.bold.or(base.bold),
            italic: self.italic.or(base.italic),
            horizontal: self.horizontal.or(base.horizontal),
            vertical: self.vertical.or(base.vertical),
        }
    }
}
/// Horizontal paragraph anchor, independent of editor widgets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextHorizontal {
    /// Start of the paragraph.
    Left,
    /// Centre of the paragraph.
    Center,
    /// End of the paragraph.
    Right,
}
impl TextHorizontal {
    /// Stable transport/storage spelling.
    pub fn key(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
        }
    }
}
impl std::str::FromStr for TextHorizontal {
    type Err = TextFormatError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "left" => Ok(Self::Left),
            "center" => Ok(Self::Center),
            "right" => Ok(Self::Right),
            _ => Err(TextFormatError::Horizontal),
        }
    }
}
/// Vertical text-block anchor, independent of editor widgets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextVertical {
    /// First line/top of a bounded block.
    Top,
    /// Centre of a block.
    Middle,
    /// Last line/bottom of a bounded block.
    Bottom,
}
impl TextVertical {
    /// Stable transport/storage spelling.
    pub fn key(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Middle => "middle",
            Self::Bottom => "bottom",
        }
    }
}
impl std::str::FromStr for TextVertical {
    type Err = TextFormatError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "top" => Ok(Self::Top),
            "middle" => Ok(Self::Middle),
            "bottom" => Ok(Self::Bottom),
            _ => Err(TextFormatError::Vertical),
        }
    }
}
