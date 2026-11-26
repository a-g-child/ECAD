//! Editor activation changes workspace focus, never document ownership or history.
use crate::{controller::DesktopBridge, dto::*};
use ecad_app::*;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub(crate) struct TemplateTabRow {
    pub session: String,
    pub title: String,
    pub dirty: bool,
}
impl DesktopBridge {
    pub(crate) fn template_tab(&self) -> Option<TemplateTabRow> {
        let doc = self.templates.editor.as_ref()?;
        let title = self
            .templates
            .selected
            .and_then(|id| doc.variant(id))?
            .name();
        Some(TemplateTabRow {
            session: doc.revision().epoch().get().to_string(),
            title: title.to_owned(),
            dirty: self.templates.dirty(),
        })
    }

    pub(crate) fn activate_editor(
        &mut self,
        captured: serde_json::Value,
        target: EditorTarget,
        input: String,
    ) -> Result<Response, BridgeError> {
        let context = self.context(captured)?;
        if self.has_active_tools()
            || self.templates.gesture.is_some()
            || self.symbols.current.pending
            || self.symbols.current.gesture
            || self.templates.pending
            || self.sheet_tool.preview.is_some()
            || self.sheet_tool.entry_pending.is_some()
        {
            return Err(BridgeError::new(
                "editor",
                "Finish or cancel the current operation first",
            ));
        }
        let symbol_session = match &target {
            EditorTarget::Symbol { session } => Some(session.clone()),
            _ => None,
        };
        let mut symbol = false;
        let (template, sheet) = match target {
            EditorTarget::Symbol { session } => {
                if !self.symbols.contains(&session) {
                    return Err(BridgeError::new(
                        "stale",
                        "The symbol editor is no longer open",
                    ));
                }
                symbol = true;
                (false, None)
            }
            EditorTarget::Sheet { project, sheet } => {
                if project != self.project_handle {
                    return Err(BridgeError::new(
                        "stale",
                        "The project editor is no longer open",
                    ));
                }
                let id = sheet.parse().map_err(|e| BridgeError::new("sheet", e))?;
                if self.document.session().project().sheet(id).is_none() {
                    return Err(BridgeError::new(
                        "stale",
                        "The sheet is no longer available",
                    ));
                }
                (false, Some(sheet))
            }
            EditorTarget::Empty { project } => {
                if project != self.project_handle {
                    return Err(BridgeError::new(
                        "stale",
                        "The project editor is no longer open",
                    ));
                }
                (false, None)
            }
            EditorTarget::Template { session } => {
                if self
                    .templates
                    .editor
                    .as_ref()
                    .is_none_or(|doc| doc.revision().epoch().get().to_string() != session)
                {
                    return Err(BridgeError::new(
                        "stale",
                        "The template editor is no longer open",
                    ));
                }
                (true, None)
            }
        };
        // All entry points share registration, revision/repeat protection and the input stream.
        self.invoke(ActionInvocation {
            input_id: super::controller::input_id(&input)?,
            action: ActionId::new("workspace.editor.activate").expect("registered constant"),
            source: InvocationSource::Toolbar,
            repeat: false,
            context,
            parameters: ActionParameters::None,
        })?;
        self.templates.active = template;
        if let Some(session) = symbol_session {
            self.symbols.activate(&session)?;
        }
        self.symbols.active = symbol;
        self.router.cancel_pending();
        let mut response = self.snapshot();
        response.activate_sheet = sheet;
        Ok(response)
    }
}
