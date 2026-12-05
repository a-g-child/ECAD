//! Template actions share the registry/router/input stream while targeting an independent document.
use crate::*;
use ecad_domain::{TemplateRevisionId, TemplateVariantRef};
/// Operations available in the template workspace; property values remain command parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TemplateOperation {
    /// Shared picture browsing and placement controls.
    Picture,
    /// Place a primitive with a pointer, or translate an existing artwork object for None.
    Draw(Option<ecad_domain::TemplatePrimitive>),
    /// Focus retained text and vector artwork property controls.
    Artwork,
    /// Cancel a host-owned transient table gesture.
    CancelDrag,
    /// Structured table geometry/content review.
    Table(TableOperation),
    /// Explicitly refresh the observed library catalogue without replacing the draft.
    Reload,
    /// Create an unsaved definition.
    New,
    /// Copy the current clean family into a new unsaved definition.
    Duplicate,
    /// Delete a selected family from the personal library.
    DeleteFamily,
    /// Publish the current family under a new definition identity.
    SaveAsNew,
    /// Edit a selected saved revision/variant.
    Open,
    /// Close a clean editor.
    Close,
    /// Explicitly discard its unsaved draft.
    Discard,
    /// Import the last successfully saved revision into the project, without adoption.
    Import,
    /// Apply a closed validated property edit.
    Apply,
    /// Revert uncommitted property controls.
    Revert,
}
/// Registered structured table operations; numeric values remain closed command parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableOperation {
    /// Set independent column counts per row within the existing table bounds.
    Layout,
    /// Insert a row across a retained table partition.
    InsertRow,
    /// Insert a column across a retained table partition.
    InsertColumn,
    /// Move/resize a complete coherent table.
    Resize,
    /// Split one cell into a row-major grid.
    Split,
    /// Merge a rectangular cell selection with explicit content handling.
    Merge,
    /// Move an aligned interior boundary.
    Boundary,
}
/// Result of a template action; host requests retain their explicit source when present.
pub enum TemplateActionOutcome {
    /// Open host appearance preferences.
    AppearanceSettings,
    /// Open personal named camera views without editing document state.
    CameraViews,
    /// Restart the last successfully placed graphical shape in the active workspace.
    RepeatShape,
    /// Open the selected rectangle’s corner controls in the active editor.
    RectangleCorners(crate::RectangleCornerTool),
    /// Apply a host layout without changing template fields or history.
    WorkspaceLayout(WorkspaceLayout),
    /// Navigate shared host editor tabs without changing template history.
    Editor(EditorOperation),
    /// Template draft/history changed or publication completed.
    Changed,
    /// Host workspace operation.
    Request(TemplateOperation),
    /// Open this exact saved variant.
    Open(TemplateVariantRef),
    /// Duplicate the family at this exact catalogue revision.
    Duplicate(TemplateVariantRef),
    /// Delete all personal-library revisions of this captured family.
    DeleteFamily(TemplateVariantRef),
    /// Fit the template paper surface.
    Fit,
    /// Focus the current template properties.
    Properties,
    /// Toggle the host explorer pane without changing template history.
    ToggleExplorer,
    /// Toggle the host properties pane without changing template history.
    ToggleProperties,
    /// Open registry-generated command search.
    Palette,
}
impl ActionRegistry {
    /// Shared availability revalidated against actual template history and captured revision.
    pub fn template_state(
        &self,
        id: &ActionId,
        context: &ActionContext,
        document: &TemplateDocument,
    ) -> ActionState {
        let mut state = self.state(id, context, None);
        if context.editor != Some(document.revision()) {
            state.disabled = Some(ActionDisabled::StaleContext);
            return state;
        }
        if state.disabled.is_some() {
            return state;
        }
        let handler = self.get(id).expect("registered action").handler;
        state.disabled = match handler {
            ActionHandler::Template(TemplateOperation::Table(
                op @ (TableOperation::Split | TableOperation::Merge),
            )) if !context
                .template_selection
                .as_ref()
                .is_some_and(|s| s.allows(document, op)) =>
            {
                Some(ActionDisabled::TemplateSelection)
            }
            ActionHandler::DeleteDrawing if context.tool_active => Some(ActionDisabled::ActiveTool),
            ActionHandler::DeleteDrawing
                if !context.template_selection.as_ref().is_some_and(|s| {
                    matches!(
                        s,
                        TemplateSelection::Artwork { .. }
                            | TemplateSelection::Cells { whole: true, .. }
                    ) && s.exists(document)
                }) =>
            {
                Some(ActionDisabled::TemplateSelection)
            }
            ActionHandler::CancelPlacement if !context.tool_active => {
                Some(ActionDisabled::NoActiveTool)
            }
            ActionHandler::OpenProject | ActionHandler::NewProject => {
                Some(ActionDisabled::NoDocument)
            }
            ActionHandler::Undo if document.undo_len() == 0 => Some(ActionDisabled::NothingToUndo),
            ActionHandler::Redo if document.redo_len() == 0 => Some(ActionDisabled::NothingToRedo),
            ActionHandler::Undo | ActionHandler::Redo
                if crate::shortcut::protected_focus(context) =>
            {
                Some(ActionDisabled::TextEditorOwnsUndo)
            }
            ActionHandler::Template(
                TemplateOperation::New
                | TemplateOperation::DeleteFamily
                | TemplateOperation::Duplicate
                | TemplateOperation::Open
                | TemplateOperation::Close
                | TemplateOperation::Import,
            ) if document.is_dirty() => Some(ActionDisabled::UnsavedTemplate),
            _ => None,
        };
        state
    }
}
impl ActionDispatcher {
    /// Dispatch a captured template invocation through the same monotonic action boundary.
    /// Project document state is never supplied to this operation.
    /// # Errors
    /// Rejects protected/replayed/stale/invalid requests and preserves original save failures.
    pub fn invoke_template<S: VersionedTemplateLibraryStore>(
        &mut self,
        registry: &ActionRegistry,
        invocation: ActionInvocation,
        document: &mut TemplateDocument,
        publisher: &mut TemplatePublisher<S>,
        save_revision: Option<TemplateRevisionId>,
    ) -> Result<TemplateActionOutcome, TemplateDispatchError<S::Error>> {
        self.record_input(invocation.input_id)
            .map_err(|_| TemplateDispatchError::Replayed)?;
        if matches!(
            invocation.source,
            InvocationSource::Keyboard | InvocationSource::NativeAccelerator
        ) && crate::shortcut::protected_focus(&invocation.context)
        {
            return Err(TemplateDispatchError::Protected);
        }
        let state = registry.template_state(&invocation.action, &invocation.context, document);
        if let Some(reason) = state.disabled {
            return Err(TemplateDispatchError::Disabled(reason));
        }
        let definition = registry
            .get(&invocation.action)
            .expect("registered availability");
        if invocation.repeat && definition.repeat == ActionRepeat::Ignore {
            return Err(TemplateDispatchError::Protected);
        }
        let revision = document.revision();
        use ActionHandler as H;
        use TemplateActionOutcome as O;
        match (definition.handler, invocation.parameters) {
            (H::Editor(operation), ActionParameters::None) => Ok(O::Editor(operation)),
            (H::DeleteDrawing, ActionParameters::None) => {
                let selection = invocation.context.template_selection.as_ref();
                let variant = match selection {
                    Some(
                        TemplateSelection::Artwork { variant, .. }
                        | TemplateSelection::Cells {
                            variant,
                            whole: true,
                            ..
                        },
                    ) => *variant,
                    _ => return Err(TemplateDispatchError::Parameters),
                };
                let draft = document
                    .variant(variant)
                    .ok_or(TemplateDispatchError::Parameters)?;
                let mut layout = draft.layout().clone();
                match selection {
                    Some(TemplateSelection::Artwork { id, .. }) => layout.remove_graphic(*id),
                    Some(TemplateSelection::Cells { table, .. }) => layout.remove_table(*table),
                    _ => return Err(TemplateDispatchError::Parameters),
                }
                document
                    .replace_variant(revision, variant, draft.name().to_owned(), layout)
                    .map_err(TemplateDispatchError::Edit)?;
                Ok(O::Changed)
            }
            (H::Undo, ActionParameters::None) => {
                document
                    .undo(revision)
                    .map_err(TemplateDispatchError::Edit)?;
                Ok(O::Changed)
            }
            (H::Redo, ActionParameters::None) => {
                document
                    .redo(revision)
                    .map_err(TemplateDispatchError::Edit)?;
                Ok(O::Changed)
            }
            (H::Save, ActionParameters::None) => {
                let id = save_revision.ok_or(TemplateDispatchError::Parameters)?;
                document
                    .save(revision, id, publisher)
                    .map_err(TemplateDispatchError::Save)?;
                Ok(O::Changed)
            }
            (
                H::Template(
                    TemplateOperation::Apply
                    | TemplateOperation::Table(_)
                    | TemplateOperation::Draw(_),
                ),
                ActionParameters::TemplateEdit {
                    variant,
                    name,
                    layout,
                },
            ) => {
                document
                    .replace_variant(revision, variant, name, *layout)
                    .map_err(TemplateDispatchError::Edit)?;
                Ok(O::Changed)
            }
            (H::Template(TemplateOperation::Duplicate), ActionParameters::TemplateSource(pin)) => {
                Ok(O::Duplicate(pin))
            }
            (
                H::Template(TemplateOperation::DeleteFamily),
                ActionParameters::TemplateSource(pin),
            ) => Ok(O::DeleteFamily(pin)),
            (H::Template(TemplateOperation::Open), ActionParameters::TemplateSource(pin)) => {
                Ok(O::Open(pin))
            }
            (H::Template(TemplateOperation::Apply), ActionParameters::None) => {
                Ok(O::Request(TemplateOperation::Apply))
            }
            (H::Template(TemplateOperation::Open), ActionParameters::None) => {
                Ok(O::Request(TemplateOperation::Open))
            }
            (H::Template(op), ActionParameters::None)
                if !matches!(op, TemplateOperation::Open | TemplateOperation::Apply) =>
            {
                Ok(O::Request(op))
            }
            (H::CancelPlacement, ActionParameters::None) => {
                Ok(O::Request(TemplateOperation::CancelDrag))
            }
            (H::FitDrawing, ActionParameters::None) => Ok(O::Fit),
            (H::Properties, ActionParameters::None) => Ok(O::Properties),
            (H::AppearanceSettings, ActionParameters::None) => Ok(O::AppearanceSettings),
            (H::RectangleCorners(tool), ActionParameters::None) => Ok(O::RectangleCorners(tool)),
            (H::RepeatShape, ActionParameters::None) => Ok(O::RepeatShape),
            (H::CameraViews, ActionParameters::None) => Ok(O::CameraViews),
            (H::ToggleExplorer, ActionParameters::None) => Ok(O::ToggleExplorer),
            (H::WorkspaceLayout(layout), ActionParameters::None) => Ok(O::WorkspaceLayout(layout)),
            (H::ToggleProperties, ActionParameters::None) => Ok(O::ToggleProperties),
            (H::Palette, ActionParameters::None) => Ok(O::Palette),
            (H::TemplateLibrary, ActionParameters::None) => Ok(O::Changed),
            _ => Err(TemplateDispatchError::Parameters),
        }
    }
}
/// Typed template action failure; failed attempts retain document state and consume input IDs.
#[derive(Debug)]
pub enum TemplateDispatchError<E> {
    /// The same/older input was already attempted.
    Replayed,
    /// Text/composition/control/repeat owns this input.
    Protected,
    /// Registry availability rejected the invocation.
    Disabled(ActionDisabled),
    /// Parameters do not match the registered handler.
    Parameters,
    /// Draft/history validation failed.
    Edit(TemplateEditError),
    /// Durable publication failed.
    Save(TemplateDocumentError<E>),
}
impl<E: std::fmt::Display> std::fmt::Display for TemplateDispatchError<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Replayed => f.write_str("Input was already handled"),
            Self::Protected => f.write_str("The focused control owns this input"),
            Self::Disabled(e) => write!(f, "Template action unavailable: {e:?}"),
            Self::Parameters => f.write_str("Template action parameters do not match"),
            Self::Edit(e) => e.fmt(f),
            Self::Save(e) => e.fmt(f),
        }
    }
}
impl<E: std::error::Error + 'static> std::error::Error for TemplateDispatchError<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Edit(e) => Some(e),
            Self::Save(e) => Some(e),
            _ => None,
        }
    }
}
