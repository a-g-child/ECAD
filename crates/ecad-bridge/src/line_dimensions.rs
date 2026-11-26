//! Transient length and bearing locks applied to a resolved graphical line preview.
use crate::{dto::BridgeError, grid_edit};
use ecad_domain::DrawingPoint;
use serde_json::Value;

pub(crate) struct LineDimensions {
    length: Option<f64>,
    degrees: Option<f64>,
}

fn error(message: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("line_dimensions", message)
}

impl LineDimensions {
    pub(crate) fn take(edit: &mut Value) -> Result<Option<Self>, BridgeError> {
        let Some(raw) = edit
            .as_object_mut()
            .and_then(|v| v.remove("line_dimensions"))
        else {
            return Ok(None);
        };
        let [length, angle]: [Option<String>; 2] = serde_json::from_value(raw).map_err(error)?;
        let length = length
            .map(|v| v.parse::<u64>())
            .transpose()
            .map_err(error)?;
        if length.is_some_and(|v| v == 0 || v >= 1 << 53) {
            return Err(error("Enter a positive length within range."));
        }
        let degrees = angle.map(|v| v.parse::<f64>()).transpose().map_err(error)?;
        if degrees.is_some_and(|a| !a.is_finite()) {
            return Err(error("Enter a finite angle."));
        }
        if length.is_none() && degrees.is_none() {
            return Ok(None);
        }
        Ok(Some(Self {
            length: length.map(|n| n as f64),
            degrees,
        }))
    }
    pub(crate) fn endpoint(
        &self,
        start: DrawingPoint,
        pointer: DrawingPoint,
    ) -> Result<DrawingPoint, BridgeError> {
        let dx = (i128::from(pointer.x) - i128::from(start.x)) as f64;
        let dy = (i128::from(pointer.y) - i128::from(start.y)) as f64;
        let distance = dx.hypot(dy);
        let length = self.length.unwrap_or(distance);
        let (cos, sin) = match self.degrees.map(|a| a.rem_euclid(360.0)) {
            Some(0.0) => (1.0, 0.0),
            Some(90.0) => (0.0, 1.0),
            Some(180.0) => (-1.0, 0.0),
            Some(270.0) => (0.0, -1.0),
            Some(degrees) => {
                let (sin, cos) = degrees.to_radians().sin_cos();
                (cos, sin)
            }
            None if distance > 0.0 => (dx / distance, -dy / distance),
            None => (1.0, 0.0),
        };
        let coordinate = |origin: i64, delta: f64| {
            i64::try_from(i128::from(origin) + delta.round() as i128).map_err(error)
        };
        Ok(DrawingPoint {
            x: coordinate(start.x, length * cos)?,
            y: coordinate(start.y, -length * sin)?,
        })
    }
    pub(crate) fn apply(&self, edit: &mut Value) -> Result<(), BridgeError> {
        let end = self.endpoint(
            grid_edit::point(&edit["start"])?,
            grid_edit::point(&edit["end"])?,
        )?;
        edit["end"] = grid_edit::value(end);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn partial_locks_preserve_the_free_polar_dimension() {
        let start = DrawingPoint { x: 1000, y: -2000 };
        let pointer = DrawingPoint { x: 4000, y: 2000 };
        for (locks, expected) in [
            (json!(["10000", null]), (7000, 6000)),
            (json!([null, "90"]), (1000, -7000)),
            (json!(["100", "-90"]), (1000, -1900)),
            (
                json!(["9000000000000000", "180"]),
                (-8999999999999000, -2000),
            ),
        ] {
            let lock = LineDimensions::take(&mut json!({"line_dimensions": locks}))
                .unwrap()
                .unwrap();
            let end = lock.endpoint(start, pointer).unwrap();
            assert_eq!((end.x, end.y), expected);
        }
    }
}
