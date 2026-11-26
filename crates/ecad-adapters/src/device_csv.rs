//! Explicit classified device/terminal inventory, without changing existing wire CSVs.
use ecad_app::{ConnectionReport, EditError, Session};
/// Encode device inventory v1, one row per real terminal or one for a terminal-free device.
/// Includes equipment/junction/splice kind, actual device and terminal identities, exact
/// labels and no inferred part/BOM counts. Historical observations are explicit here.
/// UTF-8, quoted cells and LF records match the other electrical report encoders.
pub fn encode_device_inventory_csv(report: &ConnectionReport) -> String {
    let mut out = String::new();
    crate::connection_csv::row(
        &mut out,
        [
            "format_version",
            "project_id",
            "device_id",
            "device_kind",
            "designation",
            "terminal_id",
            "terminal_number",
        ],
    );
    for device in report.devices() {
        let base = [
            "1".to_owned(),
            report.project_id().to_string(),
            device.id.to_string(),
            device.kind.as_str().into(),
            device.designation.clone(),
        ];
        if device.terminals.is_empty() {
            crate::connection_csv::row(
                &mut out,
                base.into_iter().chain([String::new(), String::new()]),
            );
        } else {
            for id in &device.terminals {
                let terminal = report.terminal(*id).expect("captured real terminal");
                crate::connection_csv::row(
                    &mut out,
                    base.clone()
                        .into_iter()
                        .chain([id.to_string(), terminal.number.clone()]),
                );
            }
        }
    }
    out
}
/// Encode only a still-current classified inventory, without mutating project/history.
/// # Errors
/// Rejects foreign sessions, stale revisions and equal-content undo/reopen observations.
pub fn encode_current_device_inventory_csv(
    session: &Session,
    report: &ConnectionReport,
) -> Result<String, EditError> {
    if !report.is_current(session) {
        return Err(EditError::StaleRevision {
            expected: report.revision(),
            actual: session.revision(),
        });
    }
    Ok(encode_device_inventory_csv(report))
}
