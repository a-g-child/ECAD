//! Explicit cable structure v1; member coverage and conductive terminations are distinct rows.
use ecad_app::{ConnectionReport, EditError, Session};
use ecad_domain::End;
/// Encode a historical physical snapshot with independent pair/member, screen/member,
/// screen/port and screen/bond rows. Unbonded ports are retained; no fake wires are emitted.
pub fn encode_cable_structure_csv(report: &ConnectionReport) -> String {
    let mut out = String::new();
    crate::connection_csv::row(
        &mut out,
        [
            "format_version",
            "project_id",
            "cable_id",
            "cable_designation",
            "record_kind",
            "structure_id",
            "shield_id",
            "conductor_id",
            "end",
            "terminal_id",
            "device_id",
            "terminal_number",
        ],
    );
    for cable in report.cables() {
        let mut row = |kind: &str,
                       id: String,
                       shield: String,
                       core: String,
                       end: &str,
                       terminal: Option<ecad_domain::TerminalId>| {
            let t = terminal.map(|t| report.terminal(t).expect("captured real bond terminal"));
            crate::connection_csv::row(
                &mut out,
                [
                    "1".into(),
                    report.project_id().to_string(),
                    cable.id.to_string(),
                    cable.designation.clone(),
                    kind.into(),
                    id,
                    shield,
                    core,
                    end.into(),
                    terminal.map(|t| t.to_string()).unwrap_or_default(),
                    t.map(|t| t.device.to_string()).unwrap_or_default(),
                    t.map(|t| t.number.clone()).unwrap_or_default(),
                ],
            );
        };
        for pair in &cable.structure.pairs {
            for core in pair.cores {
                row(
                    "pair_member",
                    pair.id.to_string(),
                    String::new(),
                    core.to_string(),
                    "",
                    None,
                );
            }
        }
        for shield in &cable.structure.shields {
            for core in &shield.cores {
                row(
                    "screen_member",
                    shield.id.to_string(),
                    shield.id.to_string(),
                    core.to_string(),
                    "",
                    None,
                );
            }
            for end in ["a", "b"] {
                row(
                    "screen_port",
                    shield.id.to_string(),
                    shield.id.to_string(),
                    String::new(),
                    end,
                    None,
                );
            }
        }
        for bond in &cable.structure.bonds {
            row(
                "screen_bond",
                bond.id.to_string(),
                bond.shield.to_string(),
                String::new(),
                match bond.end {
                    End::A => "a",
                    End::B => "b",
                },
                Some(bond.terminal),
            );
        }
    }
    out
}
/// Encode only an observation at the exact current project/session revision.
/// # Errors
/// Stale or foreign observations reject, including equal-content undo/reopen.
pub fn encode_current_cable_structure_csv(
    session: &Session,
    report: &ConnectionReport,
) -> Result<String, EditError> {
    if !report.is_current(session) {
        return Err(EditError::StaleRevision {
            expected: report.revision(),
            actual: session.revision(),
        });
    }
    Ok(encode_cable_structure_csv(report))
}
