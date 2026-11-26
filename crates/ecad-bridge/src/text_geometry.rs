//! Independent annotation axes projected from the existing exact drawing position.
use crate::dto::BridgeError;
use ecad_app::Command;
use ecad_domain::{DrawingPoint, ObjectRef, Project, PropertyId, PropertyValue};
use std::collections::BTreeMap;

pub(crate) fn axes(project: &Project, targets: &[ObjectRef]) -> Option<[Option<String>; 2]> {
    let points = targets
        .iter()
        .map(|target| match target {
            ObjectRef::Label(id) => project.drawing().label(*id).map(|label| label.position),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    let first = points.first()?;
    Some([
        points
            .iter()
            .all(|p| p.x == first.x)
            .then(|| first.x.to_string()),
        points
            .iter()
            .all(|p| p.y == first.y)
            .then(|| first.y.to_string()),
    ])
}

/// Expand axis edits against captured targets. The owner executes the combined transaction.
pub(crate) fn edits(
    project: &Project,
    targets: &[ObjectRef],
    changes: &mut BTreeMap<String, Option<String>>,
) -> Result<Vec<Command>, BridgeError> {
    let mut axis = |name| {
        changes
            .remove(name)
            .map(|text| {
                text.and_then(|value| value.parse::<i64>().ok())
                    .ok_or_else(|| {
                        BridgeError::new("value", "Enter an exact coordinate in the active units")
                    })
            })
            .transpose()
    };
    let x = axis("text_anchor_x")?;
    let y = axis("text_anchor_y")?;
    if x.is_none() && y.is_none() {
        return Ok(Vec::new());
    }
    if targets.is_empty() || changes.contains_key("drawing_position") {
        return Err(BridgeError::new(
            "property",
            "Choose one position edit for the selected text",
        ));
    }
    let mut commands = Vec::new();
    for target in targets {
        let ObjectRef::Label(id) = target else {
            return Err(BridgeError::new(
                "property",
                "Select drawing text to edit its anchor",
            ));
        };
        let original = project
            .drawing()
            .label(*id)
            .ok_or_else(|| BridgeError::new("target", "Text no longer exists"))?
            .position;
        let point = DrawingPoint {
            x: x.unwrap_or(original.x),
            y: y.unwrap_or(original.y),
        };
        if point != original {
            commands.push(Command::SetProperty {
                target: *target,
                property: PropertyId::DrawingPosition,
                value: PropertyValue::Point(point),
            });
        }
    }
    Ok(commands)
}
