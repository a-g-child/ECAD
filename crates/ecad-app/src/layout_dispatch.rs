//! Layout/movement outcomes after common action validation; exact previews and undo remain authoritative.
use crate::*;
pub(crate) fn dispatch<S: VersionedProjectStore>(
    handler: ActionHandler,
    parameters: ActionParameters,
    action: &ActionId,
    context: &ActionContext,
    document: &mut Document<S>,
) -> Result<ActionOutcome, ActionDispatchError<S::Error>> {
    let revision = context.revision.expect("validated revision");
    let request = |kind, settings| {
        ActionOutcome::Request(Box::new(ActionRequest {
            action: action.clone(),
            kind,
            context: context.clone(),
            settings,
        }))
    };
    Ok(match (handler, parameters) {
        (
            ActionHandler::MoveSelection,
            ActionParameters::PreviewMove {
                reference,
                placement,
            },
        ) => ActionOutcome::MovePreview(Box::new(
            preview_move(
                document.session(),
                context.selection.iter().copied(),
                reference,
                placement,
            )
            .map_err(ActionDispatchError::MovePreview)?,
        )),
        (ActionHandler::MoveSelection, ActionParameters::CommitMove(preview)) => {
            if preview.layout().selection() != &context.selection
                || Some(preview.layout().view()) != context.view
            {
                return Err(ActionDispatchError::WrongParameters);
            }
            ActionOutcome::Edited(
                document
                    .apply_layout_preview(preview.into_layout())
                    .map_err(ActionDispatchError::Edit)?,
            )
        }
        (ActionHandler::RotateSelection, ActionParameters::None) => {
            request(ActionRequestKind::RotateSelection, None)
        }
        (ActionHandler::MirrorSelection, ActionParameters::None) => {
            request(ActionRequestKind::MirrorSelection, None)
        }
        (ActionHandler::MoveSelection, ActionParameters::None) => {
            request(ActionRequestKind::MoveSelection, None)
        }
        (ActionHandler::AlignSelection, ActionParameters::None) => {
            request(ActionRequestKind::AlignSelection, None)
        }
        (ActionHandler::DistributeSelection, ActionParameters::None) => {
            request(ActionRequestKind::DistributeSelection, None)
        }
        (
            ActionHandler::MoveSelection
            | ActionHandler::RotateSelection
            | ActionHandler::MirrorSelection
            | ActionHandler::AlignSelection
            | ActionHandler::DistributeSelection,
            ActionParameters::Layout(operation),
        ) => {
            if !handler.accepts_layout(operation) {
                return Err(ActionDispatchError::WrongParameters);
            }
            let plan = layout_plan(
                document.session().project(),
                context.selection.iter().copied(),
                operation,
            )
            .map_err(ActionDispatchError::Layout)?;
            ActionOutcome::Edited(
                document
                    .execute_batch(revision, plan.commands)
                    .map_err(ActionDispatchError::Edit)?,
            )
        }
        (
            ActionHandler::MoveSelection
            | ActionHandler::RotateSelection
            | ActionHandler::MirrorSelection
            | ActionHandler::AlignSelection
            | ActionHandler::DistributeSelection,
            ActionParameters::PreviewLayout(operation),
        ) => {
            if !handler.accepts_layout(operation) {
                return Err(ActionDispatchError::WrongParameters);
            }
            ActionOutcome::LayoutPreview(Box::new(
                preview_layout(
                    document.session(),
                    context.selection.iter().copied(),
                    operation,
                )
                .map_err(ActionDispatchError::Layout)?,
            ))
        }
        (
            ActionHandler::MoveSelection
            | ActionHandler::RotateSelection
            | ActionHandler::MirrorSelection
            | ActionHandler::AlignSelection
            | ActionHandler::DistributeSelection,
            ActionParameters::CommitLayout(preview),
        ) => {
            if !handler.accepts_layout(preview.operation())
                || preview.selection() != &context.selection
                || Some(preview.view()) != context.view
            {
                return Err(ActionDispatchError::WrongParameters);
            }
            ActionOutcome::Edited(
                document
                    .apply_layout_preview(preview)
                    .map_err(ActionDispatchError::Edit)?,
            )
        }
        _ => return Err(ActionDispatchError::WrongParameters),
    })
}
