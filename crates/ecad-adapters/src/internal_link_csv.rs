//! Explicit fixed-link membership export, separate from all existing wire-list formats.
use ecad_app::{ConnectionReport, EditError, Session};

/// Encode fixed-link membership v1: one row per declared terminal, in identity order.
///
/// The header is `format_version,project_id,device_id,internal_link_id,terminal_id`.
/// Every cell is quoted, records use LF, and IDs use canonical hexadecimal text.
/// Empty reports contain only the header. This explicit historical encoder does no IO;
/// ordinary current-value consumers should use [`encode_current_internal_links_csv`].
pub fn encode_internal_links_csv(report: &ConnectionReport) -> String {
    let mut output = String::from(
        "\"format_version\",\"project_id\",\"device_id\",\"internal_link_id\",\"terminal_id\"\n",
    );
    for link in report.internal_links() {
        for terminal in &link.terminals {
            output.push_str(&format!(
                "\"1\",\"{}\",\"{}\",\"{}\",\"{}\"\n",
                report.project_id(),
                link.device,
                link.id,
                terminal
            ));
        }
    }
    output
}
/// Encode a current fixed-link observation, rejecting stale or foreign sessions.
/// # Errors
/// Reports the original and actual revisions without changing document state.
pub fn encode_current_internal_links_csv(
    session: &Session,
    report: &ConnectionReport,
) -> Result<String, EditError> {
    if !report.is_current(session) {
        return Err(EditError::StaleRevision {
            expected: report.revision(),
            actual: session.revision(),
        });
    }
    Ok(encode_internal_links_csv(report))
}
