//! Presentation of closed layout geometry, shared by movement and orthogonal transforms.
use crate::dto::*;
use ecad_app::*;
use ecad_domain::*;
use std::collections::BTreeMap;
pub(crate) fn capture(
    session: &Session,
    context: &ActionContext,
    scene: Vec<SceneRow>,
) -> Result<BTreeMap<ObjectRef, SceneRow>, BridgeError> {
    // Capture touching routes even when the seed proposal leaves their geometry unchanged.
    let mut targets = context.selection.clone();
    for target in &context.selection {
        if let ObjectRef::Symbol(id) = target {
            targets.extend(
                session
                    .project()
                    .symbol_representation(*id)
                    .expect("captured symbol")
                    .pins
                    .values()
                    .map(|m| ObjectRef::Anchor(m.anchor)),
            );
        }
    }
    targets.extend(
        session
            .project()
            .symbol_cable_links()
            .filter(|l| {
                Some(l.view) == context.view
                    && (context.selection.contains(&ObjectRef::Symbol(l.a))
                        || context.selection.contains(&ObjectRef::Symbol(l.b)))
            })
            .map(|l| ObjectRef::Cable(l.cable)),
    );
    let anchors = targets.iter().filter_map(|target| match target {
        ObjectRef::Anchor(id) => Some(*id),
        _ => None,
    });
    let touching = session
        .project()
        .drawing()
        .route_layout(anchors)
        .map_err(|e| BridgeError::new("move", e))?;
    targets.extend(touching.routes.iter().map(|r| ObjectRef::Route(r.id)));
    for owner in session.project().object_label_owners() {
        if targets.contains(&owner.target())
            || session
                .project()
                .object_label_carried(owner, &context.selection)
        {
            targets.insert(ObjectRef::ObjectLabel(owner));
        }
    }
    let scene = scene
        .into_iter()
        .filter_map(|row| {
            let target = row.target.object().ok()?;
            targets.contains(&target).then_some((target, row))
        })
        .collect();
    Ok(scene)
}
pub(crate) fn project(
    preview: &LayoutPreview,
    scene_rows: &BTreeMap<ObjectRef, SceneRow>,
) -> Result<Vec<SceneRow>, BridgeError> {
    let mut pin_reflections = BTreeMap::new();
    for object in preview.objects() {
        if let PreviewObject::Symbol(value) = object {
            let original = scene_rows[&ObjectRef::Symbol(value.id)]
                .symbol
                .as_ref()
                .expect("captured symbol");
            let axes = [
                original.mirrored[0] ^ value.mirrored[0],
                original.mirrored[1] ^ value.mirrored[1],
            ];
            pin_reflections.extend(value.pins.values().map(|p| (p.anchor, axes)));
        }
    }
    let mut scene = Vec::new();
    for object in preview.objects() {
        let (target, points) = match object {
            PreviewObject::ObjectLabel { owner, position } => {
                (ObjectRef::ObjectLabel(*owner), vec![*position])
            }
            PreviewObject::Cable { link, points } => (ObjectRef::Cable(link.cable), points.clone()),
            PreviewObject::Symbol(v) => (ObjectRef::Symbol(v.id), vec![v.origin]),
            PreviewObject::Picture(v) => (
                ObjectRef::Picture(v.id),
                vec![
                    v.position,
                    DrawingPoint {
                        x: v.position.x + i64::from(v.width),
                        y: v.position.y + i64::from(v.height),
                    },
                ],
            ),
            PreviewObject::Label(v) => (ObjectRef::Label(v.id), vec![v.position]),
            PreviewObject::Polyline(v) => (ObjectRef::Polyline(v.id), v.points.clone()),
            PreviewObject::Anchor(v) => (ObjectRef::Anchor(v.id), vec![v.position]),
            PreviewObject::Route(v) => (ObjectRef::Route(v.id), v.points.clone()),
        };
        let mut row = scene_rows
            .get(&target)
            .cloned()
            .ok_or_else(|| BridgeError::new("move", "Preview object is missing from the scene"))?;
        match object {
            PreviewObject::Symbol(value) => {
                crate::symbol_reflection_rows::symbol(&mut row, value.mirrored)
            }
            PreviewObject::Anchor(anchor) => {
                if let Some(axes) = pin_reflections.get(&anchor.id)
                    && let Some(pin) = &mut row.symbol_pin
                {
                    crate::symbol_reflection_rows::pin(pin, *axes);
                }
            }
            _ => {}
        }
        row.points = points
            .iter()
            .map(|p| [p.x as f64 / 1000.0, p.y as f64 / 1000.0])
            .collect();
        scene.push(row);
    }
    let origins: BTreeMap<_, _> = scene
        .iter()
        .filter(|r| r.target.kind == "symbol")
        .map(|r| (r.target.id.clone(), r.points[0]))
        .collect();
    for row in scene_rows
        .values()
        .filter(|r| r.cable_symbols.is_some() && !scene.iter().any(|v| v.target == r.target))
        .collect::<Vec<_>>()
    {
        let mut row = row.clone();
        for (index, symbol) in row
            .cable_symbols
            .as_ref()
            .expect("filtered")
            .iter()
            .enumerate()
        {
            if let Some(origin) = origins.get(symbol) {
                row.points[index] = *origin;
            }
        }
        scene.push(row);
    }
    Ok(scene)
}
