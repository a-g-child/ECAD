//! Retained electrical cut proposals: explicit review, captured identities and lifecycle guards.
use crate::{
    controller::{DesktopBridge, input_id},
    dto::*,
};
use ecad_app::*;
use ecad_domain::*;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub(crate) struct RouteCutRow {
    pub token: String,
    pub index: usize,
    pub removed: Vec<Target>,
    pub pieces: Vec<SceneRow>,
    pub notices: Vec<String>,
}
pub(crate) struct RouteCutReview {
    pub context: ActionContext,
    pub row: RouteCutRow,
    pub proposal: RouteCutPreview,
}
impl RouteCutReview {
    pub fn key(&self) -> String {
        self.row.token.clone()
    }
}
impl DesktopBridge {
    pub(crate) fn begin_route_cut(
        &mut self,
        context: ActionContext,
    ) -> Result<Response, BridgeError> {
        self.require_no_inspector()?;
        if self.has_active_tools() {
            return Err(BridgeError::new(
                "route_cut",
                "Finish or cancel the active tool first",
            ));
        }
        let route = match context
            .selection
            .iter()
            .next()
            .filter(|_| context.selection.len() == 1)
        {
            Some(ObjectRef::Route(id)) => *id,
            _ => return Err(BridgeError::new("route_cut", "Select one wire section")),
        };
        let index = context
            .route_segment
            .ok_or_else(|| BridgeError::new("route_cut", "Select one wire section"))?;
        let project = self.document.session().project();
        let original = project
            .drawing()
            .route(route)
            .ok_or_else(|| BridgeError::new("route_cut", "The wire path is unavailable"))?;
        let other = project
            .drawing()
            .conductor_routes(original.conductor)
            .filter(|r| r.id != route)
            .map(|r| r.id)
            .collect();
        let preview = preview_route_cut(
            self.document.session(),
            route,
            index,
            ecad_adapters::RandomIds::conductor().map_err(|e| BridgeError::new("identity", e))?,
            ecad_adapters::RandomIds::route().map_err(|e| BridgeError::new("identity", e))?,
            other,
        )
        .map_err(|e| BridgeError::new("route_cut", crate::wire_feedback::model(project, e)))?;
        self.move_serial = self
            .move_serial
            .checked_add(1)
            .ok_or_else(|| BridgeError::new("route_cut", "Review identity exhausted"))?;
        let row = RouteCutRow {
            token: format!(
                "route-cut:{}:{}:{}",
                preview.revision().epoch().get(),
                preview.revision().get(),
                self.move_serial
            ),
            index,
            removed: vec![Target::from(ObjectRef::Route(route))],
            pieces: preview
                .selected()
                .iter()
                .filter_map(|target| match target {
                    ObjectRef::Route(id) => preview
                        .candidate()
                        .drawing()
                        .route(*id)
                        .map(|r| crate::projection::route(preview.candidate(), r)),
                    _ => None,
                })
                .collect(),
            notices: preview.notices().to_vec(),
        };
        self.route_cut_review = Some(RouteCutReview {
            context,
            row: row.clone(),
            proposal: preview,
        });
        Ok(Response {
            route_cut: Some(row),
            ..Response::default()
        })
    }
    pub(crate) fn commit_route_cut(
        &mut self,
        token: &str,
        acknowledged: bool,
        input: &str,
    ) -> Result<Response, BridgeError> {
        let review = self
            .route_cut_review
            .as_ref()
            .ok_or_else(|| BridgeError::new("route_cut", "No wire cut review"))?;
        if review.row.token != token {
            return Err(BridgeError::new(
                "route_cut",
                "The wire cut review was replaced",
            ));
        }
        if !review.row.notices.is_empty() && !acknowledged {
            return Err(BridgeError::new(
                "route_cut",
                "Review and acknowledge the cable, numbering and other-view consequences first",
            ));
        }
        let input = input_id(input)?;
        let review = self.route_cut_review.take().expect("checked");
        let result = self.invoke(ActionInvocation {
            input_id: input,
            action: ActionId::new("drawing.selection.delete").expect("registered"),
            source: InvocationSource::Toolbar,
            repeat: false,
            context: review.context.clone(),
            parameters: ActionParameters::RouteCut(Box::new(review.proposal.clone())),
        });
        if result.is_err() {
            self.route_cut_review = Some(review);
        }
        result
    }
}
