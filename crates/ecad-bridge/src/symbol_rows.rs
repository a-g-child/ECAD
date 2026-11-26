//! Display-only body geometry and live electrical labels, independent of saved symbol DTOs.
use crate::{dto::*, properties};
use ecad_domain::*;
#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct SymbolRow {
    pub device: String,
    pub source: String,
    pub strokes: Vec<Vec<[f64; 2]>>,
    pub artwork: Vec<crate::symbol_artwork::ArtworkRow>,
    pub leads: Vec<Vec<[f64; 2]>>,
    pub text_colour: String,
}
fn text(project: &Project, target: ObjectRef, row: &mut SceneRow) {
    let value = |p| {
        project
            .property(target, p)
            .expect("validated symbol property")
            .value
    };
    if let PropertyValue::Text(v) = value(PropertyId::FontFamily) {
        row.font = v;
    }
    if let PropertyValue::Length(v) = value(PropertyId::TextHeight) {
        row.text_height = f64::from(v.micrometres()) / 1000.0;
    }
    let format = TextFormat {
        bold: if let PropertyValue::Boolean(v) = value(PropertyId::TextBold) {
            Some(v)
        } else {
            None
        },
        italic: if let PropertyValue::Boolean(v) = value(PropertyId::TextItalic) {
            Some(v)
        } else {
            None
        },
        horizontal: if let PropertyValue::Text(v) = value(PropertyId::TextHorizontal) {
            v.parse().ok()
        } else {
            None
        },
        vertical: if let PropertyValue::Text(v) = value(PropertyId::TextVertical) {
            v.parse().ok()
        } else {
            None
        },
    };
    row.text_format = (&format).into();
}
fn text_colour(project: &Project, target: ObjectRef) -> String {
    if let PropertyValue::Colour(c) = project
        .property(target, PropertyId::SymbolTextColour)
        .expect("validated text colour")
        .value
    {
        properties::colour(c)
    } else {
        unreachable!("colour field")
    }
}
pub(crate) fn symbol(project: &Project, item: &SymbolRepresentation) -> SceneRow {
    let target = ObjectRef::Symbol(item.id);
    let (colour, width) = properties::stroke(project, target);
    let body = project.symbol_revision(item.symbol).expect("bundled body");
    let mut row = SceneRow {
        rectangle_vertices: None,
        route_mode: None,
        route_free_ends: None,
        route_terminals: None,
        route_cable: None,
        route_wire_number: None,
        route_core_mark: None,
        junction_attached_ends: None,
        route_junctions: None,
        route_conductor: None,
        symbol_pin: None,
        symbol: Some(SymbolRow {
            device: item.device.to_string(),
            source: crate::symbol_workspace::key(item.symbol),
            strokes: body
                .strokes()
                .iter()
                .map(|s| {
                    s.iter()
                        .map(|p| [p.x as f64 / 1000.0, p.y as f64 / 1000.0])
                        .collect()
                })
                .collect(),
            artwork: crate::symbol_artwork::rows(body.content()),
            leads: body
                .pins()
                .filter_map(|p| {
                    let style = body.pin_presentation(p.id);
                    (style.lead_length > 0).then(|| {
                        let e = style.end(p.position).expect("validated lead");
                        vec![
                            [p.position.x as f64 / 1000.0, p.position.y as f64 / 1000.0],
                            [e.x as f64 / 1000.0, e.y as f64 / 1000.0],
                        ]
                    })
                })
                .collect(),
            text_colour: text_colour(project, target),
        }),
        text_format: Default::default(),
        picture: None,
        target: target.into(),
        view: item.view.to_string(),
        label: project
            .device(item.device)
            .expect("mapped device")
            .designation()
            .into(),
        shape: "symbol".into(),
        points: vec![[item.origin.x as f64 / 1000.0, item.origin.y as f64 / 1000.0]],
        colour,
        width,
        text_height: 2.5,
        font: String::new(),
    };
    text(project, target, &mut row);
    row
}
pub(crate) fn pin(project: &Project, anchor: &TerminalAnchor, mut row: SceneRow) -> SceneRow {
    if let Some(owner) = project.symbol_anchor_owner(anchor.id) {
        let target = ObjectRef::Symbol(owner);
        let representation = project.symbol_representation(owner).expect("owned");
        let body = project
            .symbol_revision(representation.symbol)
            .expect("bundled");
        let pin = representation
            .pins
            .iter()
            .find(|(_, mapping)| mapping.anchor == anchor.id)
            .expect("owned pin")
            .0;
        row.symbol_pin = Some(crate::symbol_artwork::pin_row(
            body.content(),
            body.pin(*pin).expect("local pin"),
        ));
        let device = project
            .device(
                project
                    .terminal_owner(anchor.terminal)
                    .expect("real terminal"),
            )
            .expect("real device");
        row.label = device
            .terminals()
            .find(|t| t.id() == anchor.terminal)
            .expect("mapped terminal")
            .number()
            .into();
        text(project, target, &mut row);
        row.colour = text_colour(project, target);
    }
    row
}

pub(crate) fn anchor(project: &Project, a: &TerminalAnchor) -> SceneRow {
    let device = project
        .device(
            project
                .terminal_owner(a.terminal)
                .expect("validated terminal"),
        )
        .expect("validated device");
    let terminal = device
        .terminals()
        .find(|t| t.id() == a.terminal)
        .expect("validated terminal");
    pin(
        project,
        a,
        SceneRow {
            rectangle_vertices: None,
            route_mode: None,
            route_free_ends: None,
            route_terminals: None,
            route_cable: None,
            route_wire_number: None,
            route_core_mark: None,
            junction_attached_ends: None,
            route_junctions: None,
            route_conductor: None,
            symbol: None,
            symbol_pin: None,
            text_format: Default::default(),
            picture: None,
            target: ObjectRef::Anchor(a.id).into(),
            view: a.view.to_string(),
            label: format!("{} : {}", device.designation(), terminal.number()),
            shape: if device.kind() == DeviceKind::Junction
                && project.symbol_anchor_owner(a.id).is_none()
            {
                "junction"
            } else {
                "anchor"
            }
            .into(),
            points: vec![[a.position.x as f64 / 1000.0, a.position.y as f64 / 1000.0]],
            colour: "#344454".into(),
            width: 0.25,
            text_height: 2.3,
            font: "sans-serif".into(),
        },
    )
}
