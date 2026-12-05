//! Retained line-tool proposal. A commit takes the same geometry that was previewed.
use crate::{dto::*, projection, snapshot_rows::SceneRow};
use ecad_app::*;
use ecad_domain::DrawingPoint;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub(crate) struct LinePreview {
    token: String,
    scene: Vec<SceneRow>,
}
pub(crate) struct LineTool {
    pub(crate) session: String,
    serial: u64,
    pub context: ActionContext,
    pub op: LineOperation,
    proposal: Option<LineModification>,
}
fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("line", e)
}
fn point([x, y]: [String; 2]) -> Result<DrawingPoint, BridgeError> {
    Ok(DrawingPoint {
        x: x.parse().map_err(error)?,
        y: y.parse().map_err(error)?,
    })
}
impl LineTool {
    pub fn new(session: String, context: ActionContext, op: LineOperation) -> Self {
        Self {
            session,
            context,
            op,
            serial: 0,
            proposal: None,
        }
    }
    fn token(&self) -> String {
        format!("{}:{}", self.session, self.serial)
    }
    pub fn preview(
        &mut self,
        s: &Session,
        key: &str,
        first: (String, [String; 2]),
        second: (Option<String>, [String; 2]),
        distance: &str,
    ) -> Result<Response, BridgeError> {
        if key != self.session || self.context.revision != Some(s.revision()) {
            return Err(error("The line tool or document has changed."));
        }
        self.proposal = None;
        self.serial = self
            .serial
            .checked_add(1)
            .ok_or_else(|| error("Preview identity exhausted"))?;
        let source = first.0.parse().map_err(error)?;
        let plan = LineModification::build(
            s,
            self.context
                .view
                .ok_or_else(|| error("Choose a drawing view."))?,
            self.op,
            (source, point(first.1)?),
            (
                second.0.map(|s| s.parse()).transpose().map_err(error)?,
                point(second.1)?,
            ),
            distance
                .parse()
                .map_err(|_| error("Enter a positive distance within drawing range."))?,
            ecad_adapters::RandomIds::polyline().map_err(error)?,
        )
        .map_err(error)?;
        let scene = plan
            .paths()
            .map(|p| {
                let mut row = projection::polyline(s.project(), p);
                // A newly previewed path inherits the first line's stroke before its ID exists.
                if s.project().drawing().polyline(p.id).is_none() {
                    let target = ecad_domain::ObjectRef::Polyline(source);
                    (row.colour, row.width) = crate::properties::stroke(s.project(), target);
                    row.line_pattern = crate::properties::line_pattern(s.project(), target);
                }
                row
            })
            .collect();
        self.proposal = Some(plan);
        Ok(Response {
            line_preview: Some(LinePreview {
                token: self.token(),
                scene,
            }),
            ..Default::default()
        })
    }
    pub fn commit(
        &mut self,
        token: &str,
        input_id: InputId,
    ) -> Result<ActionInvocation, BridgeError> {
        if token != self.token() {
            return Err(error("Refresh the line preview."));
        }
        let plan = self
            .proposal
            .take()
            .ok_or_else(|| error("Pick valid line geometry first."))?;
        Ok(ActionInvocation {
            input_id,
            action: ActionId::new(self.op.action()).expect("builtin"),
            source: InvocationSource::Toolbar,
            repeat: false,
            context: self.context.clone(),
            parameters: ActionParameters::LineModification(Box::new(plan)),
        })
    }
}
