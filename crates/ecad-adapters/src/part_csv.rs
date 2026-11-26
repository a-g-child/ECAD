//! Device occurrence BOM CSV derived from explicit revision-bound selections.
use crate::connection_csv::row;
use ecad_app::{DeviceBomReport, DevicePartStatus, EditError, Session};
/// Encode an explicitly chosen immutable device BOM, including historical snapshots.
/// Stable quoted UTF-8 cells and LF endings; preserves text without spreadsheet interpretation.
/// Device IDs distinguish identical designations; exact part revisions distinguish order codes.
/// This is a device-only inventory, excluding cable assemblies and purchasing information.
pub fn encode_device_bom_csv(report: &DeviceBomReport) -> String {
    let mut out = String::new();
    row(
        &mut out,
        [
            "device_id",
            "subsystem_id",
            "designation",
            "manufacturer",
            "order_code",
            "part_id",
            "part_revision",
            "status",
            "findings",
        ],
    );
    for r in report.rows() {
        let p = r.part.as_ref().map(|p| p.content());
        let status = match r.status {
            DevicePartStatus::Unassigned => "unassigned",
            DevicePartStatus::CheckedDeclarations => "checked_declarations",
            DevicePartStatus::Unverified => "unverified",
        };
        let findings = r
            .findings
            .iter()
            .map(|f| {
                format!(
                    "{:?}:{}:{}",
                    f.code,
                    f.terminal.map(|t| t.to_string()).unwrap_or_default(),
                    f.part_terminal.map(|t| t.to_string()).unwrap_or_default()
                )
            })
            .collect::<Vec<_>>()
            .join(";");
        row(
            &mut out,
            [
                r.device.to_string(),
                r.subsystem.map(|s| s.to_string()).unwrap_or_default(),
                r.designation.clone(),
                p.map(|p| p.manufacturer.clone()).unwrap_or_default(),
                p.map(|p| p.order_code.clone()).unwrap_or_default(),
                p.map(|p| p.reference.definition.to_string())
                    .unwrap_or_default(),
                p.map(|p| p.reference.revision.to_string())
                    .unwrap_or_default(),
                status.into(),
                findings,
            ],
        );
    }
    out
}
/// Encode only a current report; performs no IO or document mutation.
/// # Errors
/// Stale or different-session observations reject even after undo to identical values.
pub fn encode_current_device_bom_csv(
    s: &Session,
    r: &DeviceBomReport,
) -> Result<String, EditError> {
    if !r.is_current(s) {
        return Err(EditError::StaleRevision {
            expected: r.revision(),
            actual: s.revision(),
        });
    }
    Ok(encode_device_bom_csv(r))
}
