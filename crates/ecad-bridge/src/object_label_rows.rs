//! Independently selectable live captions, projected from real owners without duplicate physical objects.
use crate::{dto::*, text_format_rows::TextFormatRow};
use ecad_domain::*;
/// Derive text rows after body/anchor/cable projection, preserving its live text and appearance.
pub(crate) fn rows(p: &Project, scene: &[SceneRow]) -> Vec<SceneRow> {
    let sources: std::collections::BTreeMap<(ViewId, ObjectRef), &SceneRow> = scene
        .iter()
        .filter_map(|r| Some(((r.view.parse().ok()?, r.target.object().ok()?), r)))
        .collect();
    p.object_label_owners()
        .filter_map(|owner| {
            let (view, base) = p.object_label_base(owner).ok()?;
            let source = sources.get(&(view, owner.target()))?;
            let point = base.translated(p.object_label_offset(owner).ok()?).ok()?;
            let mut format: TextFormat = source
                .text_format
                .clone()
                .try_into()
                .expect("projected text format");
            if matches!(owner, ObjectLabelOwner::Anchor(_)) && format.horizontal.is_none()
                || matches!(owner, ObjectLabelOwner::Cable { .. })
            {
                format.horizontal = Some(TextHorizontal::Center);
            }
            Some(SceneRow {
                corner_radii: None,
                rectangle_vertices: None,
                route_mode: None,
                route_free_ends: None,
                route_terminals: None,
                route_cable: None,
                cable_symbols: None,
                terminal_unused: false,
                route_wire_number: None,
                route_core_mark: None,
                junction_attached_ends: None,
                route_junctions: None,
                route_conductor: None,
                symbol: None,
                symbol_pin: None,
                picture: None,
                text_format: TextFormatRow::from(&format),
                target: ObjectRef::ObjectLabel(owner).into(),
                view: source.view.clone(),
                label: source.label.clone(),
                shape: "text".into(),
                points: vec![[point.x as f64 / 1000., point.y as f64 / 1000.]],
                colour: source
                    .symbol
                    .as_ref()
                    .map_or_else(|| source.colour.clone(), |s| s.text_colour.clone()),
                width: source.width,
                line_pattern: "solid",
                text_height: source.text_height,
                font: source.font.clone(),
            })
        })
        .collect()
}
