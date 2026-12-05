//! Exact placement requests and read-only logical net projections.
use crate::controller::input_id;
use crate::{DesktopBridge, dto::*};
use ecad_app::{ActionId, ActionInvocation, ActionParameters, InvocationSource};
use ecad_domain::{DrawingPoint, Project};
use ecad_domain::{GlobalLabel, NetAttachment};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Attachment {
    Cable {
        cable: String,
        along: String,
    },
    Free {
        x: String,
        y: String,
    },
    Wire {
        route: String,
        along: String,
    },
    Core {
        cable: String,
        conductor: String,
        along: String,
    },
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct LabelRow {
    id: String,
    net: String,
    view: String,
    attachment: Attachment,
}
pub(crate) fn rows(project: &Project) -> Vec<LabelRow> {
    project
        .global_labels()
        .iter()
        .map(|(id, l)| LabelRow {
            id: id.to_string(),
            net: l.net.to_string(),
            view: l.view.to_string(),
            attachment: match l.attachment {
                NetAttachment::Free(p) => Attachment::Free {
                    x: p.x.to_string(),
                    y: p.y.to_string(),
                },
                NetAttachment::Wire(r, a) => Attachment::Wire {
                    route: r.to_string(),
                    along: a.to_string(),
                },
                NetAttachment::Cable(c, a) => Attachment::Cable {
                    cable: c.to_string(),
                    along: a.to_string(),
                },
                NetAttachment::Core(c, w, a) => Attachment::Core {
                    cable: c.to_string(),
                    conductor: w.to_string(),
                    along: a.to_string(),
                },
            },
        })
        .collect()
}
fn parse<T: std::str::FromStr>(s: &str) -> Result<T, BridgeError> {
    s.parse()
        .map_err(|_| BridgeError::new("net", "Invalid label position or connection identity"))
}
impl Attachment {
    fn parse(self) -> Result<NetAttachment, BridgeError> {
        Ok(match self {
            Attachment::Free { x, y } => NetAttachment::Free(DrawingPoint {
                x: parse(&x)?,
                y: parse(&y)?,
            }),
            Attachment::Cable { cable, along } => {
                NetAttachment::Cable(parse(&cable)?, parse(&along)?)
            }
            Attachment::Wire { route, along } => {
                NetAttachment::Wire(parse(&route)?, parse(&along)?)
            }
            Attachment::Core {
                cable,
                conductor,
                along,
            } => NetAttachment::Core(parse(&cable)?, parse(&conductor)?, parse(&along)?),
        })
    }
}
fn resolve_name(
    project: &Project,
    name: &str,
) -> Result<(ecad_domain::NetId, Option<String>), BridgeError> {
    let name = name.trim();
    let nets = project.named_nets();
    Ok(
        match nets.iter().find(|(_, existing)| existing.as_str() == name) {
            Some((&id, _)) => (id, None),
            None => (
                ecad_adapters::RandomIds::net().map_err(|e| BridgeError::new("identity", e))?,
                Some(name.to_owned()),
            ),
        },
    )
}
impl DesktopBridge {
    pub(crate) fn place_named_label(
        &mut self,
        context: serde_json::Value,
        name: String,
        attachment: Attachment,
        input: String,
    ) -> Result<Response, BridgeError> {
        let context = self.context(context)?;
        let view = context
            .view
            .ok_or_else(|| BridgeError::new("net", "Open a drawing first"))?;
        let (net, new_name) = resolve_name(self.document.session().project(), &name)?;
        let id = ecad_adapters::RandomIds::label().map_err(|e| BridgeError::new("identity", e))?;
        self.invoke(ActionInvocation {
            input_id: input_id(&input)?,
            action: ActionId::new("drawing.global_label.place").expect("builtin"),
            source: InvocationSource::Toolbar,
            repeat: false,
            context,
            parameters: ActionParameters::PlaceNamedLabel(
                id,
                GlobalLabel {
                    view,
                    net,
                    attachment: attachment.parse()?,
                },
                new_name,
            ),
        })
    }

    pub(super) fn edit_global_label(
        &mut self,
        context: serde_json::Value,
        id: Option<String>,
        net: Option<String>,
        name: Option<String>,
        attachment: Option<Attachment>,
        input: String,
    ) -> Result<Response, BridgeError> {
        let context = self.context(context)?;
        let view = context
            .view
            .ok_or_else(|| BridgeError::new("net", "Open a schematic sheet first"))?;
        let labels = self.document.session().project().global_labels();
        let id = if let Some(raw) = id {
            let id = parse(&raw)?;
            if !labels.get(&id).is_some_and(|l| l.view == view) {
                return Err(BridgeError::new(
                    "net",
                    "Choose a label on the active sheet",
                ));
            }
            id
        } else {
            let id =
                ecad_adapters::RandomIds::label().map_err(|e| BridgeError::new("identity", e))?;
            if labels.contains_key(&id) || net.is_none() {
                return Err(BridgeError::new("net", "Choose an existing label"));
            }
            id
        };
        let (net, new_name) = match (net, name) {
            (None, Some(name)) if labels.contains_key(&id) => {
                let (net, new_name) = resolve_name(self.document.session().project(), &name)?;
                (Some(net), new_name)
            }
            (raw, None) => (raw.as_deref().map(parse).transpose()?, None),
            _ => {
                return Err(BridgeError::new(
                    "net",
                    "Choose one net name for this label",
                ));
            }
        };
        let label = match (net, attachment) {
            (None, None) => None,
            (Some(net), Some(attachment)) => Some(GlobalLabel {
                view,
                net,
                attachment: attachment.parse()?,
            }),
            _ => return Err(BridgeError::new("net", "Choose a net and a placement")),
        };
        self.invoke(ActionInvocation {
            input_id: input_id(&input)?,
            action: ActionId::new("project.nets.edit").expect("builtin"),
            source: InvocationSource::Toolbar,
            repeat: false,
            context,
            parameters: ActionParameters::GlobalLabel(id, label, new_name),
        })
    }
}
