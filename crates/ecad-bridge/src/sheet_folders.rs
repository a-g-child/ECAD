//! Resolve document-local folder operations against a captured tree destination.
use crate::{
    controller::DesktopBridge,
    dto::{BridgeError, Response},
};
use ecad_app::{ActionContext, Command, DrawingDocumentCommand};
use ecad_domain::DrawingDocumentId;

#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct FolderTarget {
    document: String,
    path: String,
}

impl DesktopBridge {
    fn folder_owner(&self, context: &ActionContext) -> DrawingDocumentId {
        let project = self.document.session().project();
        context
            .sheet_document
            .or_else(|| context.sheet.and_then(|s| project.sheet_document(s)))
            .unwrap_or_else(|| project.drawing_documents()[0].id)
    }
    pub(crate) fn folder_target(&self, context: &ActionContext) -> FolderTarget {
        FolderTarget {
            document: self.folder_owner(context).to_string(),
            path: context.sheet_folder.clone().unwrap_or_default(),
        }
    }
    pub(crate) fn page_folder_command(
        &self,
        context: &ActionContext,
        path: String,
        create: bool,
    ) -> Result<DrawingDocumentCommand, BridgeError> {
        let project = self.document.session().project();
        let id = self.folder_owner(context);
        let mut doc = project
            .drawing_document(id)
            .ok_or_else(|| BridgeError::new("folder", "Choose an existing document"))?
            .clone();
        let prefix = format!("{path}/");
        let occupied = project
            .sheets_in_document(id)
            .map_err(|e| BridgeError::new("folder", e))?
            .iter()
            .any(|s| s.folder == path || s.folder.starts_with(&prefix))
            || doc.folders.iter().any(|f| f.starts_with(&prefix));
        if create {
            if occupied || !doc.folders.insert(path) {
                return Err(BridgeError::new(
                    "folder",
                    "A folder already exists at this location",
                ));
            }
        } else if occupied || !doc.folders.remove(&path) {
            return Err(BridgeError::new(
                "folder",
                "Choose an empty folder to remove",
            ));
        }
        Ok(DrawingDocumentCommand::Replace(doc))
    }
    pub(crate) fn edit_page_folder(
        &mut self,
        context: ActionContext,
        path: String,
        create: bool,
    ) -> Result<Response, BridgeError> {
        let command = self.page_folder_command(&context, path, create)?;
        self.document
            .execute(
                context.revision.expect("document action"),
                Command::DrawingDocument(command),
            )
            .map_err(|e| BridgeError::new("folder", e))?;
        Ok(self.snapshot())
    }
}
