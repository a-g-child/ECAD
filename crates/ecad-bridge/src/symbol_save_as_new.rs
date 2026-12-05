//! A separate-definition save installs a new session only after the owning write succeeds.
use crate::{
    controller::{DesktopBridge, input_id},
    dto::*,
    symbol_workspace::SymbolSession,
};
use ecad_adapters::RandomIds;
use ecad_app::*;
use ecad_domain::*;
use serde::Deserialize;
use std::{collections::BTreeMap, sync::Arc};
fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("symbol_copy", e)
}
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Destination {
    Project,
    Library,
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Submission {
    SaveAsNew {
        name: String,
        destination: Destination,
    },
}
/// Allocate a complete fresh local identity map before pure application validation.
pub(crate) fn copied_body(
    source: &SymbolContent,
    name: String,
) -> Result<SymbolRevision, BridgeError> {
    let pins = source
        .pins()
        .map(|p| Ok((p.id, RandomIds::symbol_pin().map_err(error)?)))
        .collect::<Result<BTreeMap<_, _>, BridgeError>>()?;
    let artwork = source
        .artwork()
        .iter()
        .map(|a| Ok((a.id, RandomIds::symbol_artwork().map_err(error)?)))
        .collect::<Result<BTreeMap<_, _>, BridgeError>>()?;
    copy_symbol(
        source,
        SymbolRef {
            definition: RandomIds::symbol_definition().map_err(error)?,
            revision: RandomIds::symbol_revision().map_err(error)?,
        },
        name,
        pins,
        artwork,
    )
    .map_err(error)
}
impl DesktopBridge {
    pub(crate) fn submit_symbol_copy(
        &mut self,
        context: ActionContext,
        value: serde_json::Value,
        input: String,
    ) -> Result<Response, BridgeError> {
        let Submission::SaveAsNew { name, destination } =
            serde_json::from_value(value).map_err(error)?;
        self.symbol_invoke(ActionInvocation {
            action: ActionId::new("symbol.save_as_new").expect("registered"),
            input_id: input_id(&input)?,
            context,
            source: InvocationSource::Toolbar,
            repeat: false,
            parameters: ActionParameters::SymbolSaveAsNew {
                name,
                target: match destination {
                    Destination::Project => SymbolSaveTarget::Project,
                    Destination::Library => SymbolSaveTarget::Library,
                },
            },
        })
    }
    pub(crate) fn save_symbol_as_new(
        &mut self,
        name: String,
        target: SymbolSaveTarget,
    ) -> Result<Response, BridgeError> {
        self.require_no_inspector()?;
        if self.has_project_tools()
            || self.templates.gesture.is_some()
            || self.templates.pending
            || self.symbol_library.pending
            || self.symbols.current.pending
        {
            return Err(error(
                "Finish or cancel the other editor/library operation first",
            ));
        }
        if !self.symbols.current.gesture
            || self.symbols.current.preview.is_some()
            || self.symbols.current.copy_review
                != self
                    .symbols
                    .current
                    .draft
                    .as_ref()
                    .map(SymbolDraft::revision)
            || self.symbols.current.copy_review.is_none()
        {
            return Err(error(
                "Open Save as new symbol for the current draft before submitting",
            ));
        }
        let source = self
            .symbols
            .current
            .draft
            .as_ref()
            .ok_or_else(|| error("Open a symbol draft first"))?
            .body();
        let old_definition = source.reference().definition;
        let body = copied_body(source, name)?;
        let reference = body.reference();
        let library = target == SymbolSaveTarget::Library;
        if library {
            self.symbol_library.load()?;
            let mut catalog = self.symbol_library.catalog().clone();
            let mut metadata = catalog
                .metadata(old_definition)
                .cloned()
                .unwrap_or_default();
            metadata.removed = false;
            catalog.publish(Arc::new(body.clone())).map_err(error)?;
            catalog
                .set_metadata(reference.definition, metadata)
                .map_err(error)?;
            catalog
                .set_recommended(reference.definition, Some(reference))
                .map_err(error)?;
            self.validate_library_project(&catalog)?;
            self.symbol_library
                .publisher
                .as_mut()
                .expect("loaded")
                .update(catalog)
                .map_err(error)?;
        } else {
            self.document
                .execute(
                    self.document.session().revision(),
                    SymbolCommand::InsertRevision(Arc::new(body.clone())).into(),
                )
                .map_err(error)?;
        }
        // Source history/checkpoint remain untouched. A failed write never reaches this handoff.
        self.symbols.current.copy_review = None;
        self.symbols.current.gesture = false;
        self.symbols.current.preview = None;
        self.symbols.install(SymbolSession {
            draft: Some(SymbolDraft::new(body)),
            base: Some(reference),
            library_origin: library,
            library_saved: library.then_some(reference),
            requires_library_base: library,
            published: (!library).then_some(reference),
            ..Default::default()
        });
        self.router.cancel_pending();
        let mut response = self.snapshot();
        response.request = Some("symbol_copy_saved".into());
        response.message = Some("Saved as a new symbol · source draft retained".into());
        Ok(response)
    }
}
