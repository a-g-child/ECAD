//! Explicit current/historical cable assembly inventory and real-core mapping CSV.
use crate::connection_csv::row;
use ecad_app::{CableBomReport, CablePartStatus, EditError, Session};
use ecad_domain::*;
fn status(s: CablePartStatus) -> &'static str {
    match s {
        CablePartStatus::Unassigned => "unassigned",
        CablePartStatus::CheckedDeclarations => "checked_declarations",
        CablePartStatus::Unverified => "unverified",
    }
}
fn endpoint(e: CableEndpoint) -> [String; 2] {
    match e {
        CableEndpoint::Device(id) => ["device".into(), id.to_string()],
        CableEndpoint::Subsystem(id) => ["subsystem".into(), id.to_string()],
    }
}
/// Encode an explicitly selected immutable cable BOM, including historical snapshots.
/// Rows count assemblies, retain empty/unassigned cables and exclude drawing/source copies.
/// Quoted UTF-8 cells and LF endings preserve literal strings without spreadsheet interpretation.
pub fn encode_cable_bom_csv(r: &CableBomReport) -> String {
    let mut out = String::new();
    row(
        &mut out,
        [
            "cable_id",
            "designation",
            "end_a_kind",
            "end_a_id",
            "end_b_kind",
            "end_b_id",
            "core_count",
            "manufacturer",
            "order_code",
            "part_id",
            "part_revision",
            "status",
            "findings",
        ],
    );
    for c in r.rows() {
        let p = c.part.as_ref().map(|p| p.content());
        let [ak, a] = endpoint(c.endpoints[0]);
        let [bk, b] = endpoint(c.endpoints[1]);
        let findings = c
            .findings
            .iter()
            .map(|f| {
                format!(
                    "{:?}:{}:{}",
                    f.code,
                    f.conductor.map(|id| id.to_string()).unwrap_or_default(),
                    f.part_core.map(|id| id.to_string()).unwrap_or_default()
                )
            })
            .collect::<Vec<_>>()
            .join(";");
        row(
            &mut out,
            [
                c.cable.to_string(),
                c.designation.clone(),
                ak,
                a,
                bk,
                b,
                c.cores.len().to_string(),
                p.map(|p| p.manufacturer.clone()).unwrap_or_default(),
                p.map(|p| p.order_code.clone()).unwrap_or_default(),
                p.map(|p| p.reference.definition.to_string())
                    .unwrap_or_default(),
                p.map(|p| p.reference.revision.to_string())
                    .unwrap_or_default(),
                status(c.status).into(),
                findings,
            ],
        );
    }
    out
}
/// Encode real cable cores and explicit part-core mappings from an identified snapshot.
/// A labelled empty_cable placeholder retains empty generic assemblies without inventing a core.
/// Both ends, free-ended spares and exact square-micrometre area remain explicit.
/// Every mapped row carries its exact part revision and the owning assembly status.
pub fn encode_cable_part_cores_csv(r: &CableBomReport) -> String {
    let mut out = String::new();
    row(
        &mut out,
        [
            "row_kind",
            "cable_id",
            "designation",
            "conductor_id",
            "end_a_terminal",
            "end_b_terminal",
            "core_mark",
            "nominal_area_um2",
            "part_id",
            "part_revision",
            "part_core_id",
            "part_core_designation",
            "part_nominal_area_um2",
            "assembly_status",
        ],
    );
    for c in r.rows() {
        if c.cores.is_empty() {
            row(
                &mut out,
                [
                    "empty_cable".into(),
                    c.cable.to_string(),
                    c.designation.clone(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    status(c.status).into(),
                ],
            );
        }
        for real in &c.cores {
            let part_id = c.state.assignment.as_ref().and_then(|a| {
                a.cores
                    .iter()
                    .find_map(|(p, id)| (*id == real.id).then_some(*p))
            });
            let declared = c
                .part
                .as_ref()
                .and_then(|p| p.content().cores.iter().find(|p| Some(p.id) == part_id));
            row(
                &mut out,
                [
                    "core".into(),
                    c.cable.to_string(),
                    c.designation.clone(),
                    real.id.to_string(),
                    real.endpoints[0]
                        .map(|id| id.to_string())
                        .unwrap_or_default(),
                    real.endpoints[1]
                        .map(|id| id.to_string())
                        .unwrap_or_default(),
                    real.physical
                        .core_mark
                        .as_ref()
                        .map(|m| m.as_str().to_owned())
                        .unwrap_or_default(),
                    real.physical
                        .nominal_area
                        .map(|a| a.square_micrometres().to_string())
                        .unwrap_or_default(),
                    c.part
                        .as_ref()
                        .map(|p| p.reference().definition.to_string())
                        .unwrap_or_default(),
                    c.part
                        .as_ref()
                        .map(|p| p.reference().revision.to_string())
                        .unwrap_or_default(),
                    part_id.map(|id| id.to_string()).unwrap_or_default(),
                    declared.map(|c| c.designation.clone()).unwrap_or_default(),
                    declared
                        .and_then(|c| c.nominal_area)
                        .map(|a| a.square_micrometres().to_string())
                        .unwrap_or_default(),
                    status(c.status).into(),
                ],
            );
        }
    }
    out
}
fn current(s: &Session, r: &CableBomReport) -> Result<(), EditError> {
    if !r.is_current(s) {
        return Err(EditError::StaleRevision {
            expected: r.revision(),
            actual: s.revision(),
        });
    }
    Ok(())
}
/// Encode only a current cable assembly report; performs no file IO.
/// # Errors
/// Stale or different-session observations reject even after undo to equal values.
pub fn encode_current_cable_bom_csv(s: &Session, r: &CableBomReport) -> Result<String, EditError> {
    current(s, r)?;
    Ok(encode_cable_bom_csv(r))
}
/// Encode only current real-core mapping values; performs no file IO.
/// # Errors
/// Stale or different-session observations reject, including after reopening.
pub fn encode_current_cable_part_cores_csv(
    s: &Session,
    r: &CableBomReport,
) -> Result<String, EditError> {
    current(s, r)?;
    Ok(encode_cable_part_cores_csv(r))
}
