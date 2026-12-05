//! Symbol-editor actions share the central registry and monotonic dispatcher with project editors.
use crate::*;
use std::{error::Error, fmt};
/// A rejected symbol action preserves the original model error and captured availability reason.
#[derive(Debug)]
pub enum SymbolDispatchError {
    /// Input was already dispatched.
    Replayed,
    /// A control owns this input or repeats are disabled.
    Protected,
    /// Registry availability rejected the captured action.
    Disabled(ActionDisabled),
    /// Payload does not match the registered handler.
    WrongParameters,
    /// Exact geometry or definition validation failed.
    Model(ecad_domain::ModelError),
}
impl fmt::Display for SymbolDispatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Replayed => f.write_str("Input was already handled"),
            Self::Protected => {
                f.write_str("The focused control owns this input, or repeated input is disabled")
            }
            Self::Disabled(reason) => write!(f, "Symbol action unavailable: {reason:?}"),
            Self::WrongParameters => f.write_str("Parameters do not match the symbol action"),
            Self::Model(error) => error.fmt(f),
        }
    }
}
impl Error for SymbolDispatchError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        if let Self::Model(error) = self {
            Some(error)
        } else {
            None
        }
    }
}
/// Definition-local selection captured independently of electrical occurrence identities.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolSelection {
    /// One retained local pin identity.
    Pin(ecad_domain::SymbolPinId),
    /// One complete path at a captured draft revision.
    Path(usize),
    /// One identified retained artwork object.
    Artwork(ecad_domain::SymbolArtworkId),
}
/// Available operations on an independent variable-pin symbol draft.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolOperation {
    /// Add a fresh local connection pin.
    AddPin,
    /// Repeated pointer placement of local pins using closed proposals.
    PlacePin,
    /// Duplicate the captured local pin/path under exact draft history.
    Duplicate,
    /// Numeric movement, rotation, mirroring and origin layout of a captured group.
    Arrange,
    /// Remove an explicitly selected local pin.
    RemovePin,
    /// Start a blank unpublished definition.
    New,
    /// Open a bundled body, or start from the generic two-pin body.
    Open,
    /// Commit a complete validated draft command.
    Edit,
    /// Construct circular artwork from its centre and a point on its circumference.
    DrawCircle,
    /// Construct a regular polygon from its centre and first vertex.
    DrawPolygon,
    /// Pointer drawing through shared primitive geometry.
    Draw(ecad_domain::GraphicPrimitive),
    /// Bundle a new immutable revision in the owning project.
    Save,
    /// Save edited content as a separate definition.
    SaveAsNew,
    /// Show navigable publication requirements.
    Validate,
    /// Close only a clean draft.
    Close,
    /// Explicitly discard unsaved draft content.
    Discard,
}
/// Host effects following a centrally checked symbol action.
pub enum SymbolActionOutcome {
    /// Open host appearance preferences.
    AppearanceSettings,
    /// Open personal named camera views without editing document state.
    CameraViews,
    /// Restart the last successfully placed graphical shape in the active workspace.
    RepeatShape,
    /// Open the selected rectangle’s corner controls in the active editor.
    RectangleCorners(crate::RectangleCornerTool),
    /// Apply a host layout without changing symbol fields or history.
    WorkspaceLayout(WorkspaceLayout),
    /// Toggle the shared explorer pane.
    ToggleExplorer,
    /// Toggle the shared inspector pane.
    ToggleProperties,
    /// Fit definition geometry in the host viewport.
    Fit,
    /// Draft/history changed.
    Changed,
    /// A concrete host editor operation is required.
    Request(SymbolOperation),
    /// Publish a separate definition while retaining the current source session.
    SaveAsNew {
        /// Validated nonblank new name.
        name: String,
        /// Explicit owning destination.
        target: crate::SymbolSaveTarget,
    },
    /// Shared editor tab operation.
    Editor(EditorOperation),
    /// Shared command search.
    Palette,
    /// Cancel a transient primitive gesture.
    Cancel,
}
impl ActionRegistry {
    /// Resolve symbol-draft availability using its real history and captured revision.
    pub fn symbol_state(
        &self,
        id: &ActionId,
        context: &ActionContext,
        draft: &SymbolDraft,
    ) -> ActionState {
        let disabled = if context.editor != Some(draft.revision()) || !context.symbol_editor {
            Some(ActionDisabled::StaleContext)
        } else if let Some(definition) = self.get(id) {
            match definition.handler {
                ActionHandler::RectangleCorners(_)
                | ActionHandler::RepeatShape
                | ActionHandler::CameraViews
                    if context.tool_active =>
                {
                    Some(ActionDisabled::ActiveTool)
                }
                ActionHandler::Symbol(SymbolOperation::Close) if draft.is_dirty() => {
                    Some(ActionDisabled::UnsavedSymbol)
                }
                ActionHandler::Symbol(SymbolOperation::Open) => Some(ActionDisabled::NoDocument),
                ActionHandler::Symbol(SymbolOperation::RemovePin)
                    if context.symbol_selections.len() > 1
                        || !matches!(context.symbol_selection,Some(SymbolSelection::Pin(id)) if draft.body().pin(id).is_some()) =>
                {
                    Some(ActionDisabled::NoSelection)
                }
                ActionHandler::DeleteDrawing
                    if symbol_elements(context, draft).map_or(true, |s| s.is_empty()) =>
                {
                    Some(ActionDisabled::NoSelection)
                }
                ActionHandler::Save
                | ActionHandler::Symbol(SymbolOperation::Save | SymbolOperation::SaveAsNew)
                | ActionHandler::SymbolLibrary(SymbolLibraryOperation::Publish)
                    if !draft.can_publish() =>
                {
                    Some(ActionDisabled::IncompleteSymbol)
                }
                ActionHandler::Symbol(SymbolOperation::Duplicate | SymbolOperation::Arrange)
                    if symbol_elements(context, draft).map_or(true, |s| s.is_empty()) =>
                {
                    Some(ActionDisabled::NoSelection)
                }
                ActionHandler::CancelPlacement if !context.tool_active => {
                    Some(ActionDisabled::NoActiveTool)
                }
                ActionHandler::Undo if !draft.can_undo() => Some(ActionDisabled::NothingToUndo),
                ActionHandler::Redo if !draft.can_redo() => Some(ActionDisabled::NothingToRedo),
                ActionHandler::Undo | ActionHandler::Redo
                    if crate::shortcut::protected_focus(context) =>
                {
                    Some(ActionDisabled::TextEditorOwnsUndo)
                }
                ActionHandler::SymbolLibrary(_)
                | ActionHandler::DeleteDrawing
                | ActionHandler::Symbol(_)
                | ActionHandler::ToggleExplorer
                | ActionHandler::WorkspaceLayout(_)
                | ActionHandler::AppearanceSettings
                | ActionHandler::RectangleCorners(_)
                | ActionHandler::RepeatShape
                | ActionHandler::CameraViews
                | ActionHandler::ToggleProperties
                | ActionHandler::FitDrawing
                | ActionHandler::Save
                | ActionHandler::Undo
                | ActionHandler::Redo
                | ActionHandler::Editor(_)
                | ActionHandler::Palette
                | ActionHandler::CancelPlacement => None,
                _ => Some(ActionDisabled::NoDocument),
            }
        } else {
            Some(ActionDisabled::UnknownAction(id.clone()))
        };
        ActionState {
            disabled,
            checked: None,
        }
    }
}
impl ActionDispatcher {
    /// Execute one symbol-draft command/history operation using the shared input/revision guard.
    /// # Errors
    /// Rejects replay, protected input, stale/repeated/disabled actions and invalid geometry.
    pub fn invoke_symbol(
        &mut self,
        registry: &ActionRegistry,
        invocation: ActionInvocation,
        draft: &mut SymbolDraft,
    ) -> Result<SymbolActionOutcome, SymbolDispatchError> {
        self.record_input(invocation.input_id)
            .map_err(|_| SymbolDispatchError::Replayed)?;
        if matches!(
            invocation.source,
            InvocationSource::Keyboard | InvocationSource::NativeAccelerator
        ) && crate::shortcut::protected_focus(&invocation.context)
        {
            return Err(SymbolDispatchError::Protected);
        }
        let state = registry.symbol_state(&invocation.action, &invocation.context, draft);
        if let Some(reason) = state.disabled {
            return Err(SymbolDispatchError::Disabled(reason));
        }
        let definition = registry.get(&invocation.action).expect("checked registry");
        if invocation.repeat && definition.repeat == ActionRepeat::Ignore {
            return Err(SymbolDispatchError::Protected);
        }
        match (definition.handler, invocation.parameters) {
            (ActionHandler::DeleteDrawing, ActionParameters::None) => {
                let elements = symbol_elements(&invocation.context, draft)
                    .map_err(SymbolDispatchError::Model)?;
                draft
                    .execute(SymbolDraftCommand::Delete(elements))
                    .map_err(SymbolDispatchError::Model)?;
                Ok(SymbolActionOutcome::Changed)
            }
            (
                ActionHandler::Symbol(SymbolOperation::Duplicate),
                ActionParameters::SymbolEdit(command @ SymbolDraftCommand::Duplicate(..)),
            ) => {
                if let SymbolDraftCommand::Duplicate(copies, _) = &command {
                    let selected = symbol_elements(&invocation.context, draft)
                        .map_err(SymbolDispatchError::Model)?
                        .into_iter()
                        .collect::<std::collections::BTreeSet<_>>();
                    let copied = copies
                        .iter()
                        .map(|d| match d {
                            SymbolDuplicate::Artwork { source, .. } => {
                                ecad_domain::SymbolElement::Artwork(*source)
                            }
                            SymbolDuplicate::Pin { source, .. } => {
                                ecad_domain::SymbolElement::Pin(*source)
                            }
                        })
                        .collect();
                    if selected != copied {
                        return Err(SymbolDispatchError::WrongParameters);
                    }
                }
                draft.execute(command).map_err(SymbolDispatchError::Model)?;
                Ok(SymbolActionOutcome::Changed)
            }
            (ActionHandler::Symbol(SymbolOperation::RemovePin), ActionParameters::None) => {
                let Some(SymbolSelection::Pin(id)) = invocation.context.symbol_selection else {
                    return Err(SymbolDispatchError::WrongParameters);
                };
                draft
                    .execute(SymbolDraftCommand::RemovePin(id))
                    .map_err(SymbolDispatchError::Model)?;
                Ok(SymbolActionOutcome::Changed)
            }
            (
                ActionHandler::Symbol(SymbolOperation::AddPin),
                ActionParameters::SymbolEdit(command @ SymbolDraftCommand::AddPin(_)),
            )
            | (
                ActionHandler::Symbol(SymbolOperation::RemovePin),
                ActionParameters::SymbolEdit(command @ SymbolDraftCommand::RemovePin(_)),
            ) => {
                if let SymbolDraftCommand::RemovePin(id) = &command
                    && invocation.context.symbol_selection != Some(SymbolSelection::Pin(*id))
                {
                    return Err(SymbolDispatchError::WrongParameters);
                }
                draft.execute(command).map_err(SymbolDispatchError::Model)?;
                Ok(SymbolActionOutcome::Changed)
            }
            (
                ActionHandler::Symbol(SymbolOperation::Edit),
                ActionParameters::SymbolEdit(command),
            ) => {
                draft.execute(command).map_err(SymbolDispatchError::Model)?;
                Ok(SymbolActionOutcome::Changed)
            }
            (ActionHandler::Undo, ActionParameters::None) => {
                draft.undo().map_err(SymbolDispatchError::Model)?;
                Ok(SymbolActionOutcome::Changed)
            }
            (ActionHandler::Redo, ActionParameters::None) => {
                draft.redo().map_err(SymbolDispatchError::Model)?;
                Ok(SymbolActionOutcome::Changed)
            }
            (ActionHandler::Save, ActionParameters::None) => {
                Ok(SymbolActionOutcome::Request(SymbolOperation::Save))
            }
            (
                ActionHandler::Symbol(SymbolOperation::SaveAsNew),
                ActionParameters::SymbolSaveAsNew { name, target },
            ) => {
                if name.trim().is_empty() {
                    return Err(SymbolDispatchError::Model(
                        ecad_domain::SymbolError::BlankName.into(),
                    ));
                }
                Ok(SymbolActionOutcome::SaveAsNew { name, target })
            }
            (ActionHandler::Symbol(operation), ActionParameters::None) => {
                Ok(SymbolActionOutcome::Request(operation))
            }
            (ActionHandler::Editor(operation), ActionParameters::None) => {
                Ok(SymbolActionOutcome::Editor(operation))
            }
            (ActionHandler::RectangleCorners(tool), ActionParameters::None) => {
                Ok(SymbolActionOutcome::RectangleCorners(tool))
            }
            (ActionHandler::RepeatShape, ActionParameters::None) => {
                Ok(SymbolActionOutcome::RepeatShape)
            }
            (ActionHandler::CameraViews, ActionParameters::None) => {
                Ok(SymbolActionOutcome::CameraViews)
            }
            (ActionHandler::AppearanceSettings, ActionParameters::None) => {
                Ok(SymbolActionOutcome::AppearanceSettings)
            }
            (ActionHandler::ToggleExplorer, ActionParameters::None) => {
                Ok(SymbolActionOutcome::ToggleExplorer)
            }
            (ActionHandler::WorkspaceLayout(layout), ActionParameters::None) => {
                Ok(SymbolActionOutcome::WorkspaceLayout(layout))
            }
            (ActionHandler::ToggleProperties, ActionParameters::None) => {
                Ok(SymbolActionOutcome::ToggleProperties)
            }
            (ActionHandler::FitDrawing, ActionParameters::None) => Ok(SymbolActionOutcome::Fit),
            (ActionHandler::Palette, ActionParameters::None) => Ok(SymbolActionOutcome::Palette),
            (ActionHandler::CancelPlacement, ActionParameters::None) => {
                Ok(SymbolActionOutcome::Cancel)
            }
            _ => Err(SymbolDispatchError::WrongParameters),
        }
    }
}

/// Resolve captured legacy or identified local selection once, rejecting missing objects.
/// # Errors
/// Rejects stale pin/artwork targets; duplicate entries are deduplicated deterministically.
pub fn symbol_elements(
    context: &ActionContext,
    draft: &SymbolDraft,
) -> Result<Vec<ecad_domain::SymbolElement>, ecad_domain::ModelError> {
    use ecad_domain::*;
    let selected = if context.symbol_selections.is_empty() {
        context.symbol_selection.into_iter().collect()
    } else {
        context.symbol_selections.clone()
    };
    selected
        .into_iter()
        .map(|s| match s {
            SymbolSelection::Pin(id) => draft
                .body()
                .pin(id)
                .map(|_| SymbolElement::Pin(id))
                .ok_or_else(|| SymbolError::MissingPin(id).into()),
            SymbolSelection::Artwork(id) => draft
                .body()
                .artwork_item(id)
                .map(|_| SymbolElement::Artwork(id))
                .ok_or_else(|| SymbolError::MissingArtwork(id).into()),
            SymbolSelection::Path(index) => draft
                .body()
                .artwork()
                .iter()
                .filter(|a| matches!(a.shape, SymbolArtworkShape::Path(_)))
                .nth(index)
                .map(|a| SymbolElement::Artwork(a.id))
                .ok_or_else(|| SymbolError::MissingPath(index).into()),
        })
        .collect::<Result<std::collections::BTreeSet<_>, _>>()
        .map(|s| s.into_iter().collect())
}
