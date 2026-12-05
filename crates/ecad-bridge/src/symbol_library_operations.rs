//! Validated catalogue changes and exact revision handoffs; external publication never enters project undo.
use crate::{
    controller::{DesktopBridge, input_id},
    dto::*,
    symbol_library::{SymbolLibraryRequest, reference},
};
use ecad_adapters::RandomIds;
use ecad_app::*;
use ecad_domain::*;
use serde::Deserialize;
use std::sync::Arc;
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Values {
    key: Option<String>,
    #[serde(default)]
    placement_options: bool,
    confirmed_revisions: Option<Vec<String>>,
    source: Option<String>,
    id: Option<String>,
    parent: Option<String>,
    name: Option<String>,
    #[serde(default, deserialize_with = "category_field")]
    category: Option<Option<String>>,
    description: Option<String>,
    tags: Option<Vec<String>>,
}
// Missing category retains metadata; explicit null clears the category.
fn category_field<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Option<String>>, D::Error> {
    Option::<String>::deserialize(deserializer).map(Some)
}
fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("symbol_library", e)
}
impl DesktopBridge {
    pub(crate) fn symbol_library_request(
        &mut self,
        request: SymbolLibraryRequest,
    ) -> Result<Response, BridgeError> {
        if let SymbolLibraryRequest::Pending { pending, .. } = request {
            self.symbol_library.pending = pending;
            return Ok(Response::default());
        }
        let SymbolLibraryRequest::Mutate {
            context,
            action,
            values,
            input,
        } = request
        else {
            return self.symbol_library_projection();
        };
        let context = self.context(context)?;
        self.require_symbol_library_ready()?;
        let id = ActionId::new(action).map_err(error)?;
        let Some(ActionHandler::SymbolLibrary(op)) = self.registry.get(&id).map(|d| d.handler)
        else {
            return Err(error("Choose a registered symbol catalogue action"));
        };
        self.dispatcher
            .invoke(
                &self.registry,
                ActionInvocation {
                    input_id: input_id(&input)?,
                    action: id,
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context: context.clone(),
                    parameters: ActionParameters::None,
                },
                Some(&mut self.document),
            )
            .map_err(error)?;
        if self.symbol_library.pending
            && !matches!(
                op,
                SymbolLibraryOperation::Metadata
                    | SymbolLibraryOperation::Publish
                    | SymbolLibraryOperation::Import
                    | SymbolLibraryOperation::Category
            )
        {
            return Err(error("Save or revert pending library fields first"));
        }
        self.symbol_library.load()?;
        let v: Values = serde_json::from_value(values).map_err(error)?;
        use SymbolLibraryOperation::*;
        if op == Publish {
            if !context.symbol_editor {
                return Err(error("Open the symbol draft before publishing it"));
            }
            return self.publish_library_draft(Some(v));
        }
        if matches!(op, Edit | New | Duplicate) {
            return self.library_editor(op, v);
        }
        if op == Place {
            let key = v.key.ok_or_else(|| error("Select a revision"))?;
            let source = v.source.as_deref().unwrap_or("library");
            if context.editor.is_some() || context.view.is_none() {
                return Err(error(
                    "Return to the destination drawing sheet before placing a symbol",
                ));
            }
            if source == "library"
                && self
                    .symbol_library
                    .catalog()
                    .metadata(reference(&key)?.definition)
                    .is_some_and(|m| m.removed)
            {
                return Err(error(
                    "Restore this symbol before making a new library placement",
                ));
            }
            self.symbols.library_choice = Some(self.library_body(&key, source)?);
            let mut response = self.snapshot();
            response.request = Some(
                if v.placement_options {
                    "review_device_placement"
                } else {
                    "place_device"
                }
                .into(),
            );
            response.library_revision_number = if source == "builtin" {
                Some("1".into())
            } else {
                self.symbol_library
                    .catalog()
                    .revision_number(reference(&key)?)
                    .map(|n| n.to_string())
            };
            response.library_selection = Some(key);
            return Ok(response);
        }
        if op == Reload {
            self.symbol_library
                .publisher
                .as_mut()
                .expect("loaded")
                .reload()
                .map_err(error)?;
            return self.symbol_library_projection();
        }
        if op == Remove {
            let source = v.source.as_deref().unwrap_or("");
            if !matches!(source, "library" | "builtin") {
                return Err(error("Choose a catalogue symbol to delete"));
            }
            let body = self.library_body(
                v.key.as_deref().ok_or_else(|| error("Select a symbol"))?,
                source,
            )?;
            let id = body.reference().definition;
            let mut expected = if source == "builtin" {
                vec![crate::symbol_workspace::key(body.reference())]
            } else {
                self.symbol_library
                    .catalog()
                    .revisions()
                    .filter(|r| r.reference().definition == id)
                    .map(|r| crate::symbol_workspace::key(r.reference()))
                    .collect()
            };
            let mut confirmed = v
                .confirmed_revisions
                .ok_or_else(|| error("Confirm permanent deletion of this symbol"))?;
            expected.sort();
            confirmed.sort();
            if expected != confirmed {
                return Err(error(
                    "The library revisions changed. Review deletion again.",
                ));
            }
            let preset = crate::symbol_library::presets().any(|b| b.reference().definition == id);
            self.symbol_library
                .publisher
                .as_mut()
                .expect("loaded")
                .delete_definition(id, preset)
                .map_err(error)?;
            return self.symbol_library_projection();
        }
        let mut catalog = self.symbol_library.catalog().clone();
        match op {
            Category => {
                let id =
                    v.id.as_deref()
                        .map(str::parse)
                        .transpose()
                        .map_err(error)?
                        .map(Ok)
                        .unwrap_or_else(RandomIds::symbol_category)
                        .map_err(error)?;
                catalog
                    .set_category(SymbolCategory {
                        id,
                        parent: v
                            .parent
                            .as_deref()
                            .filter(|s| !s.is_empty())
                            .map(str::parse)
                            .transpose()
                            .map_err(error)?,
                        name: v.name.ok_or_else(|| error("Enter a category name"))?,
                    })
                    .map_err(error)?;
            }
            RemoveCategory => {
                catalog
                    .remove_category(
                        v.id.ok_or_else(|| error("Choose a category"))?
                            .parse()
                            .map_err(error)?,
                    )
                    .map_err(error)?;
            }
            Import => {
                let b = self.library_body(
                    v.key.as_deref().ok_or_else(|| error("Select a revision"))?,
                    v.source.as_deref().unwrap_or("project"),
                )?;
                if v.source.as_deref() == Some("builtin") {
                    return Err(error("Duplicate built-in symbols before publishing"));
                }
                let pin = b.reference();
                catalog.publish(b).map_err(error)?;
                catalog
                    .set_recommended(pin.definition, Some(pin))
                    .map_err(error)?;
                apply_metadata(&mut catalog, pin.definition, &v)?;
            }
            Metadata | Recommend | Restore => {
                let pin = reference(
                    v.key
                        .as_deref()
                        .ok_or_else(|| error("Choose a library revision"))?,
                )?;
                if v.source.as_deref() != Some("library") {
                    return Err(error("This operation needs a symbol in My library"));
                }
                if op == Recommend {
                    catalog
                        .set_recommended(pin.definition, Some(pin))
                        .map_err(error)?;
                } else {
                    let mut m = catalog
                        .metadata(pin.definition)
                        .cloned()
                        .ok_or_else(|| error("Symbol is unavailable"))?;
                    if op == Restore {
                        m.removed = false;
                        catalog.set_metadata(pin.definition, m).map_err(error)?;
                    } else {
                        apply_metadata(&mut catalog, pin.definition, &v)?;
                    }
                }
            }
            _ => return Err(error("Choose a supported library operation")),
        }
        self.validate_library_project(&catalog)?;
        self.symbol_library
            .publisher
            .as_mut()
            .expect("loaded")
            .update(catalog)
            .map_err(error)?;
        self.symbol_library.pending = false;
        self.symbol_library_projection()
    }
    pub(crate) fn publish_library_draft(
        &mut self,
        values: Option<Values>,
    ) -> Result<Response, BridgeError> {
        self.require_symbol_library_ready()?;
        self.symbol_library.load()?;
        let draft = self
            .symbols
            .current
            .draft
            .as_ref()
            .ok_or_else(|| error("Open a symbol draft to publish"))?;
        if !draft.can_publish() {
            return Err(error(
                "Finish the symbol's publication requirements before saving",
            ));
        }
        let catalog = self.symbol_library.catalog();
        if self.symbols.current.requires_library_base
            && self
                .symbols
                .current
                .library_saved
                .is_some_and(|p| catalog.revision(p).is_none())
        {
            return Err(error(
                "This library symbol was deleted. Use Save as new symbol to keep this draft.",
            ));
        }
        let unchanged = self
            .symbols
            .current
            .library_saved
            .filter(|pin| draft.publication(*pin).ok().as_ref() == catalog.revision(*pin));
        let pin = if let Some(pin) = unchanged {
            pin
        } else if !draft.is_dirty()
            && self
                .symbols
                .current
                .library_saved
                .is_none_or(|p| catalog.revision(p).is_none())
        {
            draft.body().reference()
        } else {
            SymbolRef {
                definition: draft.body().reference().definition,
                revision: RandomIds::symbol_revision().map_err(error)?,
            }
        };
        let body = draft.publication(pin).map_err(error)?;
        if self
            .document
            .session()
            .project()
            .symbol_revision(pin)
            .is_some_and(|old| old != &body)
        {
            return Err(error("This exact revision conflicts with a project body"));
        }
        let mut catalog = self.symbol_library.catalog().clone();
        if catalog.metadata(pin.definition).is_none()
            && let Some(preset) = crate::symbol_library::presets()
                .find(|b| b.reference().definition == pin.definition)
        {
            if catalog.excluded_presets().contains(&pin.definition) {
                return Err(error(
                    "This symbol was deleted. Use Save as new symbol to keep this draft.",
                ));
            }
            catalog.publish(Arc::new(preset)).map_err(error)?;
        }
        catalog.publish(Arc::new(body)).map_err(error)?;
        catalog
            .set_recommended(pin.definition, Some(pin))
            .map_err(error)?;
        if let Some(v) = values {
            apply_metadata(&mut catalog, pin.definition, &v)?;
        }
        self.validate_library_project(&catalog)?;
        self.symbol_library
            .publisher
            .as_mut()
            .expect("loaded")
            .update(catalog)
            .map_err(error)?;
        self.symbol_library.pending = false;
        self.symbols
            .current
            .draft
            .as_mut()
            .expect("draft")
            .mark_saved();
        self.symbols.current.published = None;
        self.symbols.current.library_saved = Some(pin);
        self.symbols.current.requires_library_base = true;
        self.symbols.current.base = Some(pin);
        self.symbols.current.library_origin = true;
        let mut response = self.snapshot();
        response.symbol_library = self.symbol_library_projection()?.symbol_library;
        response.message =
            Some("Symbol revision saved to library · existing placements remain pinned".into());
        Ok(response)
    }
    fn library_editor(
        &mut self,
        op: SymbolLibraryOperation,
        v: Values,
    ) -> Result<Response, BridgeError> {
        if op == SymbolLibraryOperation::New {
            let reference = SymbolRef {
                definition: RandomIds::symbol_definition().map_err(error)?,
                revision: RandomIds::symbol_revision().map_err(error)?,
            };
            self.symbols
                .install(crate::symbol_workspace::SymbolSession {
                    draft: Some(SymbolDraft::blank(reference)),
                    library_origin: true,
                    ..Default::default()
                });
            self.templates.active = false;
            self.router.cancel_pending();
            let mut response = self.snapshot();
            response.request = Some("library_symbol_edit".into());
            return Ok(response);
        }
        let mut body = (*self.library_body(
            v.key.as_deref().ok_or_else(|| error("Select a revision"))?,
            v.source.as_deref().unwrap_or("library"),
        )?)
        .clone();
        let fresh = op == SymbolLibraryOperation::Duplicate;
        if !fresh {
            let reference = reference(v.key.as_deref().ok_or_else(|| error("Select a revision"))?)?;
            let session = self
                .symbols
                .sessions()
                .find(|s| {
                    s.base == Some(reference)
                        && (s.library_origin || v.source.as_deref() == Some("project"))
                })
                .and_then(crate::symbol_workspace::SymbolSession::session);
            if let Some(session) = session {
                self.symbols.activate(&session)?;
                self.templates.active = false;
                let mut response = self.snapshot();
                response.request = Some("library_symbol_edit".into());
                return Ok(response);
            }
        }
        if fresh {
            body = crate::symbol_save_as_new::copied_body(
                body.content(),
                format!("{} copy", body.name()),
            )?;
        }
        let pin = body.reference();
        self.symbols
            .install(crate::symbol_workspace::SymbolSession {
                base: (!fresh).then_some(pin),
                draft: Some(if fresh {
                    SymbolDraft::new_unsaved(body)
                } else {
                    SymbolDraft::new(body)
                }),
                library_origin: true,
                library_saved: (!fresh).then_some(pin),
                requires_library_base: !fresh
                    && v.source.as_deref().unwrap_or("library") == "library",
                ..Default::default()
            });
        self.templates.active = false;
        self.router.cancel_pending();
        let mut response = self.snapshot();
        response.request = Some("library_symbol_edit".into());
        Ok(response)
    }
}
fn apply_metadata(
    catalog: &mut SymbolLibrary,
    id: SymbolDefinitionId,
    v: &Values,
) -> Result<(), BridgeError> {
    let mut m = catalog
        .metadata(id)
        .cloned()
        .ok_or_else(|| error("Symbol is unavailable"))?;
    if let Some(category) = &v.category {
        m.category = category
            .as_deref()
            .filter(|s| !s.is_empty())
            .map(str::parse)
            .transpose()
            .map_err(error)?;
    }
    if let Some(d) = &v.description {
        m.description = d.clone()
    };
    if let Some(t) = &v.tags {
        m.tags = t.clone()
    };
    catalog.set_metadata(id, m).map_err(error)?;
    Ok(())
}
