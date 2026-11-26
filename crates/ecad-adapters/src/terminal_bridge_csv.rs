//! Explicit installed-bridge membership v1, separate from wire and fixed-link outputs.
use ecad_app::{ConnectionReport, EditError, Session};
/// Encode one row per actual bridge terminal, in bridge/member identity order.
/// The fixed header identifies format/project/bridge/scope/terminal/device and labels.
/// Historical observations are explicit; current callers use the guarded variant.
pub fn encode_terminal_bridges_csv(report: &ConnectionReport) -> String {
    let mut out = String::new();
    crate::connection_csv::row(
        &mut out,
        [
            "format_version",
            "project_id",
            "terminal_bridge_id",
            "subsystem_id",
            "terminal_id",
            "device_id",
            "device_designation",
            "terminal_number",
        ],
    );
    for b in report.terminal_bridges() {
        for id in &b.terminals {
            let t = report.terminal(*id).expect("captured real terminal");
            let d = report.device(t.device).expect("captured real device");
            crate::connection_csv::row(
                &mut out,
                [
                    "1".into(),
                    report.project_id().to_string(),
                    b.id.to_string(),
                    b.subsystem.map(|s| s.to_string()).unwrap_or_default(),
                    id.to_string(),
                    d.id.to_string(),
                    d.designation.clone(),
                    t.number.clone(),
                ],
            );
        }
    }
    out
}
/// Encode only a report at the exact current project/session revision.
/// # Errors
/// Rejects stale/foreign observations, including equal-content undo and reopen.
pub fn encode_current_terminal_bridges_csv(
    session: &Session,
    report: &ConnectionReport,
) -> Result<String, EditError> {
    if !report.is_current(session) {
        return Err(EditError::StaleRevision {
            expected: report.revision(),
            actual: session.revision(),
        });
    }
    Ok(encode_terminal_bridges_csv(report))
}
