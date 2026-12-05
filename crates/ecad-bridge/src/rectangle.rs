//! Retain the identity and appearance of a closed rectangular artwork path during resize.
use crate::dto::BridgeError;
use ecad_app::{Command, DrawingCommand};
use ecad_domain::{DrawingPoint, DrawingRectangle, ObjectRef, Project};

pub(crate) fn edit_path(
    project: &Project,
    targets: &[ObjectRef],
    data: Option<String>,
    rectangular: bool,
    radii: Option<Option<String>>,
) -> Result<Vec<Command>, BridgeError> {
    let invalid = || {
        BridgeError::new(
            "rectangle",
            if rectangular {
                "Enter a rectangle with positive width and height"
            } else {
                "Enter valid coordinates for the selected graphical path"
            },
        )
    };
    let [ObjectRef::Polyline(id)] = targets else {
        return Err(invalid());
    };
    let line = project
        .drawing()
        .polyline(*id)
        .filter(|line| !rectangular || DrawingRectangle::from_outline(&line.points).is_some())
        .ok_or_else(invalid)?;
    let values: Vec<[String; 2]> =
        serde_json::from_str(&data.ok_or_else(invalid)?).map_err(|_| invalid())?;
    let points = values
        .into_iter()
        .map(|[x, y]| {
            Ok(DrawingPoint {
                x: x.parse().map_err(|_| invalid())?,
                y: y.parse().map_err(|_| invalid())?,
            })
        })
        .collect::<Result<Vec<_>, BridgeError>>()?;
    if line.arc && !ecad_domain::DrawingPolyline::valid_arc(&points) {
        return Err(BridgeError::new(
            "arc",
            "The endpoints and radius point must be distinct and must not lie on one straight line.",
        ));
    }
    if rectangular && DrawingRectangle::from_outline(&points).is_none() {
        return Err(invalid());
    }
    let corner_radii = match radii {
        Some(value) => {
            parse_radii(serde_json::from_str(&value.ok_or_else(invalid)?).map_err(|_| invalid())?)?
        }
        None => line.corner_radii,
    };
    if corner_radii != [0; 4] && !DrawingRectangle::fits_corner_radii(&points, corner_radii) {
        return Err(BridgeError::new(
            "rectangle",
            "The selected corner radii must fit along each rectangle side",
        ));
    }
    if points == line.points && corner_radii == line.corner_radii {
        return Ok(Vec::new());
    }
    let mut replacement = line.clone();
    replacement.points = points;
    replacement.corner_radii = corner_radii;
    Ok(vec![Command::Drawing(DrawingCommand::ReplacePolyline(
        replacement,
    ))])
}

pub(crate) fn radii_row(values: [u32; 4]) -> Option<[String; 4]> {
    (values != [0; 4]).then(|| values.map(|v| v.to_string()))
}
pub(crate) fn parse_radii(values: Option<[String; 4]>) -> Result<[u32; 4], BridgeError> {
    let mut result = [0; 4];
    if let Some(values) = values {
        for (i, value) in values.iter().enumerate() {
            result[i] = value.parse().map_err(|_| {
                BridgeError::new(
                    "rectangle",
                    "Enter a nonnegative corner radius in drawing units",
                )
            })?;
        }
    }
    Ok(result)
}

/// Recover three controls from the evenly spaced, rounded samples of an older line fillet.
/// The inspector offers this as an explicit edit because old files carry no fillet flag.
pub(crate) fn sampled_fillet(path: &ecad_domain::DrawingPolyline) -> Option<[DrawingPoint; 3]> {
    let pts = &path.points;
    if path.arc || path.ellipse || !(4..=37).contains(&pts.len()) {
        return None;
    }
    let steps = pts.len() - 1;
    let controls = [pts[0], pts[steps / 2], pts[steps]];
    if !ecad_domain::DrawingPolyline::valid_arc(&controls) {
        return None;
    }
    let relative = |p: DrawingPoint| {
        (
            (i128::from(p.x) - i128::from(pts[0].x)) as f64,
            (i128::from(p.y) - i128::from(pts[0].y)) as f64,
        )
    };
    let (bx, by) = relative(controls[1]);
    let (ex, ey) = relative(controls[2]);
    let det = 2.0 * (bx * ey - by * ex);
    let m = bx * bx + by * by;
    let n = ex * ex + ey * ey;
    let cx = (m * ey - n * by) / det;
    let cy = (bx * n - ex * m) / det;
    let sweep = (cy * ex - cx * ey).atan2(cx * (cx - ex) + cy * (cy - ey));
    if !sweep.is_finite() || sweep.abs().to_degrees() > 5.1 * steps as f64 {
        return None;
    }
    pts.iter()
        .enumerate()
        .all(|(i, p)| {
            let (sin, cos) = (sweep * i as f64 / steps as f64).sin_cos();
            let (x, y) = relative(*p);
            (cx * (1.0 - cos) + cy * sin - x).hypot(cy * (1.0 - cos) - cx * sin - y) <= 2.5
        })
        .then_some(controls)
}
