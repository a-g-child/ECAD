//! Shared replay checks for bridge requests before any request-specific effects.
use super::*;
impl DesktopBridge {
    pub(super) fn track_request_input(&mut self, request: &Request) -> Result<(), BridgeError> {
        if let Request::SubsystemAdoption {
            request:
                crate::SubsystemAdoptionRequest::Commit { input, .. }
                | crate::SubsystemAdoptionRequest::Cancel { input, .. },
        } = request
        {
            let id = input_id(input)?.get();
            if id <= self.last_input {
                return Err(BridgeError::new("replayed", "Input was already handled"));
            }
            self.last_input = id;
        }
        if let Request::CableParts {
            request:
                crate::CablePartRequest::Commit { input, .. }
                | crate::CablePartRequest::Cancel { input, .. },
        } = request
        {
            let id = input_id(input)?.get();
            if id <= self.last_input {
                return Err(BridgeError::new("replayed", "Input was already handled"));
            }
            self.last_input = id;
        }
        if let Request::ManufacturerParts {
            request:
                crate::ManufacturerPartRequest::Commit { input, .. }
                | crate::ManufacturerPartRequest::Cancel { input, .. },
        } = request
        {
            let id = input_id(input)?.get();
            if id <= self.last_input {
                return Err(BridgeError::new("replayed", "Input was already handled"));
            }
            self.last_input = id;
        }
        if let Request::ConnectionLabels {
            request:
                crate::ConnectionLabelRequest::Commit { input, .. }
                | crate::ConnectionLabelRequest::Cancel { input, .. },
        } = request
        {
            let id = input_id(input)?.get();
            if id <= self.last_input {
                return Err(BridgeError::new("replayed", "Input was already handled"));
            }
            self.last_input = id;
        }
        if let Request::Hierarchy {
            request:
                crate::HierarchyRequest::Commit { input, .. }
                | crate::HierarchyRequest::Cancel { input, .. }
                | crate::HierarchyRequest::Follow { input, .. },
        } = request
        {
            let id = input_id(input)?.get();
            if id <= self.last_input {
                return Err(BridgeError::new("replayed", "Input was already handled"));
            }
            self.last_input = id;
        }
        if let Request::TerminalBridges {
            request:
                crate::TerminalBridgeRequest::Commit { input, .. }
                | crate::TerminalBridgeRequest::Cancel { input, .. },
        } = request
        {
            let id = input_id(input)?.get();
            if id <= self.last_input {
                return Err(BridgeError::new("replayed", "Input was already handled"));
            }
            self.last_input = id;
        }
        if let Request::Junction {
            request:
                crate::JunctionRequest::Commit { input, .. }
                | crate::JunctionRequest::Cancel { input, .. },
        } = request
        {
            let id = input_id(input)?.get();
            if id <= self.last_input {
                return Err(BridgeError::new("replayed", "Input was already handled"));
            }
            self.last_input = id;
        }
        if let Request::WireNumbering {
            request:
                crate::WireNumberingRequest::Commit { input, .. }
                | crate::WireNumberingRequest::Cancel { input, .. },
        } = request
        {
            let id = input_id(input)?.get();
            if id <= self.last_input {
                return Err(BridgeError::new("replayed", "Input was already handled"));
            }
            self.last_input = id;
        }
        if let Request::Cables {
            request:
                crate::CableRequest::Commit { input, .. } | crate::CableRequest::Cancel { input, .. },
        } = request
        {
            let id = input_id(input)?.get();
            if id <= self.last_input {
                return Err(BridgeError::new("replayed", "Input was already handled"));
            }
            self.last_input = id;
        }
        if let Request::Termination {
            request:
                crate::TerminationRequest::Commit { input, .. }
                | crate::TerminationRequest::Cancel { input, .. },
        } = request
        {
            let id = input_id(input)?.get();
            if id <= self.last_input {
                return Err(BridgeError::new("replayed", "Input was already handled"));
            }
            self.last_input = id;
        }
        if let Request::ManufacturerLibrary {
            request:
                crate::ManufacturerLibraryRequest::MappingPending { input, .. }
                | crate::ManufacturerLibraryRequest::Mutate { input, .. }
                | crate::ManufacturerLibraryRequest::Pending { input, .. },
        } = request
        {
            let id = input_id(input)?.get();
            if id <= self.last_input {
                return Err(BridgeError::new("replayed", "Input was already handled"));
            }
            self.last_input = id;
        }
        if let Request::CableLibrary {
            request:
                crate::CableLibraryRequest::Mutate { input, .. }
                | crate::CableLibraryRequest::Pending { input, .. },
        } = request
        {
            let id = input_id(input)?.get();
            if id <= self.last_input {
                return Err(BridgeError::new("replayed", "Input was already handled"));
            }
            self.last_input = id;
        }
        if let Request::SymbolLibrary {
            request:
                crate::SymbolLibraryRequest::Mutate { input, .. }
                | crate::SymbolLibraryRequest::Pending { input, .. },
        } = request
        {
            let id = input_id(input)?.get();
            if id <= self.last_input {
                return Err(BridgeError::new("replayed", "Input was already handled"));
            }
            self.last_input = id;
        }
        if let Request::SymbolAdoption {
            request: crate::SymbolAdoptionRequest::Commit { input, .. },
        } = request
        {
            let id = input_id(input)?.get();
            if id <= self.last_input {
                return Err(BridgeError::new("replayed", "Input was already handled"));
            }
            self.last_input = id;
        }
        if let Request::TemplateAdoption {
            request:
                crate::TemplateAdoptionRequest::Commit { input, .. }
                | crate::TemplateAdoptionRequest::Cancel { input, .. },
        } = request
        {
            let id = input_id(input)?.get();
            if id <= self.last_input {
                return Err(BridgeError::new("replayed", "Input was already handled"));
            }
            self.last_input = id;
        }
        if let Request::RouteSegment {
            request: crate::RouteSegmentRequest::Commit { input, .. },
        }
        | Request::Wire {
            request: crate::WireRequest::Commit { input, .. },
        }
        | Request::CommitRouteCut { input, .. }
        | Request::OwnershipCommit { input, .. }
        | Request::OwnershipCancel { input, .. }
        | Request::ReportExport { input, .. }
        | Request::ActivateEditor { input, .. }
        | Request::TemplateTablePreview { input, .. }
        | Request::TemplateTableCommit { input, .. }
        | Request::TemplateOperation { input, .. }
        | Request::TemplatePending { input, .. }
        | Request::SheetEntryPending { input, .. }
        | Request::NewProject { input, .. }
        | Request::SymbolEdit { input, .. }
        | Request::CommitSymbolPrimitive { input, .. }
        | Request::SymbolPending { input, .. }
        | Request::InspectorPending { input, .. }
        | Request::EditProperties { input, .. }
        | Request::ConnectorEdit { input, .. }
        | Request::PlaceSymbol { input, .. }
        | Request::EditPicture { input, .. }
        | Request::LocateRepresentation { input, .. }
        | Request::Action { input, .. }
        | Request::Key { input, .. }
        | Request::CommitLineModification { input, .. }
        | Request::CommitMove { input, .. }
        | Request::CommitTransform { input, .. }
        | Request::CommitAnnotation { input, .. }
        | Request::CommitSymbol { input, .. }
        | Request::CommitSheet { input, .. }
        | Request::CreatePageFolder { input, .. }
        | Request::ChangeSheet { input, .. }
        | Request::SaveUserDefaults { input, .. }
        | Request::SaveProfile { input, .. }
        | Request::CommitProfileImport { input, .. }
        | Request::UpdateMetadata { input, .. }
        | Request::PlaceNamedLabel { input, .. }
        | Request::EditGlobalLabel { input, .. }
        | Request::EditNamedNet { input, .. }
        | Request::UpdateDefaults { input, .. }
        | Request::CommitPath { input, .. } = request
        {
            let id = input_id(input)?.get();
            if id <= self.last_input {
                return Err(BridgeError::new("replayed", "Input was already handled"));
            }
            self.last_input = id;
        }
        Ok(())
    }
}
