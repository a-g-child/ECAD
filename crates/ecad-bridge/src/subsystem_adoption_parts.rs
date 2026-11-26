//! Human-readable source declarations, requirements and explicit maps for electrical revision review.
use ecad_domain::*;
pub(super) fn reference(r: ManufacturerPartRef) -> String {
    format!("{}@{}", r.definition, r.revision)
}
fn capacity(v: Option<u64>, i: Option<u64>) -> String {
    format!(
        "voltage {} mV · current {} mA",
        v.map(|n| n.to_string()).unwrap_or_else(|| "unknown".into()),
        i.map(|n| n.to_string()).unwrap_or_else(|| "unknown".into())
    )
}
fn requirement(role: Option<TerminalRole>, v: Option<u64>, i: Option<u64>) -> String {
    format!(
        "role {} · {}",
        role.map(crate::manufacturer_part_values::role_name)
            .unwrap_or_else(|| "unknown".into()),
        capacity(v, i)
    )
}

fn metadata(m: &str, o: &str, d: &str, s: &str) -> Vec<String> {
    vec![
        format!("Manufacturer: {m}"),
        format!("Order code: {o}"),
        format!("Description: {d}"),
        format!("Source: {s}"),
    ]
}
pub(super) fn device_source(p: &ManufacturerPart) -> Vec<String> {
    let c = p.content();
    let mut rows = metadata(&c.manufacturer, &c.order_code, &c.description, &c.source);
    rows.push(format!("Classification: {:?}", c.kind));
    if let Some(i) = &c.interface {
        rows.push(format!(
            "Interface: {} · {} · {:?}",
            i.family, i.keying, i.gender
        ));
    }
    for t in &c.terminals {
        rows.push(format!(
            "Contact {} · {} · roles {} · {}",
            t.designation,
            t.id,
            t.roles
                .iter()
                .copied()
                .map(crate::manufacturer_part_values::role_name)
                .collect::<Vec<_>>()
                .join(", "),
            capacity(t.max_voltage_mv, t.max_current_ma)
        ));
    }
    rows
}
pub(super) fn cable_source(p: &CablePart) -> Vec<String> {
    let c = p.content();
    let mut rows = metadata(&c.manufacturer, &c.order_code, &c.description, &c.source);
    for t in &c.cores {
        rows.push(format!(
            "Core {} · {} · roles {} · {} · area {} mm²",
            t.designation,
            t.id,
            t.roles
                .iter()
                .copied()
                .map(crate::manufacturer_part_values::role_name)
                .collect::<Vec<_>>()
                .join(", "),
            capacity(t.max_voltage_mv, t.max_current_ma),
            t.nominal_area
                .map(|a| a.format_mm2())
                .unwrap_or_else(|| "unknown".into())
        ));
    }
    match &c.construction {
        None => rows.push("Pair/screen construction unknown".into()),
        Some(c) => {
            rows.push("Complete pair/screen declaration".into());
            for [a, b] in &c.pairs {
                rows.push(format!("Pair: {a} ↔ {b}"));
            }
            for (i, s) in c.screens.iter().enumerate() {
                rows.push(format!(
                    "Screen layer {}: {}",
                    i + 1,
                    s.iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
        }
    }
    rows
}
pub(super) fn device_state(s: &DevicePartState) -> Vec<String> {
    let mut rows = vec![format!(
        "Required classification: {}",
        s.requirements
            .kind
            .map(|v| format!("{v:?}"))
            .unwrap_or_else(|| "unknown".into())
    )];
    if let Some(i) = &s.requirements.interface {
        rows.push(format!(
            "Required interface: {} · {} · {:?}",
            i.family, i.keying, i.gender
        ));
    }
    for (t, r) in &s.requirements.terminals {
        rows.push(format!(
            "Terminal requirement {t}: {}",
            requirement(r.role, r.voltage_mv, r.current_ma)
        ));
    }
    if let Some(a) = &s.assignment {
        rows.push(format!(
            "Selected part: {} · accept unverified: {}",
            reference(a.part),
            a.allow_unverified
        ));
        for (c, t) in &a.terminals {
            rows.push(format!(
                "Contact {c} → {}",
                t.map(|t| t.to_string())
                    .unwrap_or_else(|| "Spare contact".into())
            ));
        }
    } else {
        rows.push("Unassigned · independent requirements retained".into());
    }
    rows
}
pub(super) fn cable_state(s: &CablePartState) -> Vec<String> {
    let mut rows = vec![];
    for (c, r) in &s.requirements {
        rows.push(format!(
            "Core requirement {c}: {}",
            requirement(r.role, r.voltage_mv, r.current_ma)
        ));
    }
    if let Some(a) = &s.assignment {
        rows.push(format!(
            "Selected cable part: {} · accept unverified: {}",
            reference(a.part),
            a.allow_unverified
        ));
        for (c, t) in &a.cores {
            rows.push(format!("Part core {c} → real conductor {t}"));
        }
    } else {
        rows.push("Unassigned · independent requirements retained".into());
    }
    rows
}
