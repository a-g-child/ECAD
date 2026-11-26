//! Reviewed Pinout Generator document-v1 geometry import. Never imports electrical assignments.
use crate::ProjectFileError;
use ecad_domain::*;
use serde::Deserialize;
use std::collections::BTreeSet;
/// Legacy text/colour retained for explicit human review, never interpreted as wiring or physical colour.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegacyContactAssignment {
    /// Imported profile-local stable contact identity.
    pub contact: ContactId,
    /// Legacy signal/assignment text.
    pub label: String,
    /// Legacy display colour, not a conductor property.
    pub colour: String,
}
/// Complete import candidate. Bundling it requires a separate application command.
#[derive(Clone, Debug, PartialEq)]
pub struct LegacyConnectorImport {
    /// Validated immutable geometry, with explicitly supplied destination reference.
    pub profile: ConnectorProfile,
    /// Every legacy contact's assignment fields, including empty labels.
    pub assignments: Vec<LegacyContactAssignment>,
    /// Legacy presentation options retained for review, not installed as an ECAD template.
    pub presentation: Option<serde_json::Value>,
    /// Explicit conversion/accuracy/assignment caveats that a review must display.
    pub diagnostics: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    document_version: u32,
    name: String,
    source: String,
    view: String,
    gender: String,
    items: Vec<Item>,
    next_id: u32,
    next_contact: u32,
    #[serde(default)]
    label_options: Option<serde_json::Value>,
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Item {
    Pin {
        id: u32,
        x: f64,
        y: f64,
        angle: f64,
        number: String,
        radius: f64,
        label: String,
        color: String,
    },
    Socket {
        id: u32,
        x: f64,
        y: f64,
        angle: f64,
        number: String,
        radius: f64,
        label: String,
        color: String,
    },
    Circle {
        id: u32,
        x: f64,
        y: f64,
        angle: f64,
        width: f64,
        height: f64,
    },
    Ellipse {
        id: u32,
        x: f64,
        y: f64,
        angle: f64,
        width: f64,
        height: f64,
    },
    Rect {
        id: u32,
        x: f64,
        y: f64,
        angle: f64,
        width: f64,
        height: f64,
    },
    Key {
        id: u32,
        x: f64,
        y: f64,
        angle: f64,
        width: f64,
        height: f64,
    },
    Path {
        id: u32,
        x: f64,
        y: f64,
        angle: f64,
        points: Vec<[f64; 2]>,
    },
}
fn invalid(s: &str) -> ProjectFileError {
    ModelError::from(ConnectionLabelError::Invalid(s.into())).into()
}
/// Convert supported document-v1 schematic geometry without changing a project.
/// The caller chooses explicit micrometres per source unit (1–1000). Contact identity derives
/// from the legacy item ID scoped by the supplied new profile reference. Front/rear remain
/// unverified source views; no opposite-face geometry, terminal map or connectivity is inferred.
/// Curves become 64-segment schematic paths, reported explicitly. Coordinates round to nearest
/// micrometre, ties away from zero, with a conversion diagnostic. Unknown fields/kinds, dots,
/// unsupported versions/angles and out-of-bounds data reject rather than disappearing.
/// # Errors
/// Rejects malformed/unsupported source data or invalid resulting immutable profile geometry.
pub fn import_connector_document(
    text: &str,
    reference: ConnectorProfileRef,
    micrometres_per_unit: u32,
) -> Result<LegacyConnectorImport, ProjectFileError> {
    if text.len() > 2_000_000 {
        return Err(invalid("Legacy document exceeds 2 MB import bound"));
    }
    let source: Source = serde_json::from_str(text)?;
    if source.document_version != 1 {
        return Err(invalid(
            "Only Pinout Generator document_version 1 is supported",
        ));
    }
    if !(1..=1000).contains(&micrometres_per_unit)
        || source.name.len() > 120
        || source.source.len() > 2000
        || source.items.len() > 220
        || !(1..=10000).contains(&source.next_contact)
    {
        return Err(invalid(
            "Legacy document metadata, unit conversion or item bounds are invalid",
        ));
    }
    let face = match source.view.as_str() {
        "front" => ConnectorFace::Front,
        "rear" => ConnectorFace::Rear,
        _ => return Err(invalid("Legacy view must be front or rear")),
    };
    if !matches!(source.gender.as_str(), "male" | "female") {
        return Err(invalid("Legacy gender must be male or female"));
    }
    let mut content = ConnectorProfileContent {
        reference,
        name: source.name,
        source: format!(
            "{} · Pinout Generator document v1 · {} · {} µm/source unit · schematic, unverified",
            source.source, source.gender, micrometres_per_unit
        ),
        reference_face: face,
        contacts: vec![],
        outlines: vec![],
        opposite: None,
    };
    let mut assignments = vec![];
    let mut diagnostics=vec!["Legacy front/rear is unverified; alternate faces require explicit geometry".into(),"Legacy assignment text, display colours and presentation options are review data only; no electrical terminals or assignments are imported".into()];
    let rounded = std::cell::Cell::new(false);
    let length = |v: f64| -> Result<i64, ProjectFileError> {
        let n = v * f64::from(micrometres_per_unit);
        if !n.is_finite() || n.abs() > 1_000_000.0 {
            return Err(invalid("Converted schematic geometry exceeds ±1000000 µm"));
        }
        rounded.set(rounded.get() || n.fract() != 0.0);
        Ok(n.round() as i64)
    };
    let mut ids = BTreeSet::new();
    let mut curves = false;
    for item in source.items {
        let (id, x, y, angle) = match &item {
            Item::Pin {
                id, x, y, angle, ..
            }
            | Item::Socket {
                id, x, y, angle, ..
            }
            | Item::Circle {
                id, x, y, angle, ..
            }
            | Item::Ellipse {
                id, x, y, angle, ..
            }
            | Item::Rect {
                id, x, y, angle, ..
            }
            | Item::Key {
                id, x, y, angle, ..
            }
            | Item::Path {
                id, x, y, angle, ..
            } => (*id, *x, *y, *angle),
        };
        if !(1..=1_000_000).contains(&id)
            || !ids.insert(id)
            || ![x, y, angle].iter().all(|v| v.is_finite())
            || x.abs() > 1000.0
            || y.abs() > 1000.0
            || angle % 90.0 != 0.0
        {
            return Err(invalid(
                "Legacy items require unique IDs, bounded positions and explicit right-angle rotations",
            ));
        }
        let transform = |[a, b]: [f64; 2]| -> Result<DrawingPoint, ProjectFileError> {
            if !a.is_finite() || !b.is_finite() || a.abs() > 1000.0 || b.abs() > 1000.0 {
                return Err(invalid("Legacy local geometry exceeds ±1000 units"));
            }
            let (a, b) = match angle.rem_euclid(360.0) as u16 {
                0 => (a, b),
                90 => (-b, a),
                180 => (-a, -b),
                _ => (b, -a),
            };
            Ok(DrawingPoint {
                x: length(x + a)?,
                y: length(y + b)?,
            })
        };
        let kind = if matches!(&item, Item::Pin { .. }) {
            ContactKind::Pin
        } else {
            ContactKind::Socket
        };
        let circle = matches!(&item, Item::Circle { .. });
        match item {
            Item::Pin {
                number,
                radius,
                label,
                color,
                ..
            }
            | Item::Socket {
                number,
                radius,
                label,
                color,
                ..
            } => {
                if !radius.is_finite() || !(1.0..=100.0).contains(&radius) || !valid_colour(&color)
                {
                    return Err(invalid("Invalid legacy contact radius or display colour"));
                }
                let contact = ContactId::new(u128::from(id))?;
                assignments.push(LegacyContactAssignment {
                    contact,
                    label,
                    colour: color,
                });
                content.contacts.push(ConnectorContact {
                    id: contact,
                    identifier: number,
                    position: transform([0.0, 0.0])?,
                    radius: DrawingLength::new(
                        u32::try_from(length(radius)?)
                            .map_err(|_| invalid("Invalid contact radius conversion"))?,
                    )?,
                    kind,
                });
            }
            Item::Circle { width, height, .. } | Item::Ellipse { width, height, .. } => {
                if circle && width != height {
                    return Err(invalid("Legacy circles require matching dimensions"));
                }
                dimensions(width, height, 20.0, 2000.0)?;
                let mut path = Vec::with_capacity(65);
                for n in 0..64 {
                    let angle = f64::from(n) * std::f64::consts::TAU / 64.0;
                    path.push(transform([
                        width * angle.cos() / 2.0,
                        height * angle.sin() / 2.0,
                    ])?);
                }
                path.push(path[0]);
                content.outlines.push(path);
                curves = true;
            }
            Item::Rect { width, height, .. } | Item::Key { width, height, .. } => {
                dimensions(width, height, 1.0, 2000.0)?;
                content.outlines.push(
                    [
                        [-width / 2.0, -height / 2.0],
                        [width / 2.0, -height / 2.0],
                        [width / 2.0, height / 2.0],
                        [-width / 2.0, height / 2.0],
                        [-width / 2.0, -height / 2.0],
                    ]
                    .into_iter()
                    .map(transform)
                    .collect::<Result<_, _>>()?,
                );
            }
            Item::Path { points, .. } => {
                if !(2..=2000).contains(&points.len()) {
                    return Err(invalid("Legacy paths require 2–2000 points"));
                }
                content.outlines.push(
                    points
                        .into_iter()
                        .map(transform)
                        .collect::<Result<_, _>>()?,
                );
            }
        }
    }
    if source.next_id > 1_000_001 || source.next_id <= ids.last().copied().unwrap_or(0) {
        return Err(invalid("Legacy next_id does not exceed existing item IDs"));
    }
    if curves {
        diagnostics.push("Curved outlines were approximated by 64-segment schematic paths; no dimensional/manufacturing accuracy is asserted".into());
    }
    if rounded.get() {
        diagnostics.push(
            "Converted coordinates were rounded to nearest integer µm, ties away from zero".into(),
        );
    }
    Ok(LegacyConnectorImport {
        profile: ConnectorProfile::new(content)?,
        assignments,
        presentation: source.label_options,
        diagnostics,
    })
}
fn dimensions(w: f64, h: f64, min: f64, max: f64) -> Result<(), ProjectFileError> {
    if !w.is_finite() || !h.is_finite() || !(min..=max).contains(&w) || !(min..=max).contains(&h) {
        return Err(invalid("Legacy shape dimensions exceed supported bounds"));
    }
    Ok(())
}
fn valid_colour(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|c| c.is_ascii_hexdigit())
}
