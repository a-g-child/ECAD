//! Strict wire transport and controller orchestration; captured proposal contents stay in Rust.
use crate::{
    controller::{DesktopBridge, input_id},
    dto::*,
    wire_draft::WireDraft,
};
use ecad_app::*;
use serde::{Deserialize, Serialize};
/// One scoped connection-tool request; identities/exact coordinates cross as strings.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum WireRequest {
    /// Resume a captured, genuinely free route endpoint without changing identity.
    Continue {
        /// Original revision/view and sole selected route.
        context: serde_json::Value,
        /// Captured original route identity.
        route: String,
        /// Exact A or B endpoint.
        end: String,
        /// Original grabbed position in exact document micrometres.
        start: [String; 2],
        /// Inclusive document-space endpoint hit tolerance.
        tolerance_um: u32,
    },
    /// Begin a transient tool on the captured sheet/view.
    Begin {
        /// Original drawing context.
        context: serde_json::Value,
        /// Choose an existing conductor before its placed terminal anchors; never creates one.
        #[serde(default)]
        route_existing: bool,
        /// Draw a single-contact overview cable.
        #[serde(default)]
        overview: bool,
    },
    /// Choose an exact existing conductor in a retained conductor-first tool.
    Choose {
        /// Original tool lifetime.
        session: String,
        /// Real existing conductor identity.
        conductor: String,
    },
    /// Replace the pending proposal with complete accepted click intent and current hover.
    Preview {
        /// Retained tool identity.
        session: String,
        /// Exact immutable proposal input.
        placement: serde_json::Value,
    },
    /// Consume the latest valid closed proposal once.
    Commit {
        /// Latest proposal token.
        token: String,
        /// Shared monotonic input ID.
        input: String,
    },
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct WireMatch {
    pub id: String,
    pub label: String,
    pub route: Option<String>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct WireRow {
    pub cable: bool,
    pub join_notices: Vec<String>,
    pub removed: Vec<Target>,
    pub origin: Option<[String; 2]>,
    pub continuing: bool,
    pub route_choices: Vec<crate::route_choices::RouteChoice>,
    pub route_existing: bool,
    pub selected_conductor: Option<String>,
    pub existing_route: Option<String>,
    pub connector: Option<crate::wire_connector::WireConnector>,
    pub session: String,
    pub token: String,
    pub scene: Vec<SceneRow>,
    pub cursor: [String; 2],
    pub valid: bool,
    pub message: String,
    pub matches: Vec<WireMatch>,
}
impl DesktopBridge {
    pub(crate) fn wire_request(&mut self, request: WireRequest) -> Result<Response, BridgeError> {
        match request {
            WireRequest::Continue {
                context,
                route,
                end,
                start,
                tolerance_um,
            } => {
                let context = self.context(context)?;
                if self.has_active_tools() {
                    return Err(BridgeError::new(
                        "wire",
                        "Finish or cancel the active tool first",
                    ));
                }
                let id = ActionId::new("drawing.conductor.create").expect("registered");
                if !self
                    .registry
                    .state(&id, &context, Some(self.document.session()))
                    .enabled()
                {
                    return Err(BridgeError::new("wire", "Choose an editable drawing sheet"));
                }
                let route = route.parse().map_err(|e| BridgeError::new("wire", e))?;
                let end = match end.as_str() {
                    "A" => ecad_domain::End::A,
                    "B" => ecad_domain::End::B,
                    _ => return Err(BridgeError::new("wire", "Choose end A or B")),
                };
                self.move_serial = self
                    .move_serial
                    .checked_add(1)
                    .ok_or_else(|| BridgeError::new("wire", "Tool identity exhausted"))?;
                let draft = WireDraft::continuing(
                    self.document.session(),
                    context,
                    route,
                    end,
                    self.move_serial,
                    start,
                    tolerance_um,
                )?;
                let reply = draft.response();
                self.wire_draft = Some(draft);
                Ok(reply)
            }
            WireRequest::Begin {
                context,
                route_existing,
                overview,
            } => {
                let context = self.context(context)?;
                if self.has_active_tools() {
                    return Err(BridgeError::new(
                        "wire",
                        "Finish or cancel the active tool first",
                    ));
                }
                if overview && route_existing {
                    return Err(BridgeError::new("wire", "Choose one drawing tool"));
                }
                let id = ActionId::new(if overview {
                    "drawing.cable.create"
                } else if route_existing {
                    "drawing.route.create"
                } else {
                    "drawing.conductor.create"
                })
                .expect("action");
                if let Some(reason) = self
                    .registry
                    .state(&id, &context, Some(self.document.session()))
                    .disabled
                {
                    return Err(BridgeError::new("wire", format!("{reason:?}")));
                }
                self.move_serial = self
                    .move_serial
                    .checked_add(1)
                    .ok_or_else(|| BridgeError::new("wire", "Tool identity exhausted"))?;
                let mut draft = WireDraft::begin(
                    self.document.session(),
                    context,
                    self.move_serial,
                    route_existing,
                )?;
                draft.set_overview(overview);
                let reply = draft.response();
                self.wire_draft = Some(draft);
                Ok(reply)
            }
            WireRequest::Choose { session, conductor } => {
                let draft = self
                    .wire_draft
                    .as_mut()
                    .ok_or_else(|| BridgeError::new("route", "No active routing tool"))?;
                draft.choose(self.document.session(), &session, &conductor)?;
                Ok(draft.response())
            }
            WireRequest::Preview { session, placement } => self
                .wire_draft
                .as_mut()
                .ok_or_else(|| BridgeError::new("wire", "No active connection tool"))?
                .update(self.document.session(), &session, placement),
            WireRequest::Commit { token, input } => {
                let action = self
                    .wire_draft
                    .as_ref()
                    .ok_or_else(|| BridgeError::new("wire", "No active tool"))?
                    .action();
                let (context, preview) = self
                    .wire_draft
                    .as_mut()
                    .ok_or_else(|| BridgeError::new("wire", "No active connection tool"))?
                    .take(&token)?;
                let result = self.invoke(ActionInvocation {
                    input_id: input_id(&input)?,
                    action: ActionId::new(action).expect("action"),
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context,
                    parameters: preview,
                });
                self.wire_draft = None;
                result
            }
        }
    }
}
