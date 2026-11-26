//! Explicit actual-occurrence BOM projections; drawing copies and unused source bodies add no rows.
use crate::dto::{Target, Token};
use ecad_app::*;
use ecad_domain::*;
#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct BomRow {
    pub project_handle: String,
    pub revision: Token,
    pub kind: &'static str,
    pub rows: Vec<OccurrenceRow>,
    pub quantities: Vec<QuantityRow>,
}
#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct OccurrenceRow {
    pub target: Target,
    pub designation: String,
    pub scope: String,
    pub manufacturer: String,
    pub order_code: String,
    pub source: String,
    pub status: &'static str,
    pub details: Vec<String>,
}
#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct QuantityRow {
    pub source: String,
    pub manufacturer: String,
    pub order_code: String,
    pub count: String,
}
fn source(r: ManufacturerPartRef) -> String {
    format!("{}@{}", r.definition, r.revision)
}
pub(crate) fn project(p: &Project, report: &BomReport, handle: &str) -> BomRow {
    let (kind, revision, rows, quantities) = match report {
        BomReport::Devices(r) => {
            let rows = r
                .rows()
                .iter()
                .map(|r| {
                    let part = r.part.as_ref().map(|p| p.content());
                    let mut details: Vec<_> = r
                        .findings
                        .iter()
                        .map(|f| {
                            let text = crate::manufacturer_part_values::finding(f.clone()).message;
                            format!(
                                "{} · real terminal {} · part contact {}",
                                text,
                                f.terminal
                                    .map_or_else(|| "item".into(), |id| id.to_string()),
                                f.part_terminal
                                    .map_or_else(|| "item".into(), |id| id.to_string())
                            )
                        })
                        .collect();
                    if let Some(a) = &r.state.assignment {
                        for (contact, terminal) in &a.terminals {
                            details.push(format!(
                                "Part contact {} → {}",
                                contact,
                                terminal.map_or_else(
                                    || "Spare contact".into(),
                                    |id| format!("Real terminal {id}")
                                )
                            ));
                        }
                    } else {
                        details.push("Generic equipment · no manufacturer part assigned".into());
                    }
                    OccurrenceRow {
                        target: ObjectRef::Device(r.device).into(),
                        designation: r.designation.clone(),
                        scope: r
                            .subsystem
                            .and_then(|id| {
                                p.subsystem(id).map(|s| format!("{} · {}", s.name(), id))
                            })
                            .unwrap_or_else(|| "Project root".into()),
                        manufacturer: part.map_or_else(String::new, |p| p.manufacturer.clone()),
                        order_code: part.map_or_else(String::new, |p| p.order_code.clone()),
                        source: part.map_or_else(String::new, |p| source(p.reference)),
                        status: match r.status {
                            DevicePartStatus::Unassigned => "Unassigned",
                            DevicePartStatus::CheckedDeclarations => "Checked declarations",
                            DevicePartStatus::Unverified => "Unverified",
                        },
                        details,
                    }
                })
                .collect();
            let quantities = r
                .quantities()
                .into_iter()
                .map(|(key, count)| {
                    let part = p.manufacturer_part(key).expect("captured part").content();
                    QuantityRow {
                        source: source(key),
                        manufacturer: part.manufacturer.clone(),
                        order_code: part.order_code.clone(),
                        count: count.to_string(),
                    }
                })
                .collect();
            ("devices", r.revision(), rows, quantities)
        }
        BomReport::Cables(r) => {
            let rows = r
                .rows()
                .iter()
                .map(|r| {
                    let part = r.part.as_ref().map(|p| p.content());
                    let mut details: Vec<_> = r
                        .findings
                        .iter()
                        .map(|f| {
                            let text = crate::cable_part_values::finding(f.clone()).message;
                            format!(
                                "{} · real core {} · part core {}",
                                text,
                                f.conductor
                                    .map_or_else(|| "assembly".into(), |id| id.to_string()),
                                f.part_core
                                    .map_or_else(|| "assembly".into(), |id| id.to_string())
                            )
                        })
                        .collect();
                    for c in &r.cores {
                        let endpoint = |t: Option<TerminalId>| {
                            t.map_or_else(|| "Free end".into(), |id| format!("Terminal {id}"))
                        };
                        let mapped = r
                            .state
                            .assignment
                            .as_ref()
                            .and_then(|a| a.cores.iter().find(|(_, real)| **real == c.id))
                            .map_or_else(
                                || "No part core assigned".into(),
                                |(id, _)| format!("Part core {id}"),
                            );
                        details.push(format!(
                            "Real core {} · wire {} · {} → {} · {}",
                            c.id,
                            c.wire_number.as_deref().unwrap_or("Unnumbered"),
                            endpoint(c.endpoints[0]),
                            endpoint(c.endpoints[1]),
                            mapped
                        ));
                    }
                    if r.cores.is_empty() {
                        details.push("Empty cable assembly · no real cores".into());
                    }
                    OccurrenceRow {
                        target: ObjectRef::Cable(r.cable).into(),
                        designation: r.designation.clone(),
                        scope: format!("{} real core(s)", r.cores.len()),
                        manufacturer: part.map_or_else(String::new, |p| p.manufacturer.clone()),
                        order_code: part.map_or_else(String::new, |p| p.order_code.clone()),
                        source: part.map_or_else(String::new, |p| source(p.reference)),
                        status: match r.status {
                            CablePartStatus::Unassigned => "Unassigned",
                            CablePartStatus::CheckedDeclarations => "Checked declarations",
                            CablePartStatus::Unverified => "Unverified",
                        },
                        details,
                    }
                })
                .collect();
            let quantities = r
                .quantities()
                .into_iter()
                .map(|(key, count)| {
                    let part = p.cable_part(key).expect("captured part").content();
                    QuantityRow {
                        source: source(key),
                        manufacturer: part.manufacturer.clone(),
                        order_code: part.order_code.clone(),
                        count: count.to_string(),
                    }
                })
                .collect();
            ("cables", r.revision(), rows, quantities)
        }
    };
    BomRow {
        project_handle: handle.into(),
        revision: revision.into(),
        kind,
        rows,
        quantities,
    }
}
