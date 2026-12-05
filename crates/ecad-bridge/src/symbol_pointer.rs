//! Retained symbol proposals: hovering never creates equipment, and commit consumes exact geometry.
use crate::{dto::*, symbol_placement::SymbolProposal};
use ecad_app::*;
use ecad_domain::*;
pub(crate) struct SymbolPointer {
    context: ActionContext,
    identity: String,
    serial: u64,
    proposal: SymbolProposal,
    row: TextPlacementRow,
    held: Option<crate::placement::HeldSnap>,
}
impl SymbolPointer {
    pub fn begin(
        session: &Session,
        context: ActionContext,
        proposal: SymbolProposal,
        text: String,
        serial: u64,
    ) -> Result<Self, BridgeError> {
        if context.tool_active {
            return Err(BridgeError::new(
                "tool",
                "Finish or cancel the current tool first",
            ));
        }
        let identity = format!(
            "symbol:{}:{}:{serial}",
            session.revision().epoch().get(),
            session.revision().get()
        );
        let origin = proposal.representation.origin;
        Ok(Self {
            context,
            identity: identity.clone(),
            serial: 0,
            proposal,
            held: None,
            row: TextPlacementRow {
                placement: MoveRow {
                    session: identity,
                    token: String::new(),
                    x: origin.x.to_string(),
                    y: origin.y.to_string(),
                    scene: vec![],
                    candidates: 0,
                    chosen: None,
                    snap: None,
                    snap_sources: Vec::new(),
                },
                text,
                valid: false,
            },
        })
    }
    pub fn update(
        &mut self,
        session: &Session,
        identity: &str,
        value: serde_json::Value,
    ) -> Result<Response, BridgeError> {
        if identity != self.identity {
            return Err(BridgeError::new("symbol", "Symbol placement was replaced"));
        }
        let held = self.held.take();
        self.row.valid = false;
        self.row.placement.scene.clear();
        self.serial = self
            .serial
            .checked_add(1)
            .ok_or_else(|| BridgeError::new("symbol", "Proposal identity exhausted"))?;
        if self.context.revision != Some(session.revision()) {
            return Err(BridgeError::new(
                "stale",
                "Document changed during symbol placement",
            ));
        }
        let input: TextPlacementInput =
            serde_json::from_value(value).map_err(|e| BridgeError::new("symbol", e))?;
        let cursor = crate::placement::resolve(
            session,
            self.proposal.representation.view,
            crate::placement::CursorInput {
                grid: input.grid,
                x: input.x,
                y: input.y,
                exact: input.exact,
                suppressed: input.suppressed,
                candidate: input.candidate,
                tolerance_um: input.tolerance_um,
            },
            held,
        )?;
        let mut proposal = self.proposal.clone();
        proposal.representation.origin = cursor.position;
        if let Some(device) = &proposal.device {
            let mut next =
                Device::new(device.id(), input.text.clone(), device.terminals().cloned())
                    .map_err(|e| BridgeError::new("device", e))?
                    .with_kind(device.kind())
                    .with_connectors(device.connectors().cloned().collect())
                    .map_err(|e| BridgeError::new("connector", e))?;
            if let Some(scope) = device.subsystem() {
                next = next.in_subsystem(scope);
            }
            proposal.device = Some(next);
        }
        let plan = proposal.plan(session.project())?;
        let mut scene = vec![crate::symbol_rows::symbol(
            &plan.candidate,
            &proposal.representation,
        )];
        for pin in proposal.representation.pins.values() {
            let anchor = plan
                .candidate
                .drawing()
                .terminal_anchor(pin.anchor)
                .expect("validated pin");
            scene.push(crate::symbol_rows::anchor(&plan.candidate, anchor));
        }
        self.proposal = proposal;
        self.held = cursor.held;
        self.row = TextPlacementRow {
            placement: MoveRow {
                session: self.identity.clone(),
                token: self.token(),
                x: cursor.position.x.to_string(),
                y: cursor.position.y.to_string(),
                scene,
                candidates: cursor.candidates,
                chosen: cursor.chosen,
                snap: cursor.snap,
                snap_sources: cursor.snap_sources,
            },
            text: input.text,
            valid: true,
        };
        Ok(self.response())
    }
    fn token(&self) -> String {
        format!("{}:{}", self.identity, self.serial)
    }
    pub fn take(
        &mut self,
        token: &str,
    ) -> Result<(ActionContext, ActionParameters, ActionId), BridgeError> {
        if !self.row.valid || token != self.token() {
            return Err(BridgeError::new(
                "symbol",
                "Review a current valid symbol placement before applying",
            ));
        }
        self.row.valid = false;
        let action = ActionId::new(if self.proposal.device.is_some() {
            "drawing.device.place"
        } else {
            "drawing.symbol.place"
        })
        .expect("registered");
        Ok((
            self.context.clone(),
            self.proposal.clone().parameters(),
            action,
        ))
    }
    pub fn response(&self) -> Response {
        Response {
            symbol_placement: Some(self.row.clone()),
            ..Response::default()
        }
    }
}
