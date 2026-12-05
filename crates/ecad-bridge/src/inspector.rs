//! Captured sheet property drafts protect lifecycle operations and commit one exact batch.
use crate::{controller::DesktopBridge, dto::*, properties};
use ecad_app::*;
use ecad_domain::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct PictureEdit {
    id: String,
    value: Option<crate::picture_rows::PlacementRow>,
}

impl DesktopBridge {
    pub(crate) fn require_no_inspector(&self) -> Result<(), BridgeError> {
        if self.inspector_pending.is_some() {
            Err(BridgeError::new(
                "inspector_pending",
                "Complete or revert the pending sheet properties first",
            ))
        } else {
            Ok(())
        }
    }
    pub(crate) fn inspector_safe_action(id: &str) -> bool {
        id.starts_with("workspace.panes.")
            || id.starts_with("workspace.layout.")
            || id.starts_with("workspace.editor.")
            || matches!(
                id,
                "workspace.palette"
                    | "selection.properties"
                    | "workspace.ribbon.customize"
                    | "workspace.appearance"
            )
    }
    fn inspector_context(&self, captured: serde_json::Value) -> Result<ActionContext, BridgeError> {
        let mut context = self.context(captured)?;
        if context.editor.is_some()
            || context.tool_active
            || context.selection.is_empty()
            || self.sheet_tool.preview.is_some()
        {
            return Err(BridgeError::new(
                "inspector",
                "Select existing objects and finish the current tool first",
            ));
        }
        context.focus = ActionFocus::Canvas;
        Ok(context)
    }
    pub(crate) fn inspector_pending(
        &mut self,
        captured: serde_json::Value,
        pending: bool,
    ) -> Result<Response, BridgeError> {
        let context = self.inspector_context(captured.clone())?;
        if let Some(original) = &self.inspector_pending
            && self.inspector_context(original.clone())? != context
        {
            return Err(BridgeError::new(
                "inspector",
                "Pending properties belong to another selection",
            ));
        }
        self.inspector_pending = pending.then_some(captured);
        Ok(Response::default())
    }
    pub(crate) fn inspector_commit(
        &mut self,
        captured: serde_json::Value,
        changes: BTreeMap<String, Option<String>>,
        picture: Option<serde_json::Value>,
    ) -> Result<Response, BridgeError> {
        let context = self.inspector_context(captured)?;
        let original = self
            .inspector_pending
            .as_ref()
            .ok_or_else(|| BridgeError::new("inspector", "No pending sheet properties"))?;
        if self.inspector_context(original.clone())? != context {
            return Err(BridgeError::new(
                "inspector",
                "Pending properties belong to another selection",
            ));
        }
        let project = self.document.session().project();
        let mut commands = properties::patch(
            project,
            context
                .selection
                .iter()
                .map(|t| project.drawing_property_target(*t, context.view)),
            changes,
        )?;
        if let Some(value) = picture {
            let edit: PictureEdit =
                serde_json::from_value(value).map_err(|e| BridgeError::new("picture", e))?;
            let id = edit
                .id
                .parse::<PictureId>()
                .map_err(|e| BridgeError::new("picture", e))?;
            let old = project
                .drawing()
                .picture(id)
                .ok_or_else(|| BridgeError::new("picture", "Picture is no longer available"))?;
            if context.selection != BTreeSet::from([ObjectRef::Picture(id)])
                || Some(old.view) != context.view
            {
                return Err(BridgeError::new(
                    "picture",
                    "Picture does not belong to the captured selection/view",
                ));
            }
            let command = match edit.value {
                Some(value) => DrawingCommand::ReplacePicture(value.drawing(id, old.view)?),
                None => DrawingCommand::RemovePicture(id),
            };
            commands.push(Command::Drawing(command));
        }
        self.document
            .execute_batch(
                context.revision.expect("validated project context"),
                commands,
            )
            .map_err(|e| BridgeError::new("edit", e))?;
        self.inspector_pending = None;
        Ok(self.snapshot())
    }
}
