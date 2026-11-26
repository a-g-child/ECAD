//! Live read-only face/table projections; numeric scene values are display-only millimetres.
use ecad_app::*;
use ecad_domain::*;
use serde::Serialize;
use std::collections::BTreeMap;
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ContactScene {
    pub id: String,
    pub identifier: String,
    pub position: [f64; 2],
    pub radius: f64,
    pub kind: String,
    pub terminal: String,
    pub connections: Vec<String>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct LabelScene {
    pub id: String,
    pub sheet: String,
    pub device: String,
    pub title: String,
    pub face: String,
    pub composition: String,
    pub origin: [f64; 2],
    pub outlines: Vec<Vec<[f64; 2]>>,
    pub contacts: Vec<ContactScene>,
    pub colour: String,
    pub width: f64,
    pub text_colour: String,
    pub text_height: f64,
    pub font: String,
    pub text_format: crate::text_format_rows::TextFormatRow,
}
fn mm(p: DrawingPoint) -> [f64; 2] {
    [p.x as f64 / 1000., p.y as f64 / 1000.]
}
/// Qualify actual occurrence names by functional scope; IDs disambiguate equal references.
pub(crate) fn device_references(p: &Project) -> BTreeMap<DeviceId, String> {
    let mut counts = BTreeMap::<String, usize>::new();
    let mut names = BTreeMap::new();
    for d in p.devices() {
        let mut scopes = vec![];
        let mut parent = d.subsystem();
        while let Some(id) = parent {
            let s = p.subsystem(id).expect("validated containment");
            scopes.push(s.name());
            parent = s.parent();
        }
        scopes.reverse();
        scopes.push(d.designation());
        let name = scopes.join("/");
        *counts.entry(name.clone()).or_default() += 1;
        names.insert(d.id(), name);
    }
    names
        .into_iter()
        .map(|(id, name)| {
            let label = if counts[&name] > 1 {
                format!("{name} ({id})")
            } else {
                name
            };
            (id, label)
        })
        .collect()
}
pub(crate) fn scenes(s: &Session) -> Vec<LabelScene> {
    let reports = connection_label_reports(s).expect("validated live labels");
    if reports.is_empty() {
        return vec![];
    }
    let names = device_references(s.project());
    reports.iter().map(|r| scene(s, r, &names)).collect()
}
fn terminal_reference(t: &ConnectionTerminal, names: &BTreeMap<DeviceId, String>) -> String {
    format!("{}:{}", names[&t.device], t.number)
}
fn attachment_line(a: &ConnectionLabelAttachment, names: &BTreeMap<DeviceId, String>) -> String {
    let fields = &a.conductor.physical;
    let wire = a
        .conductor
        .wire_number
        .clone()
        .unwrap_or_else(|| format!("Unnumbered · {}", a.conductor.id));
    let destination = a
        .destination
        .as_ref()
        .map(|t| terminal_reference(t, names))
        .unwrap_or_else(|| "Free end".into());
    let cable = a
        .cable
        .as_ref()
        .map(|c| c.designation.as_str())
        .unwrap_or("Standalone");
    let mark = fields
        .core_mark
        .as_ref()
        .map(|m| m.as_str())
        .unwrap_or("Unspecified");
    let colours = fields
        .colours
        .as_ref()
        .map(|c| c.descriptions().join(" / "))
        .unwrap_or_else(|| "Unspecified".into());
    let area = fields
        .nominal_area
        .map(|a| a.format_mm2())
        .unwrap_or_else(|| "Unspecified".into());
    format!(
        "{wire} {:?} · Cable {cable} · Core {mark} · Colour {colours} · Area {area} mm² · Destination {destination}",
        a.attached.end
    )
}
fn scene(
    s: &Session,
    report: &ConnectionLabelReport,
    names: &BTreeMap<DeviceId, String>,
) -> LabelScene {
    let p = s.project();
    let l = &report.representation;
    let c = report.profile.content();
    let alt = if l.face == ConnectionLabelFace::Opposite {
        c.opposite.as_ref()
    } else {
        None
    };
    let value = |property, text| {
        p.connection_label_property(l.id, property, text)
            .expect("validated appearance")
            .value
    };
    let colour = |text| {
        if let PropertyValue::Colour(c) = value(PropertyId::DrawingColour, text) {
            crate::properties::colour(c)
        } else {
            unreachable!("colour")
        }
    };
    let length = |property, text| {
        if let PropertyValue::Length(v) = value(property, text) {
            f64::from(v.micrometres()) / 1000.
        } else {
            unreachable!("length")
        }
    };
    let label = |property| {
        if let PropertyValue::Text(v) = value(property, true) {
            v
        } else {
            unreachable!("text")
        }
    };
    let flag = |property| {
        if let PropertyValue::Boolean(v) = value(property, true) {
            Some(v)
        } else {
            None
        }
    };
    let transform = |v| mm(connection_label_point(l, v).expect("validated geometry"));
    let contacts = c
        .contacts
        .iter()
        .zip(&report.contacts)
        .map(|(contact, row)| {
            let connections = if row.terminal.is_none() {
                vec!["Unmapped · no electrical terminal".into()]
            } else if row.connections.is_empty() {
                vec!["Unconnected terminal".into()]
            } else {
                row.connections
                    .iter()
                    .map(|a| attachment_line(a, names))
                    .collect()
            };
            ContactScene {
                id: contact.id.to_string(),
                identifier: row.identifier.clone(),
                position: transform(
                    alt.map(|a| a.positions[&contact.id])
                        .unwrap_or(contact.position),
                ),
                radius: f64::from(contact.radius.micrometres()) * f64::from(l.scale_percent)
                    / 100_000.,
                kind: match contact.kind {
                    ContactKind::Generic => "generic",
                    ContactKind::Pin => "pin",
                    ContactKind::Socket => "socket",
                }
                .into(),
                terminal: row
                    .terminal
                    .as_ref()
                    .map(|t| terminal_reference(t, names))
                    .unwrap_or_else(|| "Unmapped contact".into()),
                connections,
            }
        })
        .collect();
    let reference = match c.reference_face {
        ConnectorFace::Mating => "Mating reference",
        ConnectorFace::Wiring => "Wiring reference",
        ConnectorFace::Front => "Unverified front reference",
        ConnectorFace::Rear => "Unverified rear reference",
    };
    let face = if alt.is_some() {
        "explicit opposite face"
    } else {
        "reference face"
    };
    let composition = match l.composition {
        ConnectionLabelComposition::Face => "face",
        ConnectionLabelComposition::Table => "table",
        ConnectionLabelComposition::Combined => "combined",
    };
    LabelScene {
        id: l.id.to_string(),
        sheet: l.sheet.to_string(),
        device: l.device.to_string(),
        title: format!("{} · {}", names[&l.device], c.name),
        face: format!("{reference} · {face}"),
        composition: composition.into(),
        origin: mm(l.origin),
        outlines: alt
            .map(|a| &a.outlines)
            .unwrap_or(&c.outlines)
            .iter()
            .map(|path| path.iter().copied().map(transform).collect())
            .collect(),
        contacts,
        colour: colour(false),
        width: length(PropertyId::StrokeWidth, false),
        text_colour: colour(true),
        text_height: length(PropertyId::TextHeight, true),
        font: label(PropertyId::FontFamily),
        text_format: (&TextFormat {
            bold: flag(PropertyId::TextBold),
            italic: flag(PropertyId::TextItalic),
            horizontal: label(PropertyId::TextHorizontal).parse().ok(),
            vertical: label(PropertyId::TextVertical).parse().ok(),
        })
            .into(),
    }
}
