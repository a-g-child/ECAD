//! Read-only, exact-identity navigation between project drawing and explorer surfaces.
use crate::*;
use ecad_domain::{ObjectRef, Project, SheetId, ViewId};

pub(crate) fn drawing_view(project: &Project, target: ObjectRef) -> Option<ViewId> {
    let drawing = project.drawing();
    match target {
        ObjectRef::ObjectLabel(owner) => {
            project.object_label_base(owner).ok().map(|(view, _)| view)
        }
        ObjectRef::Label(id) => drawing.label(id).map(|o| o.view),
        ObjectRef::Polyline(id) => drawing.polyline(id).map(|o| o.view),
        ObjectRef::Picture(id) => drawing.picture(id).map(|o| o.view),
        ObjectRef::Anchor(id) => drawing.terminal_anchor(id).map(|o| o.view),
        ObjectRef::Route(id) => drawing.route(id).map(|o| o.view),
        ObjectRef::Symbol(id) => project.symbol_representation(id).map(|o| o.view),
        _ => None,
    }
}
/// Prefer the captured matching sheet; otherwise require one unambiguous attached sheet.
pub(crate) fn drawing_sheet(
    project: &Project,
    target: ObjectRef,
    preferred: Option<SheetId>,
) -> Option<SheetId> {
    let view = drawing_view(project, target)?;
    let candidates = || {
        project
            .sheets()
            .iter()
            .filter(|s| s.placement.as_ref().is_some_and(|p| p.view == view))
    };
    if let Some(sheet) = preferred.and_then(|id| candidates().find(|s| s.id == id)) {
        return Some(sheet.id);
    }
    let mut sheets = candidates();
    let first = sheets.next()?;
    sheets.next().is_none().then_some(first.id)
}

/// One real drawing representation on one explicitly attached sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawingDestination {
    /// Stable drawing identity, never the physical source's identity.
    pub target: ObjectRef,
    /// Source-coordinate view containing this representation.
    pub view: ViewId,
    /// Exact sheet displaying that view; repeated view placements remain separate choices.
    pub sheet: SheetId,
}
/// Discover attached drawing appearances using typed ownership, not geometry or names.
///
/// Sheet order is document order; representation order follows the model's stable indexes.
/// Unattached views and reusable source bodies are not navigation destinations.
pub fn drawing_destinations(project: &Project, source: ObjectRef) -> Vec<DrawingDestination> {
    let mut representations = Vec::new();
    if let Some(view) = drawing_view(project, source) {
        representations.push((source, view));
    } else {
        for symbol in project.symbol_representations() {
            if source == ObjectRef::Device(symbol.device) {
                representations.push((ObjectRef::Symbol(symbol.id), symbol.view));
            }
        }
        for anchor in project.drawing().terminal_anchors() {
            if source == ObjectRef::Terminal(anchor.terminal)
                || project
                    .terminal_owner(anchor.terminal)
                    .is_some_and(|id| source == ObjectRef::Device(id))
            {
                representations.push((ObjectRef::Anchor(anchor.id), anchor.view));
            }
        }
        for route in project.drawing().routes() {
            if source == ObjectRef::Conductor(route.conductor)
                || project
                    .conductor_cable(route.conductor)
                    .is_some_and(|id| source == ObjectRef::Cable(id))
            {
                representations.push((ObjectRef::Route(route.id), route.view));
            }
        }
    }
    project
        .sheets()
        .iter()
        .flat_map(|sheet| {
            representations.iter().filter_map(move |&(target, view)| {
                sheet
                    .placement
                    .as_ref()
                    .is_some_and(|p| p.view == view)
                    .then_some(DrawingDestination {
                        target,
                        view,
                        sheet: sheet.id,
                    })
            })
        })
        .collect()
}
pub(crate) fn locate_request<E>(
    project: &Project,
    context: &ActionContext,
    parameters: ActionParameters,
) -> Result<ActionRequestKind, ActionDispatchError<E>> {
    let source = *context
        .selection
        .first()
        .ok_or(ActionDispatchError::WrongParameters)?;
    match parameters {
        ActionParameters::DrawingDestination(destination) => {
            if !drawing_destinations(project, source).contains(&destination) {
                return Err(ActionDispatchError::WrongParameters);
            }
            Ok(ActionRequestKind::LocateOnDrawing {
                target: destination.target,
                sheet: destination.sheet,
            })
        }
        ActionParameters::None => {
            if let Some(sheet) = drawing_sheet(project, source, context.sheet) {
                Ok(ActionRequestKind::LocateOnDrawing {
                    target: source,
                    sheet,
                })
            } else {
                Ok(ActionRequestKind::ChooseDrawingDestination)
            }
        }
        _ => Err(ActionDispatchError::WrongParameters),
    }
}

pub(crate) fn disabled(
    project: &Project,
    context: &ActionContext,
    drawing: bool,
) -> Option<ActionDisabled> {
    if context.tool_active {
        return Some(ActionDisabled::ActiveTool);
    }
    if context.selection.is_empty() {
        return Some(ActionDisabled::NoSelection);
    }
    if context.selection.len() != 1 {
        return Some(ActionDisabled::SingleSelectionRequired);
    }
    let target = *context
        .selection
        .first()
        .expect("validated single selection");
    if project.require_object(target).is_err() {
        return Some(ActionDisabled::MissingTarget(target));
    }
    if drawing && drawing_destinations(project, target).is_empty() {
        return Some(ActionDisabled::DrawingRepresentationRequired);
    }
    None
}
