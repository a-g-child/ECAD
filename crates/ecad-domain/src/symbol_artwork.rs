//! Definition-local artwork and pin presentation; geometry never creates electrical connectivity.
use crate::*;
/// Upright literal artwork text using the shared paragraph/font attributes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolText {
    /// Exact local anchor in micrometres.
    pub anchor: DrawingPoint,
    /// Literal multiline content, never project-variable interpolation.
    pub content: String,
    /// Portable font family.
    pub font: String,
    /// Positive text height in micrometres.
    pub height: u32,
    /// RGB foreground.
    pub colour: [u8; 3],
    /// Shared sparse font/paragraph attributes.
    pub format: TextFormat,
}
/// Saved shape intent, independent of renderer tessellation and editor widgets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SymbolArtworkShape {
    /// Ordered local vertices, including lines and closed rectangles.
    Path(Vec<DrawingPoint>),
    /// Axis-aligned ellipse between opposite local corners.
    Ellipse {
        /// First corner in micrometres.
        a: DrawingPoint,
        /// Opposite corner in micrometres.
        b: DrawingPoint,
    },
    /// Upright literal text.
    Text(SymbolText),
}
impl SymbolArtworkShape {
    /// Construct equal ellipse bounds from a centre and rim, rounding the radius to micrometres.
    /// # Errors
    /// Rejects coincident points and coordinates outside the drawing range.
    pub fn circle(centre: DrawingPoint, rim: DrawingPoint) -> Result<Self, ModelError> {
        let bounds = DrawingRectangle::from_radius_point(centre, rim)?;
        let [a, b] = bounds.corners();
        Ok(Self::Ellipse { a, b })
    }
}
/// Stable definition-local artwork identity; changes of order or geometry retain the identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolArtwork {
    /// Circular corner radii in micrometres, in outline vertex order (templates start at top left clockwise).
    pub corner_radii: [u32; 4],
    /// Local identity, distinct from pins and project objects.
    pub id: SymbolArtworkId,
    /// Optional local stroke pattern; absence follows representation appearance.
    pub line_pattern: Option<LinePattern>,
    /// Complete retained shape intent.
    pub shape: SymbolArtworkShape,
}
impl SymbolArtwork {
    /// Validate shape content without IO or a renderer.
    /// # Errors
    /// Rejects invalid paths, collapsed ellipses and invalid text content/appearance.
    pub fn validate(&self) -> Result<(), ModelError> {
        if self.corner_radii != [0; 4]
            && !matches!(&self.shape, SymbolArtworkShape::Path(points) if DrawingRectangle::fits_corner_radii(points,self.corner_radii))
        {
            return Err(SymbolError::InvalidArtwork.into());
        }
        if matches!(self.shape, SymbolArtworkShape::Text(_)) && self.line_pattern.is_some() {
            return Err(SymbolError::InvalidArtwork.into());
        }
        match &self.shape {
            SymbolArtworkShape::Path(points) => validate_graphic_path(points)?,
            SymbolArtworkShape::Ellipse { a, b } if a.x == b.x || a.y == b.y => {
                return Err(SymbolError::InvalidArtwork.into());
            }
            SymbolArtworkShape::Text(t)
                if t.content.trim().is_empty() || t.font.trim().is_empty() || t.height == 0 =>
            {
                return Err(SymbolError::InvalidArtwork.into());
            }
            _ => {}
        }
        Ok(())
    }
    /// Origin used for numeric arrangement; path origin is its first vertex, not painted bounds.
    pub fn origin(&self) -> DrawingPoint {
        match &self.shape {
            SymbolArtworkShape::Path(points) => points.first().copied().unwrap_or_default(),
            SymbolArtworkShape::Ellipse { a, .. } => *a,
            SymbolArtworkShape::Text(t) => t.anchor,
        }
    }
    /// Exact control points for checked translation and project placement validation.
    pub fn points(&self) -> Vec<DrawingPoint> {
        match &self.shape {
            SymbolArtworkShape::Path(p) => p.clone(),
            SymbolArtworkShape::Ellipse { a, b } => vec![*a, *b],
            SymbolArtworkShape::Text(t) => vec![t.anchor],
        }
    }
    /// Apply an exact point operation to every vertex/anchor; text glyphs remain upright.
    /// # Errors
    /// Propagates checked coordinate failures without modifying this object.
    pub fn map_points(
        &self,
        mut map: impl FnMut(DrawingPoint) -> Result<DrawingPoint, DrawingError>,
    ) -> Result<Self, ModelError> {
        let shape = match &self.shape {
            SymbolArtworkShape::Path(p) => {
                SymbolArtworkShape::Path(p.iter().copied().map(&mut map).collect::<Result<_, _>>()?)
            }
            SymbolArtworkShape::Ellipse { a, b } => SymbolArtworkShape::Ellipse {
                a: map(*a)?,
                b: map(*b)?,
            },
            SymbolArtworkShape::Text(t) => {
                let mut t = t.clone();
                t.anchor = map(t.anchor)?;
                SymbolArtworkShape::Text(t)
            }
        };
        Ok(Self {
            corner_radii: self.corner_radii,
            id: self.id,
            line_pattern: self.line_pattern,
            shape,
        })
    }
}
/// Direction from the terminal point into the symbol's local graphical lead.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PinFacing {
    /// Positive local x.
    #[default]
    Right,
    /// Positive local y.
    Down,
    /// Negative local x.
    Left,
    /// Negative local y.
    Up,
}
impl PinFacing {
    /// Stable storage/transport spelling.
    pub fn key(self) -> &'static str {
        match self {
            Self::Right => "right",
            Self::Down => "down",
            Self::Left => "left",
            Self::Up => "up",
        }
    }
    /// Parse a storage/transport spelling.
    /// # Errors
    /// Rejects unknown directions.
    pub fn parse(value: &str) -> Result<Self, ModelError> {
        match value {
            "right" => Ok(Self::Right),
            "down" => Ok(Self::Down),
            "left" => Ok(Self::Left),
            "up" => Ok(Self::Up),
            _ => Err(SymbolError::InvalidArtwork.into()),
        }
    }
    /// Unit local direction vector.
    pub fn vector(self) -> DrawingPoint {
        match self {
            Self::Right => DrawingPoint { x: 1, y: 0 },
            Self::Down => DrawingPoint { x: 0, y: 1 },
            Self::Left => DrawingPoint { x: -1, y: 0 },
            Self::Up => DrawingPoint { x: 0, y: -1 },
        }
    }
    /// Rotate/reflect the facing along with its pin, independently of the chosen pivot.
    /// # Errors
    /// Reports checked transform failures.
    pub fn transformed(self, transform: DrawingTransform) -> Result<Self, ModelError> {
        let transform = match transform {
            DrawingTransform::Rotate { turn, .. } => DrawingTransform::Rotate {
                pivot: DrawingPoint::default(),
                turn,
            },
            DrawingTransform::Mirror { axis, .. } => DrawingTransform::Mirror {
                pivot: DrawingPoint::default(),
                axis,
            },
        };
        let v = transform.point(self.vector())?;
        Ok(match (v.x, v.y) {
            (1, 0) => Self::Right,
            (0, 1) => Self::Down,
            (-1, 0) => Self::Left,
            _ => Self::Up,
        })
    }
}
/// Connection marker geometry; the electrical connection remains at the marker centre.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PinMarker {
    /// Circular legacy connection point.
    #[default]
    Circle,
    /// Square connection point.
    Square,
    /// Triangle pointing along the pin facing direction.
    Triangle,
    /// Rounded capsule aligned with the pin facing direction.
    Pill,
}
impl PinMarker {
    /// Stable storage/transport key.
    pub fn key(self) -> &'static str {
        match self {
            Self::Circle => "circle",
            Self::Square => "square",
            Self::Triangle => "triangle",
            Self::Pill => "pill",
        }
    }
    /// Parse an explicit marker key.
    /// # Errors
    /// Rejects unknown shapes rather than silently substituting a circle.
    pub fn parse(value: &str) -> Result<Self, ModelError> {
        match value {
            "circle" => Ok(Self::Circle),
            "square" => Ok(Self::Square),
            "triangle" => Ok(Self::Triangle),
            "pill" => Ok(Self::Pill),
            _ => Err(SymbolError::InvalidArtwork.into()),
        }
    }
}
/// Definition-owned graphical presentation, independent of terminal identity and connectivity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SymbolPinPresentation {
    /// Lead direction from the connection point into the symbol.
    pub facing: PinFacing,
    /// Nonnegative lead length in micrometres.
    pub lead_length: u32,
    /// Centred marker shape.
    pub marker: PinMarker,
    /// Identifier text anchor offset from the connection point, in micrometres.
    pub label_offset: DrawingPoint,
}
impl Default for SymbolPinPresentation {
    fn default() -> Self {
        Self {
            facing: PinFacing::default(),
            lead_length: 0,
            marker: PinMarker::Circle,
            label_offset: DrawingPoint { x: 0, y: 6000 },
        }
    }
}
impl SymbolPinPresentation {
    /// Resolve the graphical lead end; the terminal point itself never moves.
    /// # Errors
    /// Rejects coordinate overflow.
    pub fn end(self, position: DrawingPoint) -> Result<DrawingPoint, DrawingError> {
        let v = self.facing.vector();
        position.translated(DrawingPoint {
            x: v.x * i64::from(self.lead_length),
            y: v.y * i64::from(self.lead_length),
        })
    }
    /// Resolve the identifier anchor without changing its connector.
    /// # Errors
    /// Rejects coordinate overflow.
    pub fn label_position(self, position: DrawingPoint) -> Result<DrawingPoint, DrawingError> {
        position.translated(self.label_offset)
    }
    /// Whether richer marker/identifier fields need the extended persistence contract.
    pub fn has_graphics(self) -> bool {
        self.marker != PinMarker::Circle || self.label_offset != Self::default().label_offset
    }
}

/// Captured definition-local identity, unrelated to a project's drawing selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SymbolElement {
    /// One local connection pin.
    Pin(SymbolPinId),
    /// One retained artwork object.
    Artwork(SymbolArtworkId),
}
impl SymbolPinPresentation {
    /// Transform lead direction with its pin while preserving length.
    /// # Errors
    /// Propagates checked transform errors.
    pub fn with_transform(self, transform: DrawingTransform) -> Result<Self, ModelError> {
        let vector_transform = match transform {
            DrawingTransform::Rotate { turn, .. } => DrawingTransform::Rotate {
                pivot: DrawingPoint::default(),
                turn,
            },
            DrawingTransform::Mirror { axis, .. } => DrawingTransform::Mirror {
                pivot: DrawingPoint::default(),
                axis,
            },
        };
        Ok(Self {
            facing: self.facing.transformed(transform)?,
            label_offset: vector_transform.point(self.label_offset)?,
            ..self
        })
    }
}

#[cfg(test)]
mod circle_tests {
    use super::*;

    #[test]
    fn circle_rounds_diagonal_radius_and_rejects_invalid_bounds() {
        let origin = DrawingPoint::default();
        let point = |x, y| DrawingPoint { x, y };
        assert_eq!(
            SymbolArtworkShape::circle(origin, point(-2, 2)).unwrap(),
            SymbolArtworkShape::Ellipse {
                a: point(-3, -3),
                b: point(3, 3),
            }
        );
        assert!(SymbolArtworkShape::circle(origin, origin).is_err());
        assert!(SymbolArtworkShape::circle(point(i64::MAX, 0), point(i64::MAX, 1)).is_err());
        assert!(
            SymbolArtworkShape::circle(point(i64::MIN, i64::MIN), point(i64::MAX, i64::MAX))
                .is_err()
        );
    }
}
