//! Wire and cable path transport delegates geometry and command ownership to the headless application.
use crate::{
    controller::{DesktopBridge, input_id},
    dto::*,
    path_edit_draft::PathEditDraft,
};
use ecad_app::*;
use serde::{Deserialize, Serialize};
/// Transient route-edit operations; exact coordinates and identities cross as strings.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum RouteSegmentRequest {
    /// Capture a route and its original segment; absence of a pointer opens numeric editing.
    Begin {
        /// Original view/selection/revision.
        context: serde_json::Value,
        /// Captured pointer position in micrometres.
        start: Option<[String; 2]>,
        /// Explicit grabbed route for a selected group.
        #[serde(default)]
        reference: Option<String>,
        /// Explicit original interior vertex index; absence edits a segment.
        #[serde(default)]
        vertex: Option<usize>,
        /// Inclusive document-space hit tolerance.
        #[serde(default)]
        tolerance_um: u32,
    },
    /// Select another original segment for exact numeric editing.
    Choose {
        /// Original tool identity.
        session: String,
        /// Index at the captured route revision.
        index: usize,
        /// Choose an interior vertex instead of a segment.
        #[serde(default)]
        vertex: bool,
    },
    /// Update exact perpendicular coordinate or pointer displacement.
    Preview {
        /// Original tool identity.
        session: String,
        /// Strict pointer/coordinate proposal.
        placement: serde_json::Value,
    },
    /// Consume one closed valid proposal.
    Commit {
        /// Current closed proposal token.
        token: String,
        /// Shared monotonic input identity.
        input: String,
    },
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct RouteSegmentRow {
    pub cable: bool,
    pub group_count: usize,
    pub session: String,
    pub token: String,
    pub segment: usize,
    pub vertex: Option<usize>,
    pub position: [String; 2],
    pub segments: usize,
    pub horizontal: bool,
    pub coordinate: String,
    pub scene: Vec<SceneRow>,
}
impl DesktopBridge {
    pub(crate) fn route_segment_request(
        &mut self,
        request: RouteSegmentRequest,
    ) -> Result<Response, BridgeError> {
        match request {
            RouteSegmentRequest::Begin {
                context,
                start,
                reference,
                vertex,
                tolerance_um,
            } => {
                let context = self.context(context)?;
                if self.has_active_tools() {
                    return Err(BridgeError::new(
                        "route_segment",
                        "Finish or cancel the active tool first",
                    ));
                }
                let id = ActionId::new("drawing.route.edit_segment").expect("registered");
                if let Some(reason) = self
                    .registry
                    .state(&id, &context, Some(self.document.session()))
                    .disabled
                {
                    return Err(BridgeError::new("route_segment", format!("{reason:?}")));
                }
                self.move_serial = self
                    .move_serial
                    .checked_add(1)
                    .ok_or_else(|| BridgeError::new("route_segment", "Tool identity exhausted"))?;
                let draft = PathEditDraft::begin(
                    self.document.session(),
                    context,
                    start,
                    reference,
                    vertex,
                    tolerance_um,
                    self.move_serial,
                )?;
                let reply = draft.response();
                self.route_segment_draft = Some(draft);
                Ok(reply)
            }
            RouteSegmentRequest::Choose {
                session,
                index,
                vertex,
            } => self
                .route_segment_draft
                .as_mut()
                .ok_or_else(|| BridgeError::new("route_segment", "No active path edit"))?
                .choose(self.document.session(), &session, index, vertex),
            RouteSegmentRequest::Preview { session, placement } => self
                .route_segment_draft
                .as_mut()
                .ok_or_else(|| BridgeError::new("route_segment", "No active path edit"))?
                .update(self.document.session(), &session, placement),
            RouteSegmentRequest::Commit { token, input } => {
                let (context, preview) = self
                    .route_segment_draft
                    .as_mut()
                    .ok_or_else(|| BridgeError::new("route_segment", "No active path edit"))?
                    .take(&token)?;
                let result = self.invoke(ActionInvocation {
                    input_id: input_id(&input)?,
                    action: ActionId::new("drawing.route.edit_segment").expect("registered"),
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context,
                    parameters: preview,
                });
                self.route_segment_draft = None;
                result
            }
        }
    }
    pub(crate) fn drawing_actions(
        &self,
        captured: serde_json::Value,
    ) -> Result<Response, BridgeError> {
        let context = self.context(captured)?;
        let mut reasons = std::collections::BTreeMap::new();
        let states = [
            "drawing.selection.move",
            "drawing.selection.rotate",
            "drawing.selection.mirror",
            "drawing.selection.delete",
            "drawing.selection.remove_from_drawing",
            "drawing.route.edit_segment",
            "drawing.selection.copy",
            "drawing.selection.paste",
            "drawing.connection.convert",
            "drawing.symbol.update",
            "drawing.conductor.termination",
            "project.wires.number",
            "project.subsystems.make_local",
            "project.subsystems.forget_ancestry",
            "selection.find_in_explorer",
            "drawing.selection.other",
            "selection.locate_on_drawing",
            "reports.trace",
            "reports.continuity",
        ]
        .into_iter()
        .map(|name| {
            let id = ActionId::new(name).expect("registered");
            let state = self
                .registry
                .state(&id, &context, Some(self.document.session()));
            reasons.insert(
                name.into(),
                state.disabled.as_ref().map(|r| match r {
                    ActionDisabled::DrawingDelete(error) => format!("DrawingDelete: {error}"),
                    ActionDisabled::ClipboardEmpty => "Copy drawing objects first".into(),
                    ActionDisabled::DrawingRepresentationRequired
                        if name == "drawing.selection.copy" =>
                    {
                        "Select objects on this sheet to copy".into()
                    }
                    other => format!("{other:?}"),
                }),
            );
            (name.into(), state.enabled())
        })
        .collect();
        Ok(Response {
            drawing_actions: Some(states),
            drawing_action_reasons: Some(reasons),
            ..Response::default()
        })
    }
}
