//! Captured current-value report exports; no filesystem paths enter web requests.
use crate::report_export_snapshot::ExportSnapshot;
use crate::{BridgeError, DesktopBridge, Response};
use serde::Serialize;
use std::path::Path;

pub(crate) struct PendingWireExport {
    token: String,
    report: ExportSnapshot,
    format: WireListFormat,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct WireExportRow {
    pub token: String,
    pub filename: String,
    /// Present only after a fresh, one-shot completion; browser hosts download these bytes.
    pub csv: Option<String>,
}
impl DesktopBridge {
    pub(crate) fn prepare_wire_export(
        &mut self,
        format: WireListFormat,
    ) -> Result<Response, BridgeError> {
        self.report_export_serial = self
            .report_export_serial
            .checked_add(1)
            .ok_or_else(|| BridgeError::new("export", "Export counter exhausted"))?;
        let r = self.document.session().revision();
        let token = format!(
            "{}:{}:{}",
            r.epoch().get(),
            r.get(),
            self.report_export_serial
        );
        self.report_export = Some(PendingWireExport {
            token: token.clone(),
            report: ExportSnapshot::capture(self.document.session(), format)?,
            format,
        });
        Ok(Response {
            request: Some("export_wire_list".into()),
            wire_export: Some(WireExportRow {
                token,
                filename: filename(format).into(),
                csv: None,
            }),
            ..Response::default()
        })
    }
    pub(crate) fn finish_wire_export(
        &mut self,
        token: &str,
        cancel: bool,
    ) -> Result<Response, BridgeError> {
        let pending = self
            .report_export
            .as_ref()
            .filter(|p| p.token == token)
            .ok_or_else(|| {
                BridgeError::new(
                    "export",
                    "This export was cancelled or replaced. Export again",
                )
            })?;
        if cancel {
            let label = match pending.format {
                WireListFormat::DeviceBom => "Device BOM export cancelled",
                WireListFormat::CableBom => "Cable BOM export cancelled",
                WireListFormat::CableCores => "Cable core mapping export cancelled",
                WireListFormat::Devices => "Device inventory export cancelled",
                WireListFormat::Bridges => "Terminal bridge export cancelled",
                WireListFormat::Structure => "Cable structure export cancelled",
                _ => "Wire-list export cancelled",
            };
            self.report_export = None;
            return Ok(Response {
                message: Some(label.into()),
                ..Response::default()
            });
        }
        self.require_no_inspector()?;
        let session = self.document.session();
        let report = &pending.report;
        let csv = report.encode(session, pending.format)?;
        let result = Response {
            wire_export: Some(WireExportRow {
                token: token.into(),
                filename: filename(pending.format).into(),
                csv: Some(csv),
            }),
            ..Response::default()
        };
        self.report_export = None;
        Ok(result)
    }
    pub(crate) fn check_csv_destination(&self, path: &Path) -> Result<(), BridgeError> {
        if let Some(project) = self.project_path() {
            let same = path == project
                || path
                    .canonicalize()
                    .ok()
                    .zip(project.canonicalize().ok())
                    .is_some_and(|(a, b)| a == b);
            if same {
                return Err(BridgeError::new(
                    "export",
                    "Choose an output file separate from the project",
                ));
            }
        }
        Ok(())
    }
}

impl crate::WindowBridge {
    /// Return the retained format's native chooser filename for the current main client.
    /// # Errors
    /// Rejects replaced clients, replaced tokens and stale report observations before opening a chooser.
    pub fn wire_list_export_filename(
        &self,
        client: &str,
        token: &str,
    ) -> Result<&'static str, BridgeError> {
        self.validate_client(crate::WindowRole::Main, client)?;
        let pending = self
            .controller()
            .report_export
            .as_ref()
            .filter(|p| {
                p.token == token && p.report.is_current(self.controller().document.session())
            })
            .ok_or_else(|| {
                BridgeError::new(
                    "stale",
                    "Export the report again before choosing a destination",
                )
            })?;
        Ok(filename(pending.format))
    }

    /// Finish a native CSV chooser under the same host lock and monotonic input stream.
    /// `None` cancels. The native host supplies the path; web requests cannot write files.
    /// # Errors
    /// Rejects replaced clients/reports, stale project revisions, project destinations or IO
    /// failures. Project data, history, save binding and checkpoint remain unchanged.
    pub fn complete_wire_list_export(
        &mut self,
        client: &str,
        token: &str,
        path: Option<&Path>,
    ) -> Result<crate::WindowReply, BridgeError> {
        self.validate_client(crate::WindowRole::Main, client)?;
        if let Some(path) = path {
            self.controller().check_csv_destination(path)?;
        }
        let input = self
            .controller()
            .last_input
            .checked_add(1)
            .ok_or_else(|| BridgeError::new("input", "Host input counter exhausted"))?
            .to_string();
        let mut reply = self.controller_mut().handle(crate::Request::ReportExport {
            token: token.into(),
            cancel: path.is_none(),
            input,
        })?;
        if let Some(path) = path {
            let export = reply
                .wire_export
                .take()
                .ok_or_else(|| BridgeError::new("export", "No current CSV to export"))?;
            let label = match export.filename.as_str() {
                "device-bom.csv" => "Device BOM exported",
                "cable-bom.csv" => "Cable BOM exported",
                "cable-core-mapping.csv" => "Cable core mapping exported",
                "device-inventory.csv" => "Device inventory exported",
                "cable-structure.csv" => "Cable structure exported",
                "terminal-bridges.csv" => "Terminal bridges exported",
                _ => "Wire list exported",
            };
            let csv = export
                .csv
                .ok_or_else(|| BridgeError::new("export", "No current CSV to export"))?;
            ecad_adapters::write_connection_csv(path, &csv)
                .map_err(|e| BridgeError::new("export", e))?;
            reply.message = Some(label.into());
        }
        self.lifecycle_reply(reply)
    }
}

#[derive(Clone, Copy)]
pub(crate) enum WireListFormat {
    DeviceBom,
    CableBom,
    CableCores,
    Legacy,
    Numbered,
    Physical,
    Devices,
    Bridges,
    Structure,
}
fn filename(format: WireListFormat) -> &'static str {
    match format {
        WireListFormat::DeviceBom => "device-bom.csv",
        WireListFormat::CableBom => "cable-bom.csv",
        WireListFormat::CableCores => "cable-core-mapping.csv",
        WireListFormat::Bridges => "terminal-bridges.csv",
        WireListFormat::Structure => "cable-structure.csv",
        WireListFormat::Devices => "device-inventory.csv",
        WireListFormat::Legacy => "wire-list.csv",
        WireListFormat::Numbered => "wire-list-with-numbers.csv",
        WireListFormat::Physical => "wire-list-with-physical-fields.csv",
    }
}
