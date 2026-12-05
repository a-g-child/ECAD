//! Retained review and editor guards run before request-specific routing.
use super::*;
impl DesktopBridge {
    pub(super) fn guard_request(&self, request: &Request) -> Result<(), BridgeError> {
        if matches!(
            request,
            Request::LoadUserDefaults {} | Request::SaveUserDefaults { .. }
        ) {
            return Ok(());
        }
        if self.line_tool.is_some()
            && !matches!(
                request,
                Request::PreviewLineModification { .. }
                    | Request::CommitLineModification { .. }
                    | Request::Snapshot {}
                    | Request::Action { .. }
                    | Request::Key { .. }
                    | Request::DrawingActions { .. }
                    | Request::Inspect { .. }
            )
        {
            return Err(BridgeError::new(
                "line",
                "Finish or cancel the active line tool.",
            ));
        }
        if (self.manufacturer_library.pending || self.manufacturer_library.mapping_pending)
            && !matches!(
                request,
                Request::SymbolLibrary {
                    request: crate::SymbolLibraryRequest::Query {}
                } | Request::ManufacturerLibrary { .. }
                    | Request::ImportPicture { .. }
                    | Request::Snapshot {}
                    | Request::Action { .. }
                    | Request::Key { .. }
                    | Request::DrawingActions { .. }
                    | Request::Inspect { .. }
            )
        {
            return Err(BridgeError::new(
                "manufacturer_library",
                "Publish or revert manufacturer library fields first",
            ));
        }
        if self.cable_library.pending
            && !matches!(
                request,
                Request::CableLibrary { .. }
                    | Request::ImportPicture { .. }
                    | Request::Snapshot {}
                    | Request::Action { .. }
                    | Request::Key { .. }
                    | Request::DrawingActions { .. }
                    | Request::Inspect { .. }
            )
        {
            return Err(BridgeError::new(
                "cable_library",
                "Save or revert pending cable library fields first",
            ));
        }
        if matches!(request, Request::OwnershipCancel { .. }) {
            return Ok(());
        }
        if self.route_cut_review.is_some()
            && !matches!(
                request,
                Request::CommitRouteCut { .. }
                    | Request::Snapshot {}
                    | Request::Action { .. }
                    | Request::Key { .. }
                    | Request::DrawingActions { .. }
                    | Request::Inspect { .. }
            )
        {
            return Err(BridgeError::new(
                "route_cut",
                "Finish or cancel the wire cut review first",
            ));
        }
        self.guard_connection_label_request(request)?;
        self.guard_sheet_entry_request(request)?;
        self.guard_template_review_request(request)?;
        self.guard_termination_request(request)?;
        if self.hierarchy_review.is_some()
            && !matches!(
                request,
                Request::Hierarchy { .. }
                    | Request::Snapshot {}
                    | Request::Action { .. }
                    | Request::Key { .. }
                    | Request::DrawingActions { .. }
                    | Request::Inspect { .. }
            )
        {
            return Err(BridgeError::new(
                "hierarchy",
                "Finish or cancel hierarchy review first",
            ));
        }
        self.guard_cable_request(request)?;
        self.guard_numbering_request(request)?;
        self.guard_junction_request(request)?;
        self.guard_terminal_bridge_request(request)?;
        if self.inspector_pending.is_some()
            && !matches!(
                request,
                Request::InspectorPending { .. }
                    | Request::SymbolLibrary {
                        request: crate::SymbolLibraryRequest::Query {}
                    }
                    | Request::DrawingActions { .. }
                    | Request::EditProperties { .. }
                    | Request::Snapshot {}
                    | Request::Inspect { .. }
                    | Request::ImportPicture { .. }
                    | Request::Action { .. }
                    | Request::Key { .. }
            )
        {
            self.require_no_inspector()?;
        }
        if self.templates.active
            && !matches!(
                request,
                Request::ActivateEditor { .. }
                    | Request::SymbolLibrary { .. }
                    | Request::CableLibrary { .. }
                    | Request::Action { .. }
                    | Request::Key { .. }
                    | Request::Snapshot {}
                    | Request::ImportPicture { .. }
                    | Request::TemplateOperation { .. }
                    | Request::TemplatePending { .. }
                    | Request::TemplateActions { .. }
                    | Request::TemplateTablePreview { .. }
                    | Request::TemplateTableCommit { .. }
            )
        {
            return Err(BridgeError::new(
                "template",
                "Return to the project drawing before using project tools",
            ));
        }
        if self.symbols.active
            && !matches!(
                request,
                Request::Snapshot {}
                    | Request::Action { .. }
                    | Request::Key { .. }
                    | Request::ActivateEditor { .. }
                    | Request::SymbolLibrary { .. }
                    | Request::CableLibrary { .. }
                    | Request::SymbolEdit { .. }
                    | Request::SymbolPending { .. }
                    | Request::SymbolPreview { .. }
                    | Request::SymbolActions { .. }
                    | Request::CommitSymbolPrimitive { .. }
            )
        {
            return Err(BridgeError::new(
                "symbol",
                "Return to the project drawing first",
            ));
        }
        self.guard_manufacturer_part_request(request)?;
        self.guard_subsystem_adoption_request(request)?;
        self.guard_cable_part_request(request)?;
        Ok(())
    }
}
