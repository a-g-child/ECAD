//! Complete variable-pin placement proposals; labels never substitute for pin or terminal identity.
use crate::{controller::DesktopBridge, dto::*};
use ecad_adapters::RandomIds;
use ecad_app::*;
use ecad_domain::*;
use std::{collections::BTreeMap, sync::Arc};
/// Explicit complete bindings use local pin IDs and either new terminal numbers or existing IDs.
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PinBinding {
    /// Exact local pin identity in the chosen immutable body.
    pub pin: String,
    /// Existing real terminal identity; only for existing-device placement.
    pub terminal: Option<String>,
    /// New real terminal number; only for new-device placement.
    pub number: Option<String>,
}
#[derive(Clone)]
pub(crate) struct PlacementValues {
    pub device: Option<String>,
    pub connector: Option<String>,
    pub designation: String,
    pub position: [String; 2],
    pub symbol: Option<String>,
    pub mapping: Option<Vec<PinBinding>>,
}
impl DesktopBridge {
    pub(super) fn place_symbol(
        &mut self,
        captured: serde_json::Value,
        values: PlacementValues,
        input: String,
    ) -> Result<Response, BridgeError> {
        let context = self.context(captured)?;
        let body = self.placement_body(values.symbol.as_deref())?;
        let proposal = self.prepare_symbol_proposal(&context, values, body)?;
        self.invoke(ActionInvocation {
            input_id: crate::controller::input_id(&input)?,
            action: ActionId::new(if proposal.device.is_some() {
                "drawing.device.place"
            } else {
                "drawing.symbol.place"
            })
            .expect("registered"),
            source: InvocationSource::Toolbar,
            repeat: false,
            context,
            parameters: proposal.parameters(),
        })
    }
    pub(crate) fn ensure_generic_symbol(&mut self) -> Result<(), BridgeError> {
        if self.generic_symbol.is_none() {
            self.generic_symbol = Some(generic_body(self.document.session().project())?);
        }
        Ok(())
    }
    pub(crate) fn placement_body(
        &self,
        value: Option<&str>,
    ) -> Result<Arc<SymbolRevision>, BridgeError> {
        if let Some(value) = value.filter(|v| !v.is_empty()) {
            if let Some(body) = self
                .generic_symbol
                .as_ref()
                .filter(|b| crate::symbol_workspace::key(b.reference()) == value)
            {
                return Ok(body.clone());
            }
            if let Some(body) = self
                .symbols
                .library_choice
                .as_ref()
                .filter(|b| crate::symbol_workspace::key(b.reference()) == value)
            {
                return Ok(body.clone());
            }
            crate::symbol_workspace::source(self.document.session().project(), value)
        } else {
            generic_body(self.document.session().project())
        }
    }
}
pub(crate) fn generic_body(project: &Project) -> Result<Arc<SymbolRevision>, BridgeError> {
    if let Some(body) = project.symbol_revisions().find(|body| {
        let mut pins = body.pins().collect::<Vec<_>>();
        pins.sort_by_key(|p| (p.label.as_str(), p.id));
        pins.len() == 2
            && SymbolRevision::generic_two_pin(body.reference(), [pins[0].id, pins[1].id])
                .is_ok_and(|expected| &expected == *body)
    }) {
        return Ok(Arc::new(body.clone()));
    }
    let identity = |e| BridgeError::new("identity", e);
    SymbolRevision::generic_two_pin(
        SymbolRef {
            definition: RandomIds::symbol_definition().map_err(identity)?,
            revision: RandomIds::symbol_revision().map_err(identity)?,
        },
        [
            RandomIds::symbol_pin().map_err(identity)?,
            RandomIds::symbol_pin().map_err(identity)?,
        ],
    )
    .map(Arc::new)
    .map_err(|e| BridgeError::new("symbol", e))
}
#[derive(Clone)]
pub(crate) struct SymbolProposal {
    pub part: Option<SymbolPlacementPart>,
    pub body: Arc<SymbolRevision>,
    pub device: Option<Device>,
    pub representation: Box<SymbolRepresentation>,
}
impl SymbolProposal {
    pub fn prepare(
        project: &Project,
        context: &ActionContext,
        values: PlacementValues,
        body: Arc<SymbolRevision>,
    ) -> Result<Self, BridgeError> {
        let identity = |e| BridgeError::new("identity", e);
        let model = |e| BridgeError::new("symbol", e);
        let bad = || {
            BridgeError::new(
                "mapping",
                "Provide exactly one binding per local pin, using distinct terminals of the chosen device",
            )
        };
        let view = context
            .view
            .ok_or_else(|| BridgeError::new("symbol", "Select a schematic view"))?;
        let origin = DrawingPoint {
            x: values.position[0]
                .parse()
                .map_err(|e| BridgeError::new("coordinate", e))?,
            y: values.position[1]
                .parse()
                .map_err(|e| BridgeError::new("coordinate", e))?,
        };
        let mut local = body.pins().collect::<Vec<_>>();
        local.sort_by_key(|p| (p.label.as_str(), p.id));
        let explicit = values.mapping.is_some();
        let mut bindings = BTreeMap::new();
        if let Some(mapping) = values.mapping {
            if mapping.len() != local.len() {
                return Err(bad());
            }
            for binding in mapping {
                let id = binding.pin.parse::<SymbolPinId>().map_err(|_| bad())?;
                if body.pin(id).is_none() || bindings.insert(id, binding).is_some() {
                    return Err(bad());
                }
            }
        } else if local.len() != 2 && body.connector_contacts().is_none() {
            return Err(BridgeError::new(
                "mapping",
                "Choose an explicit complete pin-to-terminal mapping",
            ));
        }
        let mut new_terminals = BTreeMap::new();
        let mut device = if values.device.is_none() {
            let mut terminals = Vec::new();
            for pin in &local {
                let number = if explicit {
                    let binding = &bindings[&pin.id];
                    if binding.terminal.is_some() {
                        return Err(bad());
                    }
                    binding.number.clone().ok_or_else(bad)?
                } else {
                    pin.label.clone()
                };
                let id = RandomIds::terminal().map_err(identity)?;
                terminals.push(Terminal::new(id, number).map_err(model)?);
                new_terminals.insert(pin.id, id);
            }
            if let Some(count) = body.connector_contacts() {
                for n in 1..=count {
                    terminals.push(
                        Terminal::new(RandomIds::terminal().map_err(identity)?, n.to_string())
                            .map_err(model)?,
                    );
                }
            }
            Some(
                Device::new(
                    RandomIds::device().map_err(identity)?,
                    values.designation,
                    terminals,
                )
                .map_err(model)?,
            )
        } else {
            None
        };
        let device_id = match &device {
            Some(d) => d.id(),
            None => values
                .device
                .expect("existing device")
                .parse()
                .map_err(|e| BridgeError::new("device", e))?,
        };
        if body.connector_contacts().is_some()
            && let Some(d) = device.take()
        {
            let group = Connector {
                id: RandomIds::connector().map_err(identity)?,
                name: "J1".into(),
                contacts: d
                    .terminals()
                    .map(|t| (t.id(), t.number().to_owned()))
                    .collect(),
                unused: Default::default(),
                standalone: true,
                part: None,
            };
            device = Some(d.with_connectors(vec![group]).map_err(model)?);
        }
        let actual = device
            .as_ref()
            .or_else(|| project.device(device_id))
            .ok_or_else(|| BridgeError::new("device", "Device no longer exists"))?;
        if actual.terminals().count() < local.len() {
            return Err(BridgeError::new(
                "mapping",
                "The device needs at least one distinct terminal per symbol pin",
            ));
        }
        let mut ordered = actual.terminals().collect::<Vec<_>>();
        ordered.sort_by_key(|t| (t.number(), t.id()));
        let mut pins = BTreeMap::new();
        for (index, pin) in local.iter().enumerate() {
            let terminal = if device.is_some() {
                new_terminals[&pin.id]
            } else if explicit {
                let binding = &bindings[&pin.id];
                if binding.number.is_some() {
                    return Err(bad());
                }
                binding
                    .terminal
                    .as_ref()
                    .ok_or_else(bad)?
                    .parse()
                    .map_err(|_| bad())?
            } else {
                ordered[index].id()
            };
            pins.insert(
                pin.id,
                SymbolTerminal {
                    terminal,
                    anchor: RandomIds::anchor().map_err(identity)?,
                },
            );
        }
        let chosen_group = values
            .connector
            .as_deref()
            .map(str::parse::<ConnectorId>)
            .transpose()
            .map_err(|e| BridgeError::new("connector", e))?;
        let connector = if body.connector_contacts().is_some() {
            let groups: Vec<_> = actual
                .connectors()
                .filter(|g| chosen_group.is_none_or(|id| id == g.id))
                .collect();
            if groups.len() != 1 {
                return Err(BridgeError::new(
                    "connector",
                    "Select a device with one connector group; create its port from a detailed symbol first",
                ));
            }
            Some(groups[0].id)
        } else if let Some(id) = chosen_group {
            Some(id)
        } else {
            let groups: std::collections::BTreeSet<_> = pins
                .values()
                .filter_map(|p| actual.terminal_connector(p.terminal))
                .collect();
            (groups.len() == 1
                && pins
                    .values()
                    .all(|p| actual.terminal_connector(p.terminal).is_some()))
            .then(|| *groups.first().expect("one group"))
        };
        let settings = project.drawing().settings();
        let representation = Box::new(SymbolRepresentation {
            overview_device: None,
            label_offset: Default::default(),
            connector,
            id: RandomIds::symbol_representation().map_err(identity)?,
            symbol: body.reference(),
            device: device_id,
            view,
            origin,
            mirrored: [false; 2],
            pins,
            appearance: settings.stroke_creation.clone(),
            text_appearance: settings.text_creation.clone(),
        });
        let proposal = Self {
            part: None,
            body,
            device,
            representation,
        };
        proposal.plan(project)?;
        Ok(proposal)
    }
    pub fn plan(&self, project: &Project) -> Result<SymbolPlacementPlan, BridgeError> {
        plan_mapped_symbol_placement(
            project,
            self.body.clone(),
            self.device.clone(),
            (*self.representation).clone(),
            self.part.clone(),
        )
        .map_err(|e| BridgeError::new("symbol", e))
    }
    pub fn parameters(self) -> ActionParameters {
        if let Some(part) = self.part {
            return ActionParameters::MappedSymbol {
                body: self.body,
                device: self.device.expect("new mapped device"),
                representation: self.representation,
                part,
            };
        }
        ActionParameters::Symbol {
            body: self.body,
            device: self.device,
            representation: self.representation,
        }
    }
}
