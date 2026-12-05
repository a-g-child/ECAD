//! Path-edit commits after central input/registry checks, retaining exact captured owners and indices.
use crate::*;
pub(crate) fn commit<S: VersionedProjectStore>(
    document: &mut Document<S>,
    context: &ActionContext,
    parameters: ActionParameters,
) -> Result<ActionOutcome, ActionDispatchError<S::Error>> {
    let revision = context.revision.expect("validated revision");
    Ok(match parameters {
        ActionParameters::CablePath(preview) => {
            if !context.cable_segments.is_empty()
                || !context.route_segments.is_empty()
                || preview.revision() != revision
                || context.view != Some(preview.link().view)
                || context.selection != [ecad_domain::ObjectRef::Cable(preview.link().cable)].into()
            {
                return Err(ActionDispatchError::WrongParameters);
            }
            let target = ecad_domain::ObjectRef::Cable(preview.link().cable);
            document
                .execute_batch(revision, preview.commands())
                .map_err(ActionDispatchError::Edit)?;
            ActionOutcome::Selection(vec![target])
        }
        ActionParameters::RouteSegment(preview) => {
            let selected: std::collections::BTreeSet<_> = preview
                .routes()
                .iter()
                .map(|r| ecad_domain::ObjectRef::Route(r.id))
                .collect();
            if !context.cable_segments.is_empty()
                || preview.revision() != revision
                || preview
                    .routes()
                    .iter()
                    .any(|r| Some(r.view) != context.view)
                || context.selection != selected
                || preview.segments() != &context.route_segments
            {
                return Err(ActionDispatchError::WrongParameters);
            }
            document
                .execute_batch(
                    revision,
                    preview
                        .routes()
                        .iter()
                        .map(|r| Command::Route(RouteCommand::Replace(r.clone())))
                        .collect(),
                )
                .map_err(ActionDispatchError::Edit)?;
            ActionOutcome::Selection(selected.into_iter().collect())
        }
        ActionParameters::ConnectionSegments(preview) => {
            if preview.revision != document.session().revision()
                || context.revision != Some(preview.revision)
                || context.view != Some(preview.view)
                || context.selection != preview.selection
                || context.route_segments != preview.wires
                || context.cable_segments != preview.cables
            {
                return Err(ActionDispatchError::WrongParameters);
            }
            document
                .execute_batch(preview.revision, preview.commands)
                .map_err(ActionDispatchError::Edit)?;
            ActionOutcome::Selection(preview.selection.into_iter().collect())
        }
        _ => return Err(ActionDispatchError::WrongParameters),
    })
}
