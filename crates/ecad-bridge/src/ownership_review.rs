//! Closed ownership reviews retain their exact core context; clients cannot choose another root at commit.
use crate::{BridgeError, DesktopBridge, Response};
use ecad_app::*;
#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct OwnershipRow {
    pub token: String,
    pub action: String,
    pub root: String,
    pub label: String,
    pub source: String,
    pub message: String,
}
pub(crate) struct PendingOwnership {
    token: String,
    project: String,
    context: ActionContext,
    action: ActionId,
}
impl DesktopBridge {
    pub(crate) fn cancel_ownership(&mut self, token: &str) {
        if self
            .ownership_review
            .as_ref()
            .is_some_and(|p| p.token == token)
        {
            self.ownership_review = None;
        }
    }

    pub(crate) fn begin_ownership(
        &mut self,
        context: ActionContext,
        operation: OwnershipOperation,
        action: ActionId,
    ) -> Result<Response, BridgeError> {
        self.require_no_inspector()?;
        let p = self.document.session().project();
        let root = ownership_root(p, &context.selection, operation)
            .ok_or_else(|| BridgeError::new("ownership", "Select one exact occurrence root"))?;
        let binding = p
            .instance(root)
            .or_else(|| p.local_origin(root))
            .expect("resolved root");
        let token = ecad_adapters::RandomIds::sheet()
            .map_err(|e| BridgeError::new("ownership", e))?
            .to_string();
        let row = OwnershipRow {
            token: token.clone(), action: action.to_string(), root: root.to_string(),
            label: p.subsystem(root).expect("validated root").name().into(),
            source: binding.source().to_string(),
            message: match operation {
                OwnershipOperation::MakeLocal => "Unlock this occurrence’s electrical structure in this project. All equipment, terminals, wiring and drawing identities stay the same. Historical source ancestry is retained; it does not promise continued source correspondence. Other occurrences and the immutable source are unchanged.",
                OwnershipOperation::ForgetAncestry => "Remove only this local occurrence’s historical source link and identity mapping. Equipment, terminals, wiring, drawings and the bundled source remain. This does not publish or adopt a revision. Undo restores the exact ancestry.",
            }.into(),
        };
        self.ownership_review = Some(PendingOwnership {
            token,
            project: self.project_handle.clone(),
            context,
            action,
        });
        Ok(Response {
            ownership: Some(row),
            ..self.snapshot()
        })
    }
    pub(crate) fn commit_ownership(
        &mut self,
        token: String,
        input: String,
    ) -> Result<Response, BridgeError> {
        self.require_no_inspector()?;
        let pending = self
            .ownership_review
            .as_ref()
            .filter(|p| p.token == token)
            .ok_or_else(|| {
                BridgeError::new("ownership", "This ownership review is no longer current")
            })?;
        if pending.project != self.project_handle
            || pending.context.revision != Some(self.document.session().revision())
        {
            return Err(BridgeError::new(
                "ownership",
                "The document changed. Reopen the ownership review.",
            ));
        }
        let pending = self.ownership_review.take().expect("matched review");
        self.invoke(ActionInvocation {
            input_id: crate::controller::input_id(&input)?,
            action: pending.action,
            source: InvocationSource::ContextMenu,
            repeat: false,
            context: pending.context,
            parameters: ActionParameters::ConfirmOwnership,
        })
    }
}
