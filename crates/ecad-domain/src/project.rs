//! Project ownership and atomic, invariant-preserving single-object operations.

use crate::reuse::OwnedObject;
use crate::{
    Cable, CableId, Conductor, ConductorId, Device, DeviceId, End, InterfacePort, InterfacePortId,
    ModelError, ProjectId, Subsystem, SubsystemId, TerminalId,
};
use crate::{DefinitionRef, InstanceBinding, SubsystemRevision};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[path = "project_adoption.rs"]
mod adoption;
#[path = "project_cable_parts.rs"]
mod cable_parts;
#[path = "project_cables.rs"]
mod cables;
#[path = "project_connectors.rs"]
mod connectors;
pub use connectors::SymbolCableLink;
#[path = "project_conductor_physical.rs"]
mod conductor_physical;
#[path = "project_connection_labels.rs"]
mod connection_labels;
#[path = "project_drawing.rs"]
mod drawing;
#[path = "global_label.rs"]
pub(crate) mod global_label;
#[path = "project_hierarchy.rs"]
mod hierarchy;
#[path = "project_hierarchy_drawing.rs"]
mod hierarchy_drawing;
#[path = "project_instance_checks.rs"]
mod instance_checks;
#[path = "project_instance_states.rs"]
mod instance_states;
#[path = "project_instances.rs"]
mod instances;
#[path = "project_interfaces.rs"]
mod interfaces;
#[path = "project_internal_links.rs"]
mod internal_links;
#[path = "project_labels.rs"]
mod labels;
#[path = "project_object_labels.rs"]
mod object_labels;
#[path = "project_part_mapping.rs"]
mod part_mapping;
#[path = "project_parts.rs"]
mod parts;
#[path = "project_properties.rs"]
mod properties;
#[path = "project_routes.rs"]
mod routes;
#[path = "project_symbol_adoption.rs"]
mod symbol_adoption;
#[path = "project_symbol_layout.rs"]
mod symbol_layout;
#[path = "project_symbol_properties.rs"]
mod symbol_properties;
#[path = "project_symbols.rs"]
mod symbols;
#[path = "project_terminal_bridges.rs"]
mod terminal_bridges;
#[path = "project_wire_numbers.rs"]
mod wire_numbers;
pub use wire_numbers::validate_wire_number_text;

/// A validated project with electrical identity and separate view-local drawing representations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    pub(crate) global_labels: BTreeMap<crate::LabelId, crate::GlobalLabel>,
    named_nets: BTreeMap<crate::NetId, String>,
    cable_parts: BTreeMap<crate::ManufacturerPartRef, Arc<crate::CablePart>>,
    cable_part_states: BTreeMap<CableId, crate::CablePartState>,
    manufacturer_parts: BTreeMap<crate::ManufacturerPartRef, Arc<crate::ManufacturerPart>>,
    device_part_states: BTreeMap<DeviceId, crate::DevicePartState>,
    part_reference_mappings: BTreeMap<DeviceId, crate::OccurrencePartMapping>,
    id: ProjectId,
    symbol_revisions: BTreeMap<crate::SymbolRef, Arc<crate::SymbolRevision>>,
    symbols: BTreeMap<crate::SymbolRepresentationId, crate::SymbolRepresentation>,
    symbol_anchor_owners: BTreeMap<crate::AnchorId, crate::SymbolRepresentationId>,
    pub(crate) drawing_documents: Vec<crate::ProjectDrawingDocument>,
    pub(crate) sheet_owners: BTreeMap<crate::SheetId, crate::DrawingDocumentId>,
    pub(crate) sheets: Vec<crate::DrawingSheet>,
    pub(crate) metadata: crate::ProjectMetadata,
    pub(crate) template_defaults: crate::DrawingTemplateDefaults,
    pub(crate) template_revisions:
        BTreeMap<crate::TemplateRevisionRef, Arc<crate::TemplateRevision>>,
    drawing: crate::DrawingDocument,
    devices: BTreeMap<DeviceId, Device>,
    terminal_owners: BTreeMap<TerminalId, DeviceId>,
    conductors: BTreeMap<ConductorId, Conductor>,
    subsystems: BTreeMap<SubsystemId, Subsystem>,
    ports: BTreeMap<InterfacePortId, InterfacePort>,
    exports: BTreeMap<(SubsystemId, TerminalId), BTreeSet<InterfacePortId>>,
    cables: BTreeMap<CableId, Cable>,
    connector_cables: BTreeMap<crate::ConnectorRef, (CableId, End)>,
    symbol_cables: BTreeMap<(crate::ViewId, CableId), crate::SymbolCableLink>,
    conductor_cables: BTreeMap<ConductorId, CableId>,
    wire_numbers: BTreeMap<ConductorId, String>,
    terminal_bridges: BTreeMap<crate::TerminalBridgeId, crate::TerminalBridge>,
    definitions: BTreeMap<DefinitionRef, Arc<SubsystemRevision>>,
    instances: BTreeMap<SubsystemId, InstanceBinding>,
    local_origins: BTreeMap<SubsystemId, InstanceBinding>,
    instance_owners: BTreeMap<OwnedObject, SubsystemId>,
}

impl Project {
    /// Create an empty document with an explicit persistent identity.
    /// Production callers should supply a generated ID; fixtures may use fixed IDs.
    pub fn new(id: ProjectId) -> Self {
        Self {
            global_labels: BTreeMap::new(),
            named_nets: BTreeMap::new(),
            cable_parts: BTreeMap::new(),
            cable_part_states: BTreeMap::new(),
            manufacturer_parts: BTreeMap::new(),
            device_part_states: BTreeMap::new(),
            part_reference_mappings: BTreeMap::new(),
            id,
            symbol_revisions: BTreeMap::new(),
            symbols: BTreeMap::new(),
            symbol_anchor_owners: BTreeMap::new(),
            drawing_documents: vec![crate::ProjectDrawingDocument::initial(id)],
            sheet_owners: BTreeMap::new(),
            sheets: Vec::new(),
            metadata: crate::ProjectMetadata::default(),
            template_defaults: crate::DrawingTemplateDefaults::default(),
            template_revisions: BTreeMap::new(),
            drawing: crate::DrawingDocument::default(),
            devices: BTreeMap::new(),
            terminal_owners: BTreeMap::new(),
            conductors: BTreeMap::new(),
            subsystems: BTreeMap::new(),
            ports: BTreeMap::new(),
            exports: BTreeMap::new(),
            cables: BTreeMap::new(),
            connector_cables: BTreeMap::new(),
            symbol_cables: BTreeMap::new(),
            conductor_cables: BTreeMap::new(),
            wire_numbers: BTreeMap::new(),
            terminal_bridges: BTreeMap::new(),
            definitions: BTreeMap::new(),
            instances: BTreeMap::new(),
            local_origins: BTreeMap::new(),
            instance_owners: BTreeMap::new(),
        }
    }

    /// Named logical nets in stable identity order.
    pub fn named_nets(&self) -> &BTreeMap<crate::NetId, String> {
        &self.named_nets
    }

    /// Insert or rename a net, or remove its name and identity. Return its previous state.
    /// # Errors
    /// Rejects empty and duplicate names before modifying the project.
    pub fn set_named_net(
        &mut self,
        id: crate::NetId,
        name: Option<&str>,
    ) -> Result<Option<String>, ModelError> {
        let Some(name) = name else {
            if self.global_labels.values().any(|l| l.net == id) {
                return Err(ModelError::NetAttachment(
                    "Remove this net’s placed labels first",
                ));
            }
            return Ok(self.named_nets.remove(&id));
        };
        let name = name.trim();
        if name.is_empty() || name.chars().any(char::is_control) {
            return Err(ModelError::InvalidNetName);
        }
        if self
            .named_nets
            .iter()
            .any(|(other, value)| *other != id && value == name)
        {
            return Err(ModelError::DuplicateNetName(name.into()));
        }
        Ok(self.named_nets.insert(id, name.into()))
    }

    /// Return the project lineage identity, preserved by saves and file copies.
    pub fn id(&self) -> ProjectId {
        self.id
    }

    /// Iterate devices in canonical identity order.
    pub fn devices(&self) -> impl ExactSizeIterator<Item = &Device> {
        self.devices.values()
    }

    /// Iterate conductors in canonical identity order.
    pub fn conductors(&self) -> impl ExactSizeIterator<Item = &Conductor> {
        self.conductors.values()
    }

    /// Find an existing device without exposing mutable model storage.
    pub fn device(&self, id: DeviceId) -> Option<&Device> {
        self.devices.get(&id)
    }

    /// Find a conductor without exposing mutable model storage.
    pub fn conductor(&self, id: ConductorId) -> Option<&Conductor> {
        self.conductors.get(&id)
    }

    /// Resolve a project-wide terminal identity to its owning device.
    pub fn terminal_owner(&self, id: TerminalId) -> Option<DeviceId> {
        self.terminal_owners.get(&id).copied()
    }

    /// Insert a device and all its terminals as one operation.
    /// # Errors
    /// Duplicate device or terminal identities reject the entire insertion.
    pub fn insert_device(&mut self, device: Device) -> Result<(), ModelError> {
        self.ensure_local_parent(device.subsystem())?;
        self.require_subsystem(device.subsystem())?;
        if self.devices.contains_key(&device.id()) {
            return Err(ModelError::DuplicateDevice(device.id()));
        }
        for terminal in device.terminals() {
            if self.terminal_owners.contains_key(&terminal.id()) {
                return Err(ModelError::DuplicateTerminal(terminal.id()));
            }
        }
        for terminal in device.terminals() {
            self.terminal_owners.insert(terminal.id(), device.id());
        }
        self.devices.insert(device.id(), device);
        Ok(())
    }

    /// Remove an unconnected device, returning its exact value for undo.
    /// # Errors
    /// Missing, connected, placed-anchor, or interface/cable-referenced devices are rejected without mutation.
    /// Currently scans conductors; the scale harness should inform a reverse index.
    pub fn remove_device(&mut self, id: DeviceId) -> Result<Device, ModelError> {
        if self.symbols.values().any(|s| s.overview_device == Some(id)) {
            return Err(crate::ConnectorError(
                "Clear overview assignments before removing their detailed connector".into(),
            )
            .into());
        }
        if self.device_part_states.contains_key(&id) {
            return Err(crate::PartError::Invalid("Clear device part requirements and selection explicitly before deleting the device".into()).into());
        }
        if self.connection_labels().any(|l| l.device == id) {
            return Err(crate::ConnectionLabelError::Invalid(
                "Remove affected connection labels before deleting their device".into(),
            )
            .into());
        }

        if self
            .drawing
            .hierarchy
            .values()
            .any(|h| h.nodes.contains_key(&crate::HierarchyNode::Device(id)))
        {
            return Err(crate::HierarchyDrawingError(
                "Remove the device's hierarchy representations first".into(),
            )
            .into());
        }

        if self
            .drawing
            .terminal_anchors()
            .any(|anchor| self.terminal_owner(anchor.terminal) == Some(id))
        {
            return Err(crate::RouteError::DeviceAnchored(id).into());
        }
        self.ensure_editable(OwnedObject::Device(id))?;
        let device = self.devices.get(&id).ok_or(ModelError::MissingDevice(id))?;
        for conductor in self.conductors.values() {
            for end in [End::A, End::B] {
                if conductor
                    .endpoint(end)
                    .is_some_and(|t| self.terminal_owner(t) == Some(id))
                {
                    return Err(ModelError::DeviceConnected(id));
                }
            }
        }
        if self
            .ports
            .values()
            .any(|port| self.terminal_owner(port.terminal()) == Some(id))
            || self.cables.values().any(|cable| {
                [End::A, End::B]
                    .into_iter()
                    .any(|end| cable.endpoint(end) == crate::CableEndpoint::Device(id))
            })
        {
            return Err(ModelError::DeviceReferenced(id));
        }
        if self
            .terminal_bridges
            .values()
            .any(|b| b.terminals().any(|t| self.terminal_owner(t) == Some(id)))
        {
            return Err(ModelError::DeviceReferenced(id));
        }
        for terminal in device.terminals() {
            self.terminal_owners.remove(&terminal.id());
        }
        self.devices
            .remove(&id)
            .ok_or(ModelError::MissingDevice(id))
    }

    /// Insert a conductor; free ends are allowed, dangling references are not.
    /// # Errors
    /// Rejects duplicate IDs, nonexistent terminals, or unexposed crossed boundaries atomically.
    pub fn insert_conductor(&mut self, conductor: Conductor) -> Result<(), ModelError> {
        if self.conductors.contains_key(&conductor.id()) {
            return Err(ModelError::DuplicateConductor(conductor.id()));
        }
        self.check_conductor(&conductor)?;
        self.conductors.insert(conductor.id(), conductor);
        Ok(())
    }

    /// Check indexed pinned ownership before an electrical edit, including both-free wires.
    /// # Errors
    /// Missing conductors or immutable pinned-instance internals reject without mutation.
    pub fn require_editable_conductor(&self, id: ConductorId) -> Result<(), ModelError> {
        self.conductor(id).ok_or(ModelError::MissingConductor(id))?;
        self.ensure_editable(OwnedObject::Conductor(id))
    }

    /// Remove a conductor, retaining its identity and endpoints in the return value.
    /// # Errors
    /// Returns a missing-conductor, drawing-route, ownership, or cable-membership error without mutation.
    pub fn remove_conductor(&mut self, id: ConductorId) -> Result<Conductor, ModelError> {
        if self.drawing.conductor_routes(id).next().is_some() {
            return Err(crate::RouteError::ConductorInUse(id).into());
        }
        self.ensure_editable(OwnedObject::Conductor(id))?;
        if self.conductor_cables.contains_key(&id) {
            return Err(ModelError::ConductorInCable(id));
        }
        let conductor = self
            .conductors
            .remove(&id)
            .ok_or(ModelError::MissingConductor(id))?;
        self.wire_numbers.remove(&id);
        Ok(conductor)
    }

    /// Set one termination, returning the previous attachment for undo.
    /// # Errors
    /// Unknown references, unexposed boundaries, or cable endpoint mismatches are
    /// rejected before mutation.
    pub fn set_termination(
        &mut self,
        id: ConductorId,
        end: End,
        terminal: Option<TerminalId>,
    ) -> Result<Option<TerminalId>, ModelError> {
        let current = self
            .conductors
            .get(&id)
            .ok_or(ModelError::MissingConductor(id))?;
        if current.endpoint(end) != terminal {
            self.ensure_editable(OwnedObject::Conductor(id))?;
        }
        let mut candidate = current.clone();
        candidate.set_endpoint(end, terminal);
        self.check_conductor(&candidate)?;
        let conductor = self
            .conductors
            .get_mut(&id)
            .ok_or(ModelError::MissingConductor(id))?;
        let previous = conductor.endpoint(end);
        conductor.set_endpoint(end, terminal);
        Ok(previous)
    }

    /// Recheck complete hierarchy, interfaces, wiring, and cable endpoint consistency.
    /// # Errors
    /// Returns the first structural/boundary error in deterministic validation order.
    pub fn validate(&self) -> Result<(), ModelError> {
        self.validate_global_labels()?;
        self.validate_connectors()?;
        self.validate_parts()?;
        self.validate_part_mappings()?;
        self.validate_cable_parts()?;
        self.validate_hierarchy()?;
        self.validate_hierarchy_drawings()?;
        self.validate_connection_labels()?;
        self.validate_wire_numbers()?;
        for conductor in self.conductors.values() {
            self.check_conductor(conductor)?;
        }
        for cable in self.cables.values() {
            self.check_cable(cable)?;
        }
        for bridge in self.terminal_bridges.values() {
            self.check_terminal_bridge(bridge)?;
        }
        self.validate_instances()?;
        self.drawing.validate()?;
        for choice in [
            self.template_defaults.schematic,
            self.template_defaults.cover,
            self.template_defaults.drawing_list,
        ] {
            self.check_template_default(choice)?;
        }
        for d in &self.drawing_documents {
            self.check_template_default(d.default_template)?;
        }
        self.validate_sheets()?;
        self.validate_drawing_documents()?;
        self.check_drawing_references(&self.drawing)?;
        self.validate_symbols()?;
        self.validate_object_label_offsets()?;
        Ok(())
    }

    fn check_terminal(&self, terminal: Option<TerminalId>) -> Result<(), ModelError> {
        if let Some(id) = terminal
            && !self.terminal_owners.contains_key(&id)
        {
            return Err(ModelError::MissingTerminal(id));
        }
        Ok(())
    }

    fn check_conductor(&self, conductor: &Conductor) -> Result<(), ModelError> {
        for end in [End::A, End::B] {
            self.check_terminal(conductor.endpoint(end))?;
            if let Some(t) = conductor.endpoint(end) {
                self.check_connector_terminal(t)?;
            }
        }
        self.check_boundaries(conductor.endpoint(End::A), conductor.endpoint(End::B))?;
        self.check_instance_wire(conductor)?;
        self.check_conductor_routes(conductor)?;
        if let Some(cable_id) = self.conductor_cables.get(&conductor.id()) {
            let cable = self
                .cables
                .get(cable_id)
                .ok_or(ModelError::MissingCable(*cable_id))?;
            self.check_core_endpoints(cable, conductor)?;
        }
        Ok(())
    }
}
