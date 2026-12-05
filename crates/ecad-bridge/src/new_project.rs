//! Guarded replacement of a single-project desktop session; no file IO before explicit Save as.
use super::*;
use ecad_adapters::{RandomIds, migrate_template_assignments};

impl DesktopBridge {
    pub(super) fn require_new_project_ready(&self, allow_dirty: bool) -> Result<(), BridgeError> {
        self.require_no_inspector()?;
        if self.symbols.has_drafts() {
            return Err(BridgeError::new(
                "symbol",
                "Close the symbol editor, saving or explicitly discarding its draft, before creating a project",
            ));
        }
        if self.templates.editor.is_some() {
            return Err(BridgeError::new(
                "template",
                "Close the template editor before creating a project; save a revision or explicitly discard its draft first",
            ));
        }
        if self.has_active_tools()
            || self.sheet_tool.preview.is_some()
            || self.sheet_tool.entry_pending.is_some()
            || self.sheet_tool.new_view.is_some()
        {
            return Err(BridgeError::new(
                "tool",
                "Finish or cancel the current operation before creating a project",
            ));
        }
        if !allow_dirty && self.is_dirty() {
            return Err(BridgeError::new(
                "dirty",
                "Save the current project or explicitly choose Discard and create",
            ));
        }
        Ok(())
    }
    pub(super) fn create_project(&mut self, discard: bool) -> Result<Response, BridgeError> {
        self.require_new_project_ready(discard)?;
        let id = RandomIds::project().map_err(|e| BridgeError::new("identity", e))?;
        let sheet = RandomIds::sheet().map_err(|e| BridgeError::new("identity", e))?;
        let view = RandomIds::view().map_err(|e| BridgeError::new("identity", e))?;
        let project =
            new_project(id, sheet, view).map_err(|e| BridgeError::new("new_project", e))?;
        let mut project = migrate_template_assignments(&project)
            .map_err(|e| BridgeError::new("new_project", e))?;
        project
            .set_drawing_settings(crate::user_defaults::load(
                self.user_defaults_path.as_deref(),
            )?)
            .map_err(|e| BridgeError::new("new_project", e))?;
        project
            .validate()
            .map_err(|e| BridgeError::new("new_project", e))?;
        // A unique unbound store satisfies the controller contract without reserving/writing a file.
        // document.save is intercepted by needs-save-as handling until an explicit binding succeeds.
        let document = Document::new(
            project,
            JsonFile::new(std::env::temp_dir().join(format!("ecad-untitled-{id}.json")))
                .with_saved_templates(),
        );
        self.project_handle = document.session().revision().epoch().get().to_string();
        self.document = document;
        self.path = None;
        self.demo = false;
        self.profiles.invalidate();
        self.sheet_tool = Default::default();
        self.movement = None;
        self.layout = None;
        self.annotation = None;
        self.symbol_pointer = None;
        self.generic_symbol = None;
        self.path_draft = None;
        self.wire_draft = None;
        self.route_segment_draft = None;
        self.router.cancel_pending();
        let mut response = self.snapshot();
        response.activate_sheet = Some(sheet.to_string());
        response.request = Some("project_created".into());
        response.message = Some("New project created · Save as to choose a file".into());
        Ok(response)
    }
}
