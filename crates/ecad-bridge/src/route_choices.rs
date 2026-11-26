//! Conductor-first choices and endpoint eligibility; labels never choose electrical identity.
use crate::dto::*;
use ecad_domain::*;
use serde::Serialize;
#[derive(Clone, Debug, Serialize)]
pub(crate) struct RouteChoice {
    pub id: String,
    pub label: String,
    pub reason: Option<String>,
}
pub(crate) fn choices(project: &Project, view: ViewId) -> Vec<RouteChoice> {
    project
        .conductors()
        .map(|c| {
            let already_routed = project
                .drawing()
                .conductor_routes(c.id())
                .any(|r| r.view == view);
            let reason = if already_routed {
                None
            } else {
                eligibility(project, view, c.id()).err().map(|e| e.message)
            };
            let labels = [End::A, End::B].map(|end| {
                c.endpoint(end).map_or_else(
                    || "Free end".into(),
                    |id| {
                        let d = project
                            .device(project.terminal_owner(id).expect("validated terminal"))
                            .expect("owner");
                        let t = d.terminals().find(|t| t.id() == id).expect("terminal");
                        format!("{} : {}", d.designation(), t.number())
                    },
                )
            });
            RouteChoice {
                id: c.id().to_string(),
                label: format!("{} → {} · {}", labels[0], labels[1], c.id()),
                reason,
            }
        })
        .collect()
}
pub(crate) fn eligibility(
    project: &Project,
    view: ViewId,
    id: ConductorId,
) -> Result<[TerminalId; 2], BridgeError> {
    let conductor = project
        .conductor(id)
        .ok_or_else(|| BridgeError::new("route", "Conductor is unavailable"))?;
    let [Some(a), Some(b)] = [conductor.endpoint(End::A), conductor.endpoint(End::B)] else {
        return Err(BridgeError::new(
            "route",
            "Free-end routing is not available in this tool",
        ));
    };
    if a == b {
        return Err(BridgeError::new(
            "route",
            "Self-loop routing is not available in this tool",
        ));
    }
    if project
        .drawing()
        .conductor_routes(id)
        .any(|r| r.view == view)
    {
        return Ok([a, b]);
    }
    if [a, b].iter().any(|id| {
        !project
            .drawing()
            .terminal_anchors()
            .any(|a| a.view == view && a.terminal == *id)
    }) {
        return Err(BridgeError::new(
            "route",
            "Place both terminal representations on this sheet first",
        ));
    }
    Ok([a, b])
}
