//! Retain the identity and appearance of a closed rectangular artwork path during resize.
use crate::dto::BridgeError;
use ecad_app::{Command, DrawingCommand};
use ecad_domain::{DrawingPoint, DrawingRectangle, ObjectRef, Project};

pub(crate) fn edit_path(
    project: &Project,
    targets: &[ObjectRef],
    data: Option<String>,
    rectangular: bool,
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
    if rectangular && DrawingRectangle::from_outline(&points).is_none() {
        return Err(invalid());
    }
    if points == line.points {
        return Ok(Vec::new());
    }
    let mut replacement = line.clone();
    replacement.points = points;
    Ok(vec![Command::Drawing(DrawingCommand::ReplacePolyline(
        replacement,
    ))])
}
