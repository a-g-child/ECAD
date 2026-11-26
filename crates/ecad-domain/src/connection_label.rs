//! Additional live device representations, with exact presentation intent and no electrical edits.
use crate::*;
use std::collections::BTreeMap;
/// Built-in independent composition v1; not a manufacturer footprint or issued output template.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionLabelComposition {
    /// Connector face only.
    Face,
    /// Complete live contact/connection table only.
    Table,
    /// Face and complete live contact/connection table.
    Combined,
}
/// A requested explicitly supported face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionLabelFace {
    /// Profile reference face.
    Reference,
    /// Only the profile's supplied alternate face.
    Opposite,
}
/// Sheet-owned representation of an existing device; never an additional component.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionLabel {
    /// Stable project drawing identity.
    pub id: ConnectionLabelId,
    /// Schematic sheet containing this representation.
    pub sheet: SheetId,
    /// Actual device occurrence.
    pub device: DeviceId,
    /// Exact project-bundled profile body.
    pub profile: ConnectorProfileRef,
    /// Total contact map: None is explicitly unmapped, not a dangling reference.
    pub mapping: BTreeMap<ContactId, Option<TerminalId>>,
    /// Exact origin in the sheet's source-view micrometres.
    pub origin: DrawingPoint,
    /// Explicit reference/opposite-face choice.
    pub face: ConnectionLabelFace,
    /// Clockwise quarter turns of face artwork/positions; text remains upright.
    pub quarter_turns: u8,
    /// Positive integer percentage (10–1000); derived positions round to nearest µm, ties away from zero.
    pub scale_percent: u16,
    /// Independent built-in face/table composition.
    pub composition: ConnectionLabelComposition,
    /// Drawing-only stroke style/overrides.
    pub appearance: Appearance,
    /// Drawing-only text style/overrides, separate from electrical values.
    pub text_appearance: Appearance,
}
/// Invalid profile, mapping, placement or attempted immutable-body replacement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConnectionLabelError {
    /// A structured geometry/presentation/mapping rule was violated.
    Invalid(String),
    /// The exact referenced profile is absent.
    MissingProfile(ConnectorProfileRef),
    /// An immutable reference already has a different body.
    ProfileConflict(ConnectorProfileRef),
    /// A profile still has placed uses.
    ProfileInUse(ConnectorProfileRef),
    /// The addressed representation does not exist.
    MissingLabel(ConnectionLabelId),
}
impl std::fmt::Display for ConnectionLabelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(s) => f.write_str(s),
            Self::MissingProfile(r) => write!(f, "Connector profile {r:?} is missing"),
            Self::ProfileConflict(r) => write!(
                f,
                "Connector profile {r:?} is immutable; create a new reference"
            ),
            Self::ProfileInUse(r) => write!(f, "Connector profile {r:?} still has placed labels"),
            Self::MissingLabel(id) => write!(f, "Connection label {id} is missing"),
        }
    }
}
impl std::error::Error for ConnectionLabelError {}
/// Transform schematic face geometry with checked integer scale/rotation/translation.
/// # Errors
/// Overflow rejects; the immutable profile and terminal bindings never change.
pub fn connection_label_point(
    label: &ConnectionLabel,
    p: DrawingPoint,
) -> Result<DrawingPoint, ModelError> {
    if !(10..=1000).contains(&label.scale_percent) {
        return Err(ConnectionLabelError::Invalid("Use 10–1000 percent scale".into()).into());
    }
    let round = |v: i64| {
        let n = i128::from(v) * i128::from(label.scale_percent);
        (n + n.signum() * 50) / 100
    };
    let (x, y) = (round(p.x), round(p.y));
    let (x, y) = match label.quarter_turns {
        0 => (x, y),
        1 => (-y, x),
        2 => (-x, -y),
        3 => (y, -x),
        _ => return Err(ConnectionLabelError::Invalid("Choose 0–3 quarter turns".into()).into()),
    };
    let convert = |n: i128| {
        i64::try_from(n).map_err(|_| {
            ModelError::from(ConnectionLabelError::Invalid(
                "Connection label geometry overflows micrometre coordinates".into(),
            ))
        })
    };
    Ok(DrawingPoint {
        x: convert(x + i128::from(label.origin.x))?,
        y: convert(y + i128::from(label.origin.y))?,
    })
}
