//! Typed exact connector edits through the shared action dispatcher; no drawing inference.
use crate::{BridgeError, DesktopBridge, dto::Response};
use ecad_adapters::RandomIds;
use ecad_app::*;
use ecad_domain::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Edit {
    /// Link a single-contact overview symbol to its detailed connector occurrence.
    Assign {
        symbol: String,
        device: Option<String>,
    },
    /// Create a freeform overview without an assumed core count.
    Overview { a: String, b: String, name: String },
    /// Declare an equipment port from an existing detailed symbol.
    Group { symbol: String, name: String },
    /// Create or depict a cable between two real groups, retaining A/B identity.
    Cable {
        a: String,
        b: String,
        name: String,
        automatic: bool,
    },
    /// Explicitly declare which contacts are externally unused.
    Unused {
        device: String,
        connector: String,
        terminals: Vec<String>,
    },
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ConnectorRow {
    device: String,
    id: String,
    label: String,
    contacts: Vec<(String, String, bool)>,
}
pub(crate) fn rows(p: &Project) -> Vec<ConnectorRow> {
    p.devices()
        .flat_map(|d| {
            d.connectors().map(move |c| ConnectorRow {
                device: d.id().to_string(),
                id: c.id.to_string(),
                label: format!("{} · {}", d.designation(), c.name),
                contacts: c
                    .contacts
                    .iter()
                    .map(|(t, n)| (t.to_string(), n.clone(), c.unused.contains(t)))
                    .collect(),
            })
        })
        .collect()
}
fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("connector", e)
}
impl DesktopBridge {
    pub(crate) fn edit_connector(
        &mut self,
        context: serde_json::Value,
        edit: Edit,
        input: String,
    ) -> Result<Response, BridgeError> {
        let context = self.context(context)?;
        let view = context
            .view
            .ok_or_else(|| error("Choose a drawing sheet"))?;
        let session = self.document.session();
        let proposal = match edit {
            Edit::Assign { symbol, device } => preview_overview_assignment(
                session,
                view,
                symbol.parse().map_err(error)?,
                device.map(|d| d.parse()).transpose().map_err(error)?,
            ),
            Edit::Overview { a, b, name } => preview_overview_cable(
                session,
                view,
                [a.parse().map_err(error)?, b.parse().map_err(error)?],
                RandomIds::cable().map_err(error)?,
                name,
                None,
            ),
            Edit::Group { symbol, name } => preview_connector_group(
                session,
                symbol.parse().map_err(error)?,
                RandomIds::connector().map_err(error)?,
                name,
            ),
            Edit::Unused {
                device,
                connector,
                terminals,
            } => {
                let unused = terminals
                    .iter()
                    .map(|t| t.parse().map_err(error))
                    .collect::<Result<BTreeSet<_>, _>>()?;
                if unused.len() != terminals.len() {
                    return Err(error("Choose each contact once"));
                }
                preview_connector_unused(
                    session,
                    view,
                    ConnectorRef {
                        device: device.parse().map_err(error)?,
                        connector: connector.parse().map_err(error)?,
                    },
                    unused,
                )
            }
            Edit::Cable {
                a,
                b,
                name,
                automatic,
            } => {
                let symbols = [a.parse().map_err(error)?, b.parse().map_err(error)?];
                let p = session.project();
                let mut labels = BTreeSet::new();
                for id in symbols {
                    let s = p
                        .symbol_representation(id)
                        .ok_or_else(|| error("Choose a current connector symbol"))?;
                    let c = p
                        .connector(ConnectorRef {
                            device: s.device,
                            connector: s
                                .connector
                                .ok_or_else(|| error("Choose a cable connector"))?,
                        })
                        .ok_or_else(|| error("The actual connector is missing"))?;
                    labels.extend(c.contacts.values().cloned());
                }
                let cores = (0..labels.len())
                    .map(|_| RandomIds::conductor().map_err(error))
                    .collect::<Result<Vec<_>, _>>()?;
                preview_connector_cable(
                    session,
                    view,
                    symbols,
                    RandomIds::cable().map_err(error)?,
                    name,
                    cores,
                    automatic,
                )
            }
        }
        .map_err(error)?;
        self.invoke(ActionInvocation {
            input_id: crate::controller::input_id(&input)?,
            action: ActionId::new("drawing.connectors.edit").expect("registered"),
            source: InvocationSource::Toolbar,
            repeat: false,
            context,
            parameters: ActionParameters::Connector(Box::new(proposal)),
        })
    }
}
pub(crate) fn cable_row(p: &Project, link: &SymbolCableLink) -> crate::dto::SceneRow {
    let s = p
        .symbol_representation(link.a)
        .expect("validated cable symbol");
    let mut row = crate::symbol_rows::symbol(p, s);
    row.symbol = None;
    row.target = ObjectRef::Cable(link.cable).into();
    row.shape = "path".into();
    let target = ObjectRef::CablePath {
        view: link.view,
        cable: link.cable,
    };
    (row.colour, row.width) = crate::properties::stroke(p, target);
    row.line_pattern = crate::properties::line_pattern(p, target);
    let points = p
        .symbol_cable_points(link)
        .expect("validated cable endpoints");
    row.route_mode = Some(
        if (ConnectionPath {
            points: points.clone(),
            mode: RouteMode::Orthogonal,
            attached: [true; 2],
        })
        .validate_geometry()
        .is_ok()
        {
            "orthogonal"
        } else {
            "free"
        },
    );
    row.cable_symbols = Some([link.a.to_string(), link.b.to_string()]);
    row.label = p
        .cable(link.cable)
        .expect("validated cable")
        .designation()
        .into();
    row.points = points
        .iter()
        .map(|p| [p.x as f64 / 1000.0, p.y as f64 / 1000.0])
        .collect();
    row
}
