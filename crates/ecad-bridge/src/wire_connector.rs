//! Eligible wire pin targeting uses the common deterministic snap query, never graphical coincidence.
use crate::{
    dto::*,
    placement::{self, CursorInput},
};
use ecad_app::Session;
use ecad_domain::*;
use serde::Serialize;
#[derive(Clone, Debug, Serialize)]
pub(crate) struct WireConnector {
    pub kind: String,
    pub end: Option<String>,
    pub segment: Option<usize>,
    pub available: bool,
    pub target: Target,
    pub position: [String; 2],
    pub label: String,
}
pub(crate) fn row(project: &Project, anchor: &TerminalAnchor) -> WireConnector {
    let device = project
        .device(
            project
                .terminal_owner(anchor.terminal)
                .expect("real terminal"),
        )
        .expect("owner");
    let terminal = device
        .terminals()
        .find(|t| t.id() == anchor.terminal)
        .expect("terminal");
    WireConnector {
        kind: "terminal".into(),
        end: None,
        segment: None,
        available: true,
        target: ObjectRef::Anchor(anchor.id).into(),
        position: [anchor.position.x.to_string(), anchor.position.y.to_string()],
        label: format!("{} : {}", device.designation(), terminal.number()),
    }
}
pub(crate) fn resolve<'a>(
    session: &'a Session,
    view: ViewId,
    source: Option<TerminalId>,
    direct: Option<&str>,
    input: &CursorInput,
) -> Result<Option<&'a TerminalAnchor>, BridgeError> {
    let project = session.project();
    let eligible = |a: &&TerminalAnchor| a.view == view && Some(a.terminal) != source;
    if let Some(id) = direct {
        let id = id.parse().map_err(|e| BridgeError::new("pin", e))?;
        let anchor = project
            .drawing()
            .terminal_anchor(id)
            .filter(|a| a.view == view)
            .ok_or_else(|| {
                BridgeError::new("pin", "Choose a real terminal pin in the captured view")
            })?;
        return Ok(Some(anchor).filter(eligible));
    }
    if input.suppressed || input.exact {
        return Ok(None);
    }
    let position = placement::resolve(
        session,
        view,
        CursorInput {
            exact: true,
            ..input.clone()
        },
        None,
    )?
    .position;
    let excluded = project
        .drawing()
        .terminal_anchors()
        .filter(|a| Some(a.terminal) == source)
        .map(|a| ObjectRef::Anchor(a.id))
        .collect();
    let candidates = project
        .drawing()
        .snap_candidates(&SnapQuery {
            view,
            position,
            excluded,
            settings: SnapSettings {
                terminals: true,
                tolerance_um: input.tolerance_um,
                ..Default::default()
            },
        })
        .map_err(|e| BridgeError::new("snap", e))?;
    Ok(candidates.first().and_then(|c| match c.target {
        SnapTarget::Terminal(id) => project.drawing().terminal_anchor(id),
        _ => None,
    }))
}
