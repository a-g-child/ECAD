//! Stable caption ownership, independent of physical identity and literal annotations.
use crate::*;
/// The representation whose live caption has an independently editable offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ObjectLabelOwner {
    /// A symbol's live designation.
    Symbol(SymbolRepresentationId),
    /// A placed terminal's live caption.
    Anchor(AnchorId),
    /// One drawing view's cable designation.
    Cable {
        /// View containing this cable depiction.
        view: ViewId,
        /// Actual cable identity.
        cable: CableId,
    },
}
impl ObjectLabelOwner {
    /// Existing drawing owner; the label is never a new electrical object.
    pub fn target(self) -> ObjectRef {
        match self {
            Self::Symbol(id) => ObjectRef::Symbol(id),
            Self::Anchor(id) => ObjectRef::Anchor(id),
            Self::Cable { cable, .. } => ObjectRef::Cable(cable),
        }
    }
}
impl std::fmt::Display for ObjectLabelOwner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Symbol(id) => write!(f, "symbol:{id}"),
            Self::Anchor(id) => write!(f, "anchor:{id}"),
            Self::Cable { view, cable } => write!(f, "cable:{view}:{cable}"),
        }
    }
}
impl std::str::FromStr for ObjectLabelOwner {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<_> = s.split(':').collect();
        match parts.as_slice() {
            ["symbol", id] => id.parse().map(Self::Symbol).map_err(|e| format!("{e}")),
            ["anchor", id] => id.parse().map(Self::Anchor).map_err(|e| format!("{e}")),
            ["cable", view, cable] => Ok(Self::Cable {
                view: view.parse().map_err(|e| format!("{e}"))?,
                cable: cable.parse().map_err(|e| format!("{e}"))?,
            }),
            _ => Err("Choose a symbol, terminal or cable label".into()),
        }
    }
}

pub(crate) fn cable_anchor(ends: [DrawingPoint; 2]) -> Result<DrawingPoint, DrawingError> {
    let mid = |a: i64, b: i64| {
        i64::try_from((i128::from(a) + i128::from(b)).div_euclid(2))
            .map_err(|_| DrawingError::CoordinateOverflow)
    };
    Ok(DrawingPoint {
        x: mid(ends[0].x, ends[1].x)?,
        y: mid(ends[0].y, ends[1].y)?
            .checked_sub(2000)
            .ok_or(DrawingError::CoordinateOverflow)?,
    })
}
