//! Captured symbol-update reviews hold exact body candidates and never reread a recommendation on commit.
use crate::{
    controller::{DesktopBridge, input_id},
    dto::*,
};
use ecad_app::*;
use ecad_domain::*;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::Arc};
fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("symbol_update", e)
}
/// Read-only review/proposal operations and an explicit closed commit.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum SymbolAdoptionRequest {
    /// Capture the selected sheet occurrences and available exact revisions.
    Begin {
        /// Original project revision/view/selection.
        context: serde_json::Value,
    },
    /// Propose explicit mappings against the captured target body.
    Preview {
        /// Captured review identity.
        review: String,
        /// Exact captured target body key.
        target: String,
        /// Complete per-occurrence pin mappings.
        mappings: Vec<AdoptionMapping>,
    },
    /// Commit the current closed proposal.
    Commit {
        /// Exact current proposal token.
        token: String,
        /// Shared monotonic input identity.
        input: String,
    },
}
/// One exact pin-to-real-terminal assignment; geometry never infers this association.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdoptionMapping {
    /// Captured drawing occurrence.
    pub symbol: String,
    /// Target definition-local pin.
    pub pin: String,
    /// Existing real terminal, or unfinished mapping.
    pub terminal: Option<String>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct AdoptionChoice {
    pub body: crate::symbol_workspace::SymbolBodyRow,
    pub source: &'static str,
    pub number: Option<String>,
    pub recommended: bool,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct AdoptionPin {
    pub pin: String,
    pub terminal: String,
    pub number: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct AdoptionTerminal {
    pub id: String,
    pub number: String,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct AdoptionMember {
    pub id: String,
    pub designation: String,
    pub current: crate::symbol_workspace::SymbolBodyRow,
    pub pins: Vec<AdoptionPin>,
    pub terminals: Vec<AdoptionTerminal>,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct AdoptionRow {
    pub review: String,
    pub token: Option<String>,
    pub choices: Vec<AdoptionChoice>,
    pub members: Vec<AdoptionMember>,
    pub message: String,
    pub scene: Vec<SceneRow>,
    pub routes: String,
}
pub(crate) struct AdoptionReview {
    context: ActionContext,
    bodies: BTreeMap<String, Arc<SymbolRevision>>,
    row: AdoptionRow,
    serial: u64,
    proposal: Option<SymbolAdoptionPreview>,
}
impl AdoptionReview {
    pub fn key(&self) -> String {
        format!("{}:{}", self.row.review, self.serial)
    }
    fn response(&self) -> Response {
        Response {
            symbol_adoption: Some(self.row.clone()),
            ..Default::default()
        }
    }
}
impl DesktopBridge {
    pub(crate) fn symbol_adoption_request(
        &mut self,
        request: SymbolAdoptionRequest,
    ) -> Result<Response, BridgeError> {
        match request {
            SymbolAdoptionRequest::Begin { context } => self.begin_symbol_adoption(context),
            SymbolAdoptionRequest::Preview {
                review,
                target,
                mappings,
            } => self.preview_symbol_adoption(&review, &target, mappings),
            SymbolAdoptionRequest::Commit { token, input } => {
                let state = self
                    .symbol_adoption
                    .as_mut()
                    .ok_or_else(|| error("No symbol revision review"))?;
                if state.row.token.as_deref() != Some(&token) {
                    return Err(error("The symbol update proposal changed"));
                }
                let proposal = state
                    .proposal
                    .take()
                    .ok_or_else(|| error("Preview a complete mapping before adopting"))?;
                state.row.token = None;
                let context = state.context.clone();
                let review = self.symbol_adoption.take().expect("validated review");
                let result = self.invoke(ActionInvocation {
                    input_id: input_id(&input)?,
                    action: ActionId::new("drawing.symbol.update").expect("registered"),
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context,
                    parameters: ActionParameters::SymbolAdoption(Box::new(proposal)),
                });
                if result.is_err() {
                    self.symbol_adoption = Some(review);
                }
                result
            }
        }
    }
    fn begin_symbol_adoption(
        &mut self,
        captured: serde_json::Value,
    ) -> Result<Response, BridgeError> {
        let context = self.context(captured)?;
        self.begin_symbol_adoption_context(context)
    }
    pub(crate) fn begin_symbol_adoption_context(
        &mut self,
        context: ActionContext,
    ) -> Result<Response, BridgeError> {
        self.require_no_inspector()?;
        if self.has_active_tools() || self.templates.active || self.symbol_library.pending {
            return Err(error("Finish or cancel the active editor operation first"));
        }
        let action = ActionId::new("drawing.symbol.update").expect("registered");
        if !self
            .registry
            .state(&action, &context, Some(self.document.session()))
            .enabled()
        {
            return Err(error(
                "Select symbols from one definition on the active sheet",
            ));
        }
        let (_, ids) =
            symbol_adoption_selection(self.document.session().project(), &context.selection)
                .map_err(error)?;
        let library = self.symbol_library.load();
        let library_available = library.is_ok();
        let message = match library {
            Ok(()) => {
                "Choose an exact revision. Existing placements stay pinned until Adopt.".into()
            }
            Err(e) => {
                format!("Library unavailable: {e}. Project-bundled revisions remain available.")
            }
        };
        let project = self.document.session().project();
        let definition = project
            .symbol_representation(*ids.first().expect("nonempty"))
            .expect("checked")
            .symbol
            .definition;
        let mut bodies = BTreeMap::new();
        let mut choices = vec![];
        for body in project
            .symbol_revisions()
            .filter(|b| b.reference().definition == definition)
        {
            let key = crate::symbol_workspace::key(body.reference());
            bodies.insert(key, Arc::new(body.clone()));
            choices.push(AdoptionChoice {
                body: crate::symbol_library::body_row(body),
                source: "project",
                number: None,
                recommended: false,
            });
        }
        if library_available {
            self.validate_library_project(self.symbol_library.catalog())?;
            let catalog = self.symbol_library.catalog();
            if !catalog.metadata(definition).is_some_and(|m| m.removed) {
                for body in catalog
                    .revisions()
                    .filter(|b| b.reference().definition == definition)
                {
                    let key = crate::symbol_workspace::key(body.reference());
                    choices.retain(|c| c.body.key != key);
                    bodies.insert(key, Arc::new(body.clone()));
                    choices.push(AdoptionChoice {
                        body: crate::symbol_library::body_row(body),
                        source: "library",
                        number: catalog
                            .revision_number(body.reference())
                            .map(|n| n.to_string()),
                        recommended: catalog.recommended(definition) == Some(body.reference()),
                    });
                }
            }
        }
        choices.sort_by(|a, b| {
            b.recommended
                .cmp(&a.recommended)
                .then_with(|| {
                    b.number
                        .as_deref()
                        .unwrap_or("")
                        .parse::<u32>()
                        .unwrap_or(0)
                        .cmp(
                            &a.number
                                .as_deref()
                                .unwrap_or("")
                                .parse::<u32>()
                                .unwrap_or(0),
                        )
                })
                .then(a.body.key.cmp(&b.body.key))
        });
        let members = ids
            .iter()
            .map(|id| {
                let r = project.symbol_representation(*id).expect("checked");
                let device = project.device(r.device).expect("validated");
                AdoptionMember {
                    id: id.to_string(),
                    designation: device.designation().into(),
                    current: crate::symbol_library::body_row(
                        project.symbol_revision(r.symbol).expect("bundled"),
                    ),
                    pins: r
                        .pins
                        .iter()
                        .map(|(pin, m)| AdoptionPin {
                            pin: pin.to_string(),
                            terminal: m.terminal.to_string(),
                            number: device
                                .terminals()
                                .find(|t| t.id() == m.terminal)
                                .expect("real")
                                .number()
                                .into(),
                        })
                        .collect(),
                    terminals: device
                        .terminals()
                        .map(|t| AdoptionTerminal {
                            id: t.id().to_string(),
                            number: t.number().into(),
                        })
                        .collect(),
                }
            })
            .collect();
        self.move_serial = self
            .move_serial
            .checked_add(1)
            .ok_or_else(|| error("Review identity exhausted"))?;
        let review = format!(
            "symbol-update:{}:{}:{}",
            self.document.session().revision().epoch().get(),
            self.document.session().revision().get(),
            self.move_serial
        );
        self.symbol_adoption = Some(AdoptionReview {
            context,
            bodies,
            row: AdoptionRow {
                review,
                token: None,
                choices,
                members,
                message,
                scene: vec![],
                routes: "0".into(),
            },
            serial: 0,
            proposal: None,
        });
        Ok(self.symbol_adoption.as_ref().expect("installed").response())
    }
    fn preview_symbol_adoption(
        &mut self,
        review: &str,
        target: &str,
        rows: Vec<AdoptionMapping>,
    ) -> Result<Response, BridgeError> {
        let state = self
            .symbol_adoption
            .as_mut()
            .ok_or_else(|| error("No symbol revision review"))?;
        state.row.token = None;
        state.proposal = None;
        state.row.scene.clear();
        if state.row.review != review
            || state.context.revision != Some(self.document.session().revision())
        {
            return Err(error(
                "The project changed; reopen the symbol revision review",
            ));
        }
        let body = state
            .bodies
            .get(target)
            .cloned()
            .ok_or_else(|| error("Choose a revision captured by this review"))?;
        for member in &state.row.members {
            if body.pins().len() != member.terminals.len() {
                return Err(error(format!(
                    "{}: revision has {} pins, device has {} terminals. Edit the device terminals separately before adopting.",
                    member.designation,
                    body.pins().len(),
                    member.terminals.len()
                )));
            }
        }
        let mut mappings = SymbolAdoptionMappings::new();
        for row in rows {
            let symbol = row.symbol.parse().map_err(error)?;
            let pin = row.pin.parse().map_err(error)?;
            let terminal = row
                .terminal
                .ok_or_else(|| error("Choose an existing terminal for every target pin"))?
                .parse()
                .map_err(error)?;
            if mappings
                .entry(symbol)
                .or_default()
                .insert(pin, terminal)
                .is_some()
            {
                return Err(error("A pin mapping was supplied twice"));
            }
        }
        let proposal = preview_symbol_adoption(
            self.document.session(),
            state.context.selection.clone(),
            body,
            mappings,
        )
        .map_err(error)?;
        state.serial = state
            .serial
            .checked_add(1)
            .ok_or_else(|| error("Proposal identity exhausted"))?;
        let candidate = proposal.candidate();
        let (_, ids) =
            symbol_adoption_selection(candidate, &state.context.selection).map_err(error)?;
        let layout = candidate
            .symbol_layout(ids.iter().copied())
            .map_err(error)?;
        let mut shown = ids;
        for route in &layout.routes.routes {
            for anchor in route.anchors.into_iter().flatten() {
                if let Some(owner) = candidate.symbol_anchor_owner(anchor) {
                    shown.insert(owner);
                }
            }
        }
        let mut scene = vec![];
        for id in shown {
            let r = candidate.symbol_representation(id).expect("owned");
            scene.push(crate::symbol_rows::symbol(candidate, r));
            for m in r.pins.values() {
                scene.push(crate::symbol_rows::anchor(
                    candidate,
                    candidate
                        .drawing()
                        .terminal_anchor(m.anchor)
                        .expect("owned"),
                ));
            }
        }
        scene.extend(
            layout
                .routes
                .routes
                .iter()
                .map(|r| crate::projection::route(candidate, r)),
        );
        state.row.scene = scene;
        state.row.routes = proposal.routes().len().to_string();
        state.row.token = Some(format!("{}:{}", state.row.review, state.serial));
        state.proposal = Some(proposal);
        Ok(state.response())
    }
}
