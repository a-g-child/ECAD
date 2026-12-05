//! Exact reusable pin maps and captured automatic manufacturer assignment on new placements.
use crate::{
    BridgeError, DesktopBridge,
    symbol_placement::{PlacementValues, SymbolProposal},
};
use ecad_adapters::RandomIds;
use ecad_app::*;
use ecad_domain::*;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::Arc};
fn error(e: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("symbol_part_mapping", e)
}
/// Structural map projection/request; endpoint kinds remain explicit across IPC.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MappingRow {
    #[serde(default = "legacy_mode")]
    pub mode: String,
    pub symbol: String,
    pub part: String,
    pub links: Vec<LinkRow>,
    #[serde(default)]
    pub current: bool,
    pub symbol_default: bool,
    pub part_default: bool,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LinkRow {
    pub pin: String,
    pub connection: String,
}
fn legacy_mode() -> String {
    "custom".into()
}
pub(crate) fn parse_endpoint(value: &str) -> Result<PartConnectionRef, BridgeError> {
    let (kind, value) = value
        .split_once(':')
        .ok_or_else(|| error("Choose an MFP reference"))?;
    match kind {
        "terminal" => Ok(PartConnectionRef::Terminal(value.parse().map_err(error)?)),
        "catalogue" => Ok(PartConnectionRef::Catalogue(value.parse().map_err(error)?)),
        _ => Err(error("Unknown MFP reference kind")),
    }
}
pub(crate) fn endpoint_key(endpoint: PartConnectionRef) -> String {
    match endpoint {
        PartConnectionRef::Terminal(id) => format!("terminal:{id}"),
        PartConnectionRef::Catalogue(id) => format!("catalogue:{id}"),
    }
}
pub(crate) fn mapping_row(m: &SymbolPartMapping) -> MappingRow {
    MappingRow {
        mode: m.mode.key().into(),
        symbol: crate::symbol_workspace::key(m.symbol),
        part: crate::manufacturer_part_values::key(m.part),
        links: m
            .links
            .iter()
            .map(|(pin, id)| LinkRow {
                pin: pin.to_string(),
                connection: endpoint_key(*id),
            })
            .collect(),
        current: false,
        symbol_default: false,
        part_default: false,
    }
}
pub(crate) fn rows(maps: &SymbolPartMappings) -> Vec<MappingRow> {
    maps.maps()
        .iter()
        .map(|m| {
            let mut row = mapping_row(m);
            row.current = maps.for_pair(m.symbol, m.part) == Some(m);
            row.symbol_default = maps.for_symbol(m.symbol) == Some(m);
            row.part_default = maps.for_part(m.part) == Some(m);
            row
        })
        .collect()
}

impl DesktopBridge {
    pub(crate) fn mapping_symbol(&mut self, key: &str) -> Result<Arc<SymbolRevision>, BridgeError> {
        let reference = crate::symbol_library::reference(key)?;
        if let Some(builtin) = std::iter::once(crate::symbol_library::builtin())
            .chain(crate::builtin_symbols::connectors())
            .find(|b| b.reference() == reference)
        {
            return Ok(Arc::new(builtin));
        }
        if let Some(body) = self.document.session().project().symbol_revision(reference) {
            return Ok(Arc::new(body.clone()));
        }
        self.symbol_library.load()?;
        self.symbol_library.catalog().revision(reference).cloned().map(Arc::new).ok_or_else(|| error("The exact symbol revision is unavailable; restore it before using this mapping"))
    }
    pub(crate) fn publish_symbol_mapping(
        &mut self,
        candidate: &mut ManufacturerLibrary,
        row: MappingRow,
    ) -> Result<(), BridgeError> {
        let symbol = self.mapping_symbol(&row.symbol)?;
        let part = crate::manufacturer_part_values::reference(&row.part)?;
        if candidate.is_removed(part.definition) {
            return Err(error("Restore this part before mapping it"));
        }
        let body = candidate
            .part(part)
            .ok_or_else(|| error("Publish the manufacturer part before mapping it"))?
            .clone();
        let record = candidate.details(part).expect("published").record.clone();
        let mut links = BTreeMap::new();
        for link in row.links {
            let pin = link.pin.parse().map_err(error)?;
            let (kind, value) = link
                .connection
                .split_once(':')
                .ok_or_else(|| error("Choose a part connection"))?;
            let endpoint = match kind {
                "terminal" => PartConnectionRef::Terminal(value.parse().map_err(error)?),
                "catalogue" => PartConnectionRef::Catalogue(value.parse().map_err(error)?),
                _ => return Err(error("Unknown part connection kind")),
            };
            if links.insert(pin, endpoint).is_some() {
                return Err(error("Map each symbol pin once"));
            }
        }
        candidate
            .mappings
            .publish(
                SymbolPartMapping {
                    mode: MappingMode::parse(&row.mode).map_err(error)?,
                    symbol: symbol.reference(),
                    part,
                    links,
                },
                &symbol,
                &body,
                &record,
                row.symbol_default,
                row.part_default,
            )
            .map_err(error)
    }
    pub(crate) fn prepare_symbol_proposal(
        &mut self,
        context: &ActionContext,
        mut values: PlacementValues,
        body: Arc<SymbolRevision>,
    ) -> Result<SymbolProposal, BridgeError> {
        if values.device.is_some() || !self.manufacturer_store_configured() {
            return SymbolProposal::prepare(
                self.document.session().project(),
                context,
                values,
                body,
            );
        }
        self.load_manufacturer_library(false)?;
        let catalog = self.manufacturer_library_catalog();
        let Some(mapping) = catalog.mappings.for_symbol(body.reference()).cloned() else {
            return SymbolProposal::prepare(
                self.document.session().project(),
                context,
                values,
                body,
            );
        };
        if catalog.is_removed(mapping.part.definition) {
            return Err(error(
                "The default manufacturer part is hidden. Restore it or select another symbol/default",
            ));
        }
        let part = catalog
            .part(mapping.part)
            .ok_or_else(|| error("Default manufacturer part is unavailable"))?
            .clone();
        let record = &catalog.details(mapping.part).expect("published").record;
        mapping.validate(&body, &part, record).map_err(error)?;
        if mapping.mode == MappingMode::Selection {
            let mut proposal =
                SymbolProposal::prepare(self.document.session().project(), context, values, body)?;
            proposal.part = Some(SymbolPlacementPart {
                mapping: None,
                body: part.clone(),
                state: DevicePartState {
                    requirements: Default::default(),
                    assignment: Some(PartAssignment {
                        selection_only: true,
                        part: part.reference(),
                        terminals: BTreeMap::new(),
                        allow_unverified: true,
                    }),
                },
            });
            proposal.plan(self.document.session().project())?;
            return Ok(proposal);
        }
        let numbers: BTreeMap<_, _> = part_mapping_connections(&part, record)
            .into_iter()
            .collect();
        values.mapping = Some(
            mapping
                .links
                .iter()
                .map(|(pin, target)| crate::symbol_placement::PinBinding {
                    pin: pin.to_string(),
                    terminal: None,
                    number: Some(numbers[target].clone()),
                })
                .collect(),
        );
        let mut proposal =
            SymbolProposal::prepare(self.document.session().project(), context, values, body)?;
        let mut endpoints = BTreeMap::new();
        let mut terminals = vec![];
        for (endpoint, number) in part_mapping_connections(&part, record) {
            let id = RandomIds::terminal().map_err(error)?;
            terminals.push(Terminal::new(id, number).map_err(error)?);
            endpoints.insert(endpoint, id);
        }
        let current = proposal.device.as_ref().expect("new equipment");
        let device = Device::new(current.id(), current.designation(), terminals).map_err(error)?;
        for (pin, target) in &mapping.links {
            proposal
                .representation
                .pins
                .get_mut(pin)
                .expect("validated pin")
                .terminal = endpoints[target];
        }
        let assignment = PartAssignment {
            selection_only: false,
            part: part.reference(),
            terminals: part
                .content()
                .terminals
                .iter()
                .map(|t| (t.id, Some(endpoints[&PartConnectionRef::Terminal(t.id)])))
                .collect(),
            // Mapping publication explicitly retains incomplete electrical data as Unverified.
            allow_unverified: true,
        };
        proposal.device = Some(device);
        let connections = numbers
            .into_iter()
            .map(|(id, reference)| {
                (
                    id,
                    PartReferenceBinding {
                        reference,
                        terminal: Some(endpoints[&id]),
                    },
                )
            })
            .collect();
        proposal.part = Some(SymbolPlacementPart {
            mapping: Some(OccurrencePartMapping {
                mapping,
                connections,
            }),
            body: part,
            state: DevicePartState {
                requirements: Default::default(),
                assignment: Some(assignment),
            },
        });
        proposal.plan(self.document.session().project())?;
        Ok(proposal)
    }
}
