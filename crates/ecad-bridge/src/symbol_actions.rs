//! Captured definition actions operate on the current session while other histories stay retained.
use crate::{controller::DesktopBridge, dto::*};
use ecad_adapters::RandomIds;
use ecad_app::*;
use ecad_domain::*;
impl DesktopBridge {
    pub(crate) fn symbol_invoke(
        &mut self,
        mut invocation: ActionInvocation,
    ) -> Result<Response, BridgeError> {
        let library_save =
            invocation.action.as_str() == "document.save" && self.symbols.current.library_origin;
        let handler = self.registry.get(&invocation.action).map(|d| d.handler);
        let submitting_copy = handler == Some(ActionHandler::Symbol(SymbolOperation::SaveAsNew))
            && matches!(
                invocation.parameters,
                ActionParameters::SymbolSaveAsNew { .. }
            );
        if self.symbols.current.gesture
            && !submitting_copy
            && !matches!(
                handler,
                Some(ActionHandler::Symbol(
                    SymbolOperation::Edit | SymbolOperation::AddPin | SymbolOperation::RemovePin
                )) | Some(ActionHandler::CancelPlacement)
            )
        {
            return Err(BridgeError::new(
                "symbol",
                "Finish or cancel the symbol gesture first",
            ));
        }
        if self.symbols.current.pending
            && !matches!(
                handler,
                Some(ActionHandler::Symbol(
                    SymbolOperation::Edit | SymbolOperation::Discard
                ))
            )
        {
            return Err(BridgeError::new(
                "symbol",
                "Apply or revert the pending symbol fields first",
            ));
        }
        if handler == Some(ActionHandler::Symbol(SymbolOperation::AddPin))
            && matches!(invocation.parameters, ActionParameters::None)
        {
            let body = self
                .symbols
                .current
                .draft
                .as_ref()
                .ok_or_else(|| BridgeError::new("symbol", "No symbol draft"))?
                .body();
            let mut number = 1u64;
            while body.pins().any(|p| p.label == number.to_string()) {
                number = number
                    .checked_add(1)
                    .ok_or_else(|| BridgeError::new("pin", "Pin label space exhausted"))?;
            }
            let y = body
                .pins()
                .map(|p| p.position.y)
                .chain(body.strokes().iter().flatten().map(|p| p.y))
                .max()
                .unwrap_or(0)
                .checked_add(5000)
                .ok_or_else(|| BridgeError::new("pin", "Pin position overflow"))?;
            invocation.parameters =
                ActionParameters::SymbolEdit(SymbolDraftCommand::AddPin(SymbolPin {
                    id: RandomIds::symbol_pin().map_err(|e| BridgeError::new("identity", e))?,
                    label: number.to_string(),
                    position: DrawingPoint { x: 0, y },
                }));
        }
        if handler == Some(ActionHandler::Symbol(SymbolOperation::Duplicate))
            && matches!(invocation.parameters, ActionParameters::None)
        {
            let draft = self
                .symbols
                .current
                .draft
                .as_ref()
                .ok_or_else(|| BridgeError::new("symbol", "No symbol draft"))?;
            let mut labels = draft
                .body()
                .pins()
                .map(|p| p.label.clone())
                .collect::<std::collections::BTreeSet<_>>();
            let copies = symbol_elements(&invocation.context, draft)
                .map_err(|e| BridgeError::new("symbol", e))?
                .into_iter()
                .map(|target| {
                    Ok(match target {
                        SymbolElement::Artwork(source) => SymbolDuplicate::Artwork {
                            source,
                            copy: RandomIds::symbol_artwork()
                                .map_err(|e| BridgeError::new("identity", e))?,
                        },
                        SymbolElement::Pin(source) => {
                            let label = (1..=labels.len() + 1)
                                .map(|n| n.to_string())
                                .find(|n| !labels.contains(n))
                                .expect("free label");
                            labels.insert(label.clone());
                            SymbolDuplicate::Pin {
                                source,
                                copy: RandomIds::symbol_pin()
                                    .map_err(|e| BridgeError::new("identity", e))?,
                                label,
                            }
                        }
                    })
                })
                .collect::<Result<_, BridgeError>>()?;
            invocation.parameters = ActionParameters::SymbolEdit(SymbolDraftCommand::Duplicate(
                copies,
                DrawingPoint { x: 1000, y: 1000 },
            ));
        }
        let duplicate = handler == Some(ActionHandler::Symbol(SymbolOperation::Duplicate));
        let outcome = self
            .dispatcher
            .invoke_symbol(
                &self.registry,
                invocation,
                self.symbols
                    .current
                    .draft
                    .as_mut()
                    .ok_or_else(|| BridgeError::new("symbol", "No symbol draft"))?,
            )
            .map_err(|e| BridgeError::new("symbol", e))?;
        let mut request = if handler == Some(ActionHandler::DeleteDrawing) {
            Some("symbol_selection_clear".into())
        } else if duplicate {
            Some("symbol_select_copies".into())
        } else {
            None
        };
        match outcome {
            SymbolActionOutcome::SaveAsNew { name, target } => {
                return self.save_symbol_as_new(name, target);
            }
            SymbolActionOutcome::Changed => {
                self.symbols.current.pending = false;
                self.symbols.current.gesture = false;
                self.symbols.current.preview = None;
                self.symbols.current.copy_review = None;
            }
            SymbolActionOutcome::Request(SymbolOperation::Arrange) => {
                request = Some("symbol_arrange".into());
            }
            SymbolActionOutcome::Request(SymbolOperation::PlacePin) => {
                request = Some("symbol_place_pin".into());
            }
            SymbolActionOutcome::Request(SymbolOperation::AddPin) => {
                request = Some("symbol_add_pin".into())
            }
            SymbolActionOutcome::Request(SymbolOperation::RemovePin) => {
                request = Some("symbol_remove_pin".into())
            }
            SymbolActionOutcome::Request(SymbolOperation::New) => {
                return self.open_symbol(ActionContext::default(), true);
            }
            SymbolActionOutcome::Request(SymbolOperation::SaveAsNew) => {
                self.symbols.current.copy_review = self
                    .symbols
                    .current
                    .draft
                    .as_ref()
                    .map(SymbolDraft::revision);
                self.symbols.current.gesture = true;
                request = Some("symbol_save_as_new".into());
            }
            SymbolActionOutcome::Request(SymbolOperation::Save) => {
                if library_save {
                    return self.publish_library_draft(None);
                }
                let draft = self.symbols.current.draft.as_mut().expect("checked draft");
                if draft.is_dirty() || self.symbols.current.published.is_none() {
                    let reference = if !draft.is_dirty()
                        && let Some(reference) = self.symbols.current.library_saved
                    {
                        reference
                    } else {
                        SymbolRef {
                            definition: draft.body().reference().definition,
                            revision: RandomIds::symbol_revision()
                                .map_err(|e| BridgeError::new("identity", e))?,
                        }
                    };
                    let body = draft
                        .publication(reference)
                        .map_err(|e| BridgeError::new("symbol", e))?;
                    self.document
                        .execute(
                            self.document.session().revision(),
                            SymbolCommand::InsertRevision(std::sync::Arc::new(body)).into(),
                        )
                        .map_err(|e| BridgeError::new("symbol", e))?;
                    draft.mark_saved();
                    self.symbols.current.published = Some(reference);
                    self.symbols.current.base = Some(reference);
                }
            }
            SymbolActionOutcome::Request(SymbolOperation::Close | SymbolOperation::Discard) => {
                self.symbols.close_current();
            }
            SymbolActionOutcome::Request(SymbolOperation::DrawPolygon) => {
                request = Some("symbol_polygon".into())
            }
            SymbolActionOutcome::Request(SymbolOperation::DrawCircle) => {
                request = Some("symbol_circle".into())
            }
            SymbolActionOutcome::Request(SymbolOperation::Draw(primitive)) => {
                request = Some(
                    match primitive {
                        GraphicPrimitive::Line => "symbol_line",
                        GraphicPrimitive::Rectangle => "symbol_rectangle",
                        GraphicPrimitive::Polygon(_) => "symbol_polygon",
                        GraphicPrimitive::Circle => "symbol_circle",
                        GraphicPrimitive::Ellipse => "symbol_ellipse",
                        GraphicPrimitive::Text => "symbol_text",
                        GraphicPrimitive::Polyline => "symbol_path",
                    }
                    .into(),
                );
            }
            SymbolActionOutcome::Request(SymbolOperation::Validate) => {
                request = Some("symbol_validation".into());
            }
            SymbolActionOutcome::Request(_) => {
                return Err(BridgeError::new("symbol", "Unsupported symbol operation"));
            }
            SymbolActionOutcome::Editor(operation) => {
                request = Some(operation.request_name().into())
            }
            SymbolActionOutcome::RectangleCorners(tool) => {
                request = Some(tool.request_name().into())
            }
            SymbolActionOutcome::RepeatShape => request = Some("repeat_shape".into()),
            SymbolActionOutcome::CameraViews => request = Some("camera_views".into()),
            SymbolActionOutcome::AppearanceSettings => request = Some("appearance_settings".into()),
            SymbolActionOutcome::ToggleExplorer => request = Some("toggle_explorer".into()),
            SymbolActionOutcome::WorkspaceLayout(layout) => {
                request = Some(layout.request_name().into())
            }
            SymbolActionOutcome::ToggleProperties => request = Some("toggle_properties".into()),
            SymbolActionOutcome::Fit => request = Some("symbol_fit".into()),
            SymbolActionOutcome::Palette => request = Some("palette".into()),
            SymbolActionOutcome::Cancel => {
                self.symbols.current.copy_review = None;
                self.symbols.current.gesture = false;
                self.symbols.current.preview = None;
                request = Some("symbol_cancel".into());
            }
        }
        let mut reply = self.snapshot();
        reply.request = request;
        Ok(reply)
    }
}
