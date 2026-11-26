//! Shared pointer-grid intent resolution inside validated preview requests, before strict editor parsing.
use crate::{GridInput, dto::BridgeError};
use ecad_domain::DrawingPoint;
use serde::Deserialize;
use serde_json::{Value, json};
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Field {
    Start,
    End,
    Position,
    Points,
}
impl Field {
    fn key(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
            Self::Position => "position",
            Self::Points => "points",
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Capture {
    grid: GridInput,
    tolerance_um: u32,
    suppressed: bool,
}
#[derive(Deserialize)]
#[serde(untagged)]
enum Translate {
    Path(bool),
    Fields(Vec<Field>),
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Plan {
    field: Field,
    index: Option<usize>,
    capture: Capture,
    translate: Option<Translate>,
}
fn error(message: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("grid", message)
}
pub(crate) fn point(value: &Value) -> Result<DrawingPoint, BridgeError> {
    let p: [String; 2] = serde_json::from_value(value.clone()).map_err(error)?;
    Ok(DrawingPoint {
        x: p[0].parse().map_err(error)?,
        y: p[1].parse().map_err(error)?,
    })
}
pub(crate) fn value(p: DrawingPoint) -> Value {
    json!([p.x.to_string(), p.y.to_string()])
}
fn shifted(point: DrawingPoint, delta: (i128, i128)) -> Result<DrawingPoint, BridgeError> {
    Ok(DrawingPoint {
        x: i64::try_from(i128::from(point.x) + delta.0).map_err(error)?,
        y: i64::try_from(i128::from(point.y) + delta.1).map_err(error)?,
    })
}
/// Numeric edits omit pointer_grid; accepted pointer points retain their own spacing/Alt policies.
/// All changes are local JSON proposals. The editor then validates its complete candidate and owns history.
pub(crate) fn resolve(mut edit: Value) -> Result<Value, BridgeError> {
    let Some(raw) = edit.as_object_mut().and_then(|v| v.remove("pointer_grid")) else {
        return Ok(edit);
    };
    let plan: Vec<Plan> = serde_json::from_value(raw).map_err(error)?;
    if plan.len() > 4096 {
        return Err(error("A pointer preview supports at most 4096 grid points"));
    }
    let original = edit.clone();
    for entry in plan {
        let key = entry.field.key();
        let source = original
            .get(key)
            .ok_or_else(|| error("Grid point field is unavailable"))?;
        let source = if let Some(index) = entry.index {
            source
                .get(index)
                .ok_or_else(|| error("Grid point index is unavailable"))?
        } else {
            source
        };
        let p = point(source)?;
        let snapped = entry.capture.grid.snap_point(
            p,
            entry.capture.tolerance_um,
            entry.capture.suppressed,
        )?;
        let delta = (
            i128::from(snapped.x) - i128::from(p.x),
            i128::from(snapped.y) - i128::from(p.y),
        );
        match entry.translate {
            Some(Translate::Path(true))
                if matches!(entry.field, Field::Points) && entry.index.is_some() =>
            {
                let points = original[key]
                    .as_array()
                    .ok_or_else(|| error("Provide a whole path"))?;
                edit[key] = Value::Array(
                    points
                        .iter()
                        .map(|p| shifted(point(p)?, delta).map(value))
                        .collect::<Result<_, _>>()?,
                );
            }
            Some(Translate::Path(_)) => {
                return Err(error(
                    "Whole-path translation needs an indexed path reference",
                ));
            }
            fields => {
                if let Some(index) = entry.index {
                    let points = edit[key]
                        .as_array_mut()
                        .ok_or_else(|| error("Provide indexed path points"))?;
                    *points
                        .get_mut(index)
                        .ok_or_else(|| error("Grid point index is unavailable"))? = value(snapped);
                } else {
                    edit[key] = value(snapped);
                }
                if let Some(Translate::Fields(fields)) = fields {
                    for field in fields {
                        let key = field.key();
                        edit[key] = value(shifted(point(&original[key])?, delta)?);
                    }
                }
            }
        }
    }
    if let Some(raw) = edit.as_object_mut().and_then(|fields| {
        fields
            .remove("axis_offsets")
            .or_else(|| fields.remove("rectangle_offsets"))
    }) {
        let offsets: [Option<String>; 2] = serde_json::from_value(raw).map_err(error)?;
        let start = point(&edit["start"])?;
        let mut end = point(&edit["end"])?;
        for ((origin, axis), offset) in [(start.x, &mut end.x), (start.y, &mut end.y)]
            .into_iter()
            .zip(offsets)
        {
            if let Some(offset) = offset {
                *axis = origin
                    .checked_add(offset.parse::<i64>().map_err(error)?)
                    .ok_or_else(|| error("Dimension exceeds the coordinate range"))?;
            }
        }
        edit["end"] = value(end);
    }
    Ok(edit)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn capture(suppressed: bool) -> Value {
        json!({"grid":{"enabled":true,"spacing":"2000"},"tolerance_um":1500,"suppressed":suppressed})
    }
    #[test]
    fn pointer_policies_snap_each_accepted_point_while_numeric_and_alt_remain_exact() {
        let numeric = json!({"start":["3100","-1100"],"end":["7100","-5100"]});
        assert_eq!(resolve(numeric.clone()).unwrap(), numeric);
        let mut edit = numeric;
        edit["pointer_grid"] = json!([{"field":"start","capture":capture(false)},{"field":"end","capture":capture(true)}]);
        let snapped = resolve(edit).unwrap();
        assert_eq!(snapped["start"], json!(["4000", "-2000"]));
        assert_eq!(snapped["end"], json!(["7100", "-5100"]));
        assert!(snapped.get("pointer_grid").is_none());
    }
    #[test]
    fn rectangle_width_is_relative_to_snapped_start_and_height_follows_snapped_pointer() {
        let edit = json!({"start":["3100","3100"],"end":["7200","7100"],
            "pointer_grid":[{"field":"start","capture":capture(false)},{"field":"end","capture":capture(false)}],
            "rectangle_offsets":["-3100",null]});
        assert_eq!(
            resolve(edit).unwrap(),
            json!({"start":["4000","4000"],"end":["900","8000"]})
        );
    }
    #[test]
    fn snapping_one_reference_translates_the_whole_path_or_text_hint_without_distortion() {
        let path = json!({"points":[["3100","3100"],["6300","7200"],["3100","3100"]],"pointer_grid":[{"field":"points","index":0,"capture":capture(false),"translate":true}]});
        assert_eq!(
            resolve(path).unwrap()["points"],
            json!([["4000", "4000"], ["7200", "8100"], ["4000", "4000"]])
        );
        let text = json!({"start":["3100","3100"],"end":["3101","3101"],"pointer_grid":[{"field":"start","capture":capture(false),"translate":["end"]}]});
        assert_eq!(resolve(text).unwrap()["end"], json!(["4001", "4001"]));
    }
    #[test]
    fn invalid_or_overflowing_pointer_plans_fail_without_partial_geometry() {
        let mut edit = json!({"points":[["3100","3100"],[i64::MAX.to_string(),"0"]],"pointer_grid":[{"field":"points","index":0,"capture":capture(false),"translate":true}]});
        assert!(resolve(edit.clone()).is_err());
        edit["pointer_grid"][0]["index"] = json!(200);
        assert!(resolve(edit.clone()).is_err());
        edit["pointer_grid"][0]["capture"]["grid"]["spacing"] = json!("0");
        assert!(resolve(edit).is_err());
    }
}
