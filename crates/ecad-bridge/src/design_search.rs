//! Current-project search projection: physical occurrences and sheets, never drawing-copy counts.
use crate::dto::Target;
use ecad_domain::{End, ObjectRef, Project, SubsystemId, TerminalId};
use serde::Serialize;
use std::collections::BTreeMap;
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum SearchTarget {
    Object { target: Target },
    Sheet { id: String },
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct DesignSearchRow {
    category: &'static str,
    target: SearchTarget,
    label: String,
    context: String,
    terms: Vec<String>,
}
fn object(
    category: &'static str,
    target: ObjectRef,
    label: String,
    context: String,
) -> DesignSearchRow {
    DesignSearchRow {
        category,
        target: SearchTarget::Object {
            target: target.into(),
        },
        label,
        context,
        terms: vec![],
    }
}
fn scope(project: &Project, mut id: Option<SubsystemId>) -> String {
    let mut names = vec![];
    while let Some(current) = id.and_then(|id| project.subsystem(id)) {
        names.push(current.name());
        id = current.parent();
    }
    names.reverse();
    if names.is_empty() {
        "Project".into()
    } else {
        names.join(" / ")
    }
}
fn endpoint(project: &Project, id: Option<TerminalId>) -> String {
    let Some(id) = id else {
        return "Free end".into();
    };
    let device = project
        .terminal_owner(id)
        .and_then(|id| project.device(id))
        .expect("validated terminal owner");
    let terminal = device
        .terminals()
        .find(|t| t.id() == id)
        .expect("validated terminal");
    format!("{} : {}", device.designation(), terminal.number())
}
pub(crate) fn rows(project: &Project) -> Vec<DesignSearchRow> {
    let mut rows = Vec::new();
    for device in project.devices() {
        rows.push(object(
            "device",
            ObjectRef::Device(device.id()),
            device.designation().into(),
            scope(project, device.subsystem()),
        ));
    }
    for cable in project.cables() {
        rows.push(object(
            "cable",
            ObjectRef::Cable(cable.id()),
            cable.designation().into(),
            "Project cable".into(),
        ));
    }
    for conductor in project.conductors() {
        let cable = project
            .conductor_cable(conductor.id())
            .and_then(|id| project.cable(id));
        let mut row = object(
            "wire",
            ObjectRef::Conductor(conductor.id()),
            project
                .wire_number(conductor.id())
                .map_or_else(|| "Unnumbered conductor".into(), |n| format!("Wire {n}")),
            format!(
                "{} → {}{}",
                endpoint(project, conductor.endpoint(End::A)),
                endpoint(project, conductor.endpoint(End::B)),
                cable.map_or_else(String::new, |c| format!(" · {}", c.designation()))
            ),
        );
        row.terms = vec!["wire conductor".into()];
        if let Some(number) = project.wire_number(conductor.id()) {
            row.terms.push(number.into());
        }
        rows.push(row);
    }
    let sheets: BTreeMap<_, _> = project.sheets().iter().map(|s| (s.id, s)).collect();
    for layout in project.drawing_document_layout() {
        for id in layout.sheets {
            let sheet = sheets[&id];
            rows.push(DesignSearchRow {
                category: "sheet",
                target: SearchTarget::Sheet { id: id.to_string() },
                label: format!("{} · {}", sheet.number, sheet.title),
                context: format!("{} · {}", layout.document.number, layout.document.title),
                terms: vec![],
            });
        }
    }
    rows
}
