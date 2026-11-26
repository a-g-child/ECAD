//! Read-only representation/source relationships; never inferred from drawing geometry.
use crate::dto::Target;
use ecad_domain::{ObjectRef, Project};
use serde::Serialize;
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ObjectLinkRow {
    pub drawing: Target,
    pub sources: Vec<Target>,
    pub view: String,
}
pub(crate) fn rows(project: &Project) -> Vec<ObjectLinkRow> {
    let mut rows = Vec::new();
    for symbol in project.symbol_representations() {
        rows.push(ObjectLinkRow {
            drawing: ObjectRef::Symbol(symbol.id).into(),
            sources: vec![ObjectRef::Device(symbol.device).into()],
            view: symbol.view.to_string(),
        });
    }
    for anchor in project.drawing().terminal_anchors() {
        let mut sources = vec![ObjectRef::Terminal(anchor.terminal).into()];
        if let Some(device) = project.terminal_owner(anchor.terminal) {
            sources.push(ObjectRef::Device(device).into());
        }
        rows.push(ObjectLinkRow {
            drawing: ObjectRef::Anchor(anchor.id).into(),
            sources,
            view: anchor.view.to_string(),
        });
    }
    for route in project.drawing().routes() {
        let mut sources = vec![ObjectRef::Conductor(route.conductor).into()];
        if let Some(cable) = project.conductor_cable(route.conductor) {
            sources.push(ObjectRef::Cable(cable).into());
        }
        rows.push(ObjectLinkRow {
            drawing: ObjectRef::Route(route.id).into(),
            sources,
            view: route.view.to_string(),
        });
    }
    rows
}
