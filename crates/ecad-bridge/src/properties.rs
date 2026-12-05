//! Full union inspector projection and the bounded set of typed editors shipped by the UI.
use crate::dto::*;
use ecad_app::*;
use ecad_domain::*;
use std::collections::{BTreeMap, BTreeSet};
pub(crate) fn colour(c: DrawingColour) -> String {
    format!("#{:02x}{:02x}{:02x}", c.red, c.green, c.blue)
}
fn format_value(v: &PropertyValue) -> String {
    match v {
        PropertyValue::Boolean(v) => v.to_string(),
        PropertyValue::Text(s) => s.clone(),
        PropertyValue::OptionalText(s) => s.clone().unwrap_or_default(),
        PropertyValue::PhysicalColours(c) => c
            .as_ref()
            .map(|c| {
                serde_json::to_string(c.descriptions()).expect("literal descriptions serialize")
            })
            .unwrap_or_default(),
        PropertyValue::OptionalArea(a) => a.map(NominalArea::format_mm2).unwrap_or_default(),
        PropertyValue::Length(v) => v.micrometres().to_string(),
        PropertyValue::Colour(c) => colour(*c),
        PropertyValue::Point(p) => format!("{}, {}", p.x, p.y),
        PropertyValue::Points(p) => p
            .iter()
            .map(|p| format!("({}, {})", p.x, p.y))
            .collect::<Vec<_>>()
            .join(" → "),
        PropertyValue::Object(o) => format!("{} {}", Target::from(*o).kind, Target::from(*o).id),
        PropertyValue::OptionalObject(o) => o.map_or_else(
            || "None".into(),
            |o| format_value(&PropertyValue::Object(o)),
        ),
        PropertyValue::Objects(o) => o
            .iter()
            .map(|o| format_value(&PropertyValue::Object(*o)))
            .collect::<Vec<_>>()
            .join(", "),
        PropertyValue::Style(id) => id.map_or_else(|| "Default".into(), |id| id.to_string()),
        PropertyValue::RouteMode(mode) => format!("{mode:?}"),
    }
}
fn display_reference(project: &Project, value: &PropertyValue) -> Option<String> {
    let label = |target| crate::object_caption::caption(project, target);
    match value {
        PropertyValue::Object(target) => Some(label(*target)),
        PropertyValue::OptionalObject(target) => Some(target.map_or_else(|| "None".into(), label)),
        PropertyValue::Objects(targets) => Some(
            targets
                .iter()
                .copied()
                .map(label)
                .collect::<Vec<_>>()
                .join(", "),
        ),
        _ => None,
    }
}
pub(crate) fn inspect(
    project: &Project,
    selection: impl IntoIterator<Item = ObjectRef>,
) -> Result<Vec<PropertyRow>, BridgeError> {
    let selection: Vec<_> = selection.into_iter().collect();
    let inspection = inspect_properties(project, selection.iter().copied())
        .map_err(|e| BridgeError::new("model", e))?;
    Ok(inspection
        .properties
        .into_iter()
        .map(|(id, p)| {
            let descriptor = id.descriptor();
            let mixed = p.value == SelectionValue::Mixed;
            let value = match &p.value {
                SelectionValue::Uniform(v) => Some(format_value(v)),
                SelectionValue::Mixed => None,
            };
            let (kind, editor) = match descriptor.value_kind {
                PropertyValueKind::Boolean => ("boolean", true),
                PropertyValueKind::Text => ("text", true),
                PropertyValueKind::OptionalText => ("optional_text", true),
                PropertyValueKind::PhysicalColours => ("physical_colours", true),
                PropertyValueKind::OptionalArea => ("nominal_area", true),
                PropertyValueKind::Length => ("length", true),
                PropertyValueKind::Colour => ("colour", true),
                PropertyValueKind::Point => ("point", true),
                PropertyValueKind::Style => ("style", true),
                _ => ("reference", false),
            };
            let editable = editor && !p.editable.is_empty() && p.read_only.is_empty();
            let origin = p
                .origins
                .values()
                .map(|o| match o {
                    PropertyOrigin::Project => "Project defaults".into(),
                    PropertyOrigin::NamedStyle(id) => project
                        .drawing()
                        .style(*id)
                        .map(|s| format!("Style: {}", s.name()))
                        .unwrap_or_else(|| "Named style".into()),
                    PropertyOrigin::View(_) => "View override".into(),
                    PropertyOrigin::Object => "Object override".into(),
                })
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>()
                .join(", ");
            let reason = if id==PropertyId::DrawingText && p.applicable.iter().all(|t|matches!(t,ObjectRef::ObjectLabel(_))) {
                "Text follows the owning object. Rename the object to change this label.".into()
            } else if !p.read_only.is_empty() {
                p.read_only
                    .values()
                    .map(|r| {
                        match r {
                            PropertyRestriction::Identity => "Stable identity",
                            PropertyRestriction::StructuralOperation => {
                                "Requires a structural operation"
                            }
                            PropertyRestriction::PinnedInstance(root) => {
                                return format!("Pinned occurrence {}. Select that occurrence root and use Make local before editing source-owned structure", project.subsystem(*root).expect("validated owner").name());
                            }
                        }
                        .to_string()
                    })
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect::<Vec<_>>()
                    .join(", ")
            } else if !editor {
                "Use a structural or geometry operation".into()
            } else {
                String::new()
            };
            let axes = (id == PropertyId::DrawingPosition)
                .then(|| crate::text_geometry::axes(project, &selection))
                .flatten();
            let mut choices = Vec::new();
            if id == PropertyId::LinePattern {
                choices.extend([("solid", "Solid"), ("dashed", "Dashed"), ("dotted", "Dotted"), ("dash_dot", "Dash-dot")].map(|(k,v)| (k.into(),v.into())));
            }
            if id == PropertyId::DrawingStyle {
                choices.push(("Default".into(), "Default".into()));
                for style in project.drawing().styles() {
                    let text = style.role() == DrawingRole::Text;
                    if p.applicable.iter().all(|target| matches!(target, ObjectRef::Label(_)) == text) {
                        choices.push((style.id().to_string(), style.name().to_string()));
                    }
                }
            }
            PropertyRow {
                coordinates: match &p.value {
                    SelectionValue::Uniform(PropertyValue::Point(p)) => Some(vec![[p.x.to_string(),p.y.to_string()]]),
                    SelectionValue::Uniform(PropertyValue::Points(points)) => Some(points.iter().map(|p|[p.x.to_string(),p.y.to_string()]).collect()),
                    _ => None,
                },
                sampled_fillet: id == PropertyId::DrawingVertices && matches!(selection.as_slice(), [ObjectRef::Polyline(path)] if project.drawing().polyline(*path).and_then(crate::rectangle::sampled_fillet).is_some()),
                arc: matches!(selection.as_slice(), [ObjectRef::Polyline(path)] if project.drawing().polyline(*path).is_some_and(|p| p.arc)) && id == PropertyId::DrawingVertices,
                ellipse: matches!(selection.as_slice(), [ObjectRef::Polyline(id)] if project.drawing().polyline(*id).is_some_and(|p| p.ellipse)) && id == PropertyId::DrawingVertices,
                corner_radii: match (id, selection.as_slice()) { (PropertyId::DrawingVertices,[ObjectRef::Polyline(id)]) => project.drawing().polyline(*id).and_then(|p|crate::rectangle::radii_row(p.corner_radii)), _ => None },
                artwork_vertices: match (id,selection.as_slice(),&p.value) {
                    (PropertyId::DrawingVertices,[ObjectRef::Polyline(_)],SelectionValue::Uniform(PropertyValue::Points(points))) =>
                        Some(points.iter().map(|p|[p.x.to_string(),p.y.to_string()]).collect()),
                    _ => None,
                },
                axes,
                choices,
                scope: crate::property_scope::scope(id).into(),
                key: descriptor.key.into(),
                label: match id {
                    PropertyId::RouteAnchorA => "Terminal A",
                    PropertyId::RouteAnchorB => "Terminal B",
                    _ => descriptor.label,
                }.into(),
                kind: kind.into(),
                display: match &p.value {
                    SelectionValue::Uniform(PropertyValue::PhysicalColours(c)) => c
                        .as_ref()
                        .map(|c| c.descriptions().join(" / "))
                        .unwrap_or_default(),
                    SelectionValue::Uniform(PropertyValue::OptionalObject(None))
                        if matches!(id, PropertyId::RouteAnchorA | PropertyId::RouteAnchorB) => "Free end".into(),
                    SelectionValue::Uniform(v) => display_reference(project, v)
                        .unwrap_or_else(|| value.clone().unwrap_or_default()),
                    SelectionValue::Mixed => "Mixed".into(),
                },
                value,
                mixed,
                editable,
                applicable: p.applicable.len(),
                unsupported: p.inapplicable.len(),
                restricted: p.read_only.len(),
                origin,
                reason,
            }
        })
        .chain(crate::property_scope::sources(project, &selection))
        .collect())
}
pub(crate) fn edit(
    project: &Project,
    selection: impl IntoIterator<Item = ObjectRef>,
    key: &str,
    text: &str,
) -> Result<Vec<Command>, BridgeError> {
    let id = PROPERTY_IDS
        .into_iter()
        .find(|id| id.descriptor().key == key)
        .ok_or_else(|| BridgeError::new("property", "Unknown property"))?;
    let value = parse_value(id, text)?;
    property_edit_plan(project, selection, BTreeMap::from([(id, value)]))
        .map(|plan| plan.commands)
        .map_err(|e| BridgeError::new("model", e))
}
fn parse_value(id: PropertyId, text: &str) -> Result<PropertyValue, BridgeError> {
    let bad = || BridgeError::new("value", "Enter a valid value, or use #rrggbb for a colour");
    let value = match id.descriptor().value_kind {
        PropertyValueKind::Boolean => PropertyValue::Boolean(text.parse().map_err(|_| bad())?),
        PropertyValueKind::Text => PropertyValue::Text(text.into()),
        PropertyValueKind::Style => PropertyValue::Style(if text == "Default" {
            None
        } else {
            Some(
                text.parse()
                    .map_err(|_| BridgeError::new("value", "Choose an existing named style"))?,
            )
        }),
        PropertyValueKind::OptionalArea => PropertyValue::OptionalArea(if text.is_empty() {
            None
        } else {
            Some(NominalArea::parse_mm2(text).map_err(|e| BridgeError::new("value", e))?)
        }),
        PropertyValueKind::PhysicalColours => {
            let values: Vec<String> = if text.is_empty() {
                vec![]
            } else {
                serde_json::from_str(text).map_err(|_| {
                    BridgeError::new(
                        "value",
                        "Use a list of literal physical colour descriptions",
                    )
                })?
            };
            PropertyValue::PhysicalColours(if values.is_empty() {
                None
            } else {
                Some(PhysicalColours::new(values).map_err(|e| BridgeError::new("value", e))?)
            })
        }
        PropertyValueKind::OptionalText => {
            PropertyValue::OptionalText((!text.is_empty()).then(|| text.to_owned()))
        }
        PropertyValueKind::Length => PropertyValue::Length(
            DrawingLength::new(text.parse().map_err(|_| bad())?)
                .map_err(|e| BridgeError::new("value", e))?,
        ),
        PropertyValueKind::Point => {
            let (x, y) = text.split_once(',').ok_or_else(bad)?;
            PropertyValue::Point(DrawingPoint {
                x: x.trim().parse().map_err(|_| bad())?,
                y: y.trim().parse().map_err(|_| bad())?,
            })
        }
        PropertyValueKind::Colour => {
            if text.len() != 7 || !text.starts_with('#') || !text[1..].is_ascii() {
                return Err(bad());
            }
            let n = u32::from_str_radix(&text[1..], 16).map_err(|_| bad())?;
            let [_, red, green, blue] = n.to_be_bytes();
            PropertyValue::Colour(DrawingColour { red, green, blue })
        }
        _ => {
            return Err(BridgeError::new(
                "unsupported_editor",
                "This field requires a structural or geometry operation",
            ));
        }
    };
    Ok(value)
}

/// Compound style assignments/defaults retain the normal union applicability and exact history.
pub(crate) fn appearance(
    project: &Project,
    selection: impl IntoIterator<Item = ObjectRef>,
    changes: BTreeMap<String, Option<String>>,
) -> Result<Vec<Command>, BridgeError> {
    let mut proposals = BTreeMap::new();
    for (key, value) in changes {
        let id = PROPERTY_IDS
            .into_iter()
            .find(|id| id.descriptor().key == key && id.is_inheritable())
            .ok_or_else(|| BridgeError::new("property", "Unsupported text property"))?;
        let edit = match value {
            None => PropertyEdit::Reset,
            Some(value) => {
                let bad = || BridgeError::new("value", "Invalid text attribute");
                let value = match id.descriptor().value_kind {
                    PropertyValueKind::Boolean => {
                        PropertyValue::Boolean(value.parse().map_err(|_| bad())?)
                    }
                    PropertyValueKind::Text => PropertyValue::Text(value),
                    PropertyValueKind::Length => PropertyValue::Length(
                        DrawingLength::new(value.parse().map_err(|_| bad())?).map_err(|_| bad())?,
                    ),
                    PropertyValueKind::Colour => {
                        if value.len() != 7 || !value.starts_with('#') || !value.is_ascii() {
                            return Err(bad());
                        }
                        let [_, red, green, blue] = u32::from_str_radix(&value[1..], 16)
                            .map_err(|_| bad())?
                            .to_be_bytes();
                        PropertyValue::Colour(DrawingColour { red, green, blue })
                    }
                    _ => return Err(bad()),
                };
                PropertyEdit::Set(value)
            }
        };
        proposals.insert(id, edit);
    }
    property_patch_plan(project, selection, proposals)
        .map(|p| p.commands)
        .map_err(|e| BridgeError::new("model", e))
}
/// Plan all pending inspector fields as one validated transaction, preserving override intent.
pub(crate) fn patch(
    project: &Project,
    selection: impl IntoIterator<Item = ObjectRef>,
    mut changes: BTreeMap<String, Option<String>>,
) -> Result<Vec<Command>, BridgeError> {
    let targets: Vec<_> = selection
        .into_iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if changes.len() == 1 && changes.get("convert_fillet").and_then(|v| v.as_deref()) == Some("arc")
    {
        if let [ObjectRef::Polyline(id)] = targets.as_slice()
            && let Some(path) = project.drawing().polyline(*id)
            && let Some(points) = crate::rectangle::sampled_fillet(path)
        {
            let mut arc = path.clone();
            arc.arc = true;
            arc.points = points.into();
            return Ok(vec![Command::Drawing(DrawingCommand::ReplacePolyline(arc))]);
        }
        return Err(BridgeError::new(
            "arc",
            "Select one sampled circular fillet to convert.",
        ));
    }
    let radii = changes.remove("corner_radii");
    let rectangular = changes.contains_key("rectangle_vertices");
    if let Some(data) = changes.remove(if rectangular {
        "rectangle_vertices"
    } else {
        "artwork_vertices"
    }) {
        if !changes.is_empty() {
            return Err(BridgeError::new(
                "rectangle",
                "Finish the rectangle resize before editing properties",
            ));
        }
        return crate::rectangle::edit_path(project, &targets, data, rectangular, radii);
    }
    if radii.is_some() {
        return Err(BridgeError::new(
            "rectangle",
            "Select a rectangle outline to edit corner rounding",
        ));
    }
    let geometry = crate::text_geometry::edits(project, &targets, &mut changes)?;
    let mut proposals = BTreeMap::new();
    for (key, value) in changes {
        let id = PROPERTY_IDS
            .into_iter()
            .find(|id| id.descriptor().key == key)
            .ok_or_else(|| BridgeError::new("property", "Unknown property"))?;
        let edit = match value {
            Some(value) => PropertyEdit::Set(parse_value(id, &value)?),
            None if id.is_inheritable() => PropertyEdit::Reset,
            None => {
                return Err(BridgeError::new(
                    "property",
                    "This property cannot be reset",
                ));
            }
        };
        proposals.insert(id, edit);
    }
    property_patch_plan(project, targets, proposals)
        .map(|mut p| {
            p.commands.extend(geometry);
            p.commands
        })
        .map_err(|e| BridgeError::new("model", e))
}

pub(crate) fn stroke(project: &Project, target: ObjectRef) -> (String, f64) {
    let colour = match project
        .property(target, PropertyId::DrawingColour)
        .map(|v| v.value)
    {
        Ok(PropertyValue::Colour(c)) => colour(c),
        _ => "#343c43".into(),
    };
    let width = match project
        .property(target, PropertyId::StrokeWidth)
        .map(|v| v.value)
    {
        Ok(PropertyValue::Length(v)) => f64::from(v.micrometres()) / 1000.0,
        _ => 0.25,
    };
    (colour, width)
}

/// Resolved stroke pattern; text and other non-stroke rows remain continuous.
pub(crate) fn line_pattern(project: &Project, target: ObjectRef) -> &'static str {
    match project
        .property(target, PropertyId::LinePattern)
        .map(|v| v.value)
    {
        Ok(PropertyValue::Text(v)) => v.parse::<LinePattern>().unwrap_or_default().key(),
        _ => "solid",
    }
}
