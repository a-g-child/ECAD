//! Native lifecycle protection for transient sheet-entry text before a closed paper preview exists.
use crate::{controller::DesktopBridge, dto::*};
use ecad_app::{ActionParameters, Revision};
use ecad_domain::SheetId;
/// One explicit transient sheet target; literals remain in the frontend until preview validation.
pub(crate) struct PendingSheetEntries {
    pub revision: Revision,
    pub sheet: SheetId,
    pub token: String,
}
impl DesktopBridge {
    pub(crate) fn mark_sheet_entries(
        &mut self,
        captured: serde_json::Value,
        sheet: String,
    ) -> Result<Response, BridgeError> {
        let context = self.context(captured)?;
        self.require_no_inspector()?;
        if self.has_active_tools() || self.templates.active || self.symbols.active {
            return Err(BridgeError::new(
                "sheet_entries",
                "Finish or cancel the active editor operation first",
            ));
        }
        let sheet = sheet
            .parse()
            .map_err(|e| BridgeError::new("sheet_entries", e))?;
        let revision = context.revision.expect("project context");
        if self
            .sheet_tool
            .entry_pending
            .as_ref()
            .is_some_and(|p| p.sheet != sheet || p.revision != revision)
        {
            return Err(BridgeError::new(
                "sheet_entries",
                "Sheet entries belong to another captured sheet",
            ));
        }
        let token = ecad_adapters::RandomIds::sheet()
            .map_err(|e| BridgeError::new("sheet_entries", e))?
            .to_string();
        self.sheet_tool.preview = None;
        self.sheet_tool.entry_pending = Some(PendingSheetEntries {
            revision,
            sheet,
            token: token.clone(),
        });
        Ok(Response {
            sheet_entry_pending: Some(token),
            ..Default::default()
        })
    }
    pub(crate) fn guard_sheet_entry_request(&self, request: &Request) -> Result<(), BridgeError> {
        if self.sheet_tool.entry_pending.is_some()
            && !matches!(
                request,
                Request::SheetEntryPending { .. }
                    | Request::Snapshot {}
                    | Request::Action { .. }
                    | Request::Key { .. }
                    | Request::DrawingActions { .. }
                    | Request::Inspect { .. }
                    | Request::PreviewSheet { .. }
                    | Request::CommitSheet { .. }
                    | Request::CancelSheet { .. }
                    | Request::SavedTemplates { .. }
            )
        {
            return Err(BridgeError::new(
                "sheet_entries",
                "Complete or cancel the sheet entries first",
            ));
        }
        Ok(())
    }
    pub(crate) fn guard_sheet_entry_action(
        &self,
        action: &str,
        parameters: &ActionParameters,
    ) -> Result<(), BridgeError> {
        if self.sheet_tool.entry_pending.is_some()
            && !(action == "drawing.sheets.edit"
                && matches!(parameters, ActionParameters::SheetPreview(_)))
        {
            return Err(BridgeError::new(
                "sheet_entries",
                "Preview and apply the sheet entries, or cancel the sheet dialog first",
            ));
        }
        Ok(())
    }
}
