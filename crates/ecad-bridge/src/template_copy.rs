//! Complete-family copies after captured registry dispatch; publication precedes editor handoff.
use crate::{controller::DesktopBridge, dto::*};
use ecad_adapters::RandomIds;

impl DesktopBridge {
    pub(crate) fn copy_template(&mut self, publish: bool) -> Result<Response, BridgeError> {
        let error = |e| BridgeError::new("template_copy", e);
        let definition = RandomIds::template_definition().map_err(error)?;
        if self
            .templates
            .catalog(self.document.session().project())?
            .keys()
            .any(|pin| pin.definition == definition)
        {
            return Err(BridgeError::new(
                "template_copy",
                "Generated template identity already exists; retry",
            ));
        }
        let editor = self.templates.editor.as_mut().expect("dispatched editor");
        if publish {
            let revision = RandomIds::template_revision().map_err(error)?;
            editor
                .save_as_new(
                    editor.revision(),
                    definition,
                    revision,
                    self.templates.publisher.as_mut().expect("loaded publisher"),
                )
                .map_err(|e| BridgeError::new("template_copy", e))?;
        } else {
            let copy = editor
                .duplicate(editor.revision(), definition)
                .map_err(|e| BridgeError::new("template_copy", e))?;
            self.templates.editor = Some(copy);
        }
        self.router.cancel_pending();
        let mut response = self.snapshot();
        response.message = Some(
            if publish {
                "Saved as a new template; existing sheets retain their revision"
            } else {
                "Template duplicated; rename the copy before saving"
            }
            .into(),
        );
        Ok(response)
    }
}
