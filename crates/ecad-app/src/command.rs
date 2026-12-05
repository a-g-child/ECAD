//! Electrical edits and exact localized inverses; no full-document snapshots.

use ecad_domain::{
    Cable, CableId, Conductor, ConductorId, Device, DeviceId, End, InterfacePort, InterfacePortId,
    ModelError, Project, Subsystem, SubsystemId, TerminalId,
};
use ecad_domain::{DefinitionRef, InstanceBinding, InstanceState, SubsystemRevision};
use std::sync::Arc;
#[path = "command_numbers.rs"]
mod numbers;

/// A committed document edit, independent of UI tool activation or transport DTOs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    /// Set the name of a project net; None removes it. The inverse retains its exact identity.
    NamedNet(ecad_domain::NetId, Option<String>),
    /// Place, reposition or remove a named signal tag.
    GlobalLabel(ecad_domain::LabelId, Option<ecad_domain::GlobalLabel>),
    /// Replace validated source-owned connector groups on one actual device.
    DeviceConnectors {
        /// Actual terminal owner.
        device: DeviceId,
        /// Complete connector groups.
        groups: Vec<ecad_domain::Connector>,
    },
    /// Replace a view-local cable depiction without rewiring its cores.
    SymbolCableLink {
        /// Captured drawing view.
        view: ecad_domain::ViewId,
        /// Actual assembly.
        cable: ecad_domain::CableId,
        /// Exact depiction, or removal.
        link: Option<ecad_domain::SymbolCableLink>,
    },
    /// Bundle a project-local immutable cable declaration.
    InsertCablePart(Arc<ecad_domain::CablePart>),
    /// Remove only an unused cable declaration.
    RemoveCablePart(ecad_domain::ManufacturerPartRef),
    /// Replace independent real-cable requirements/selection with an exact inverse.
    CablePartState {
        /// Actual existing cable.
        cable: CableId,
        /// Complete desired requirements and explicit real-core mapping.
        state: ecad_domain::CablePartState,
    },
    /// Bundle an immutable project part declaration, outside any external publication workflow.
    InsertManufacturerPart(Arc<ecad_domain::ManufacturerPart>),
    /// Remove only an unused bundled declaration.
    RemoveManufacturerPart(ecad_domain::ManufacturerPartRef),
    /// Replace one real occurrence's complete generic requirements/selection with an exact inverse.
    DevicePartState {
        /// Real existing device.
        device: DeviceId,
        /// Complete explicit desired state; default restores wholly generic design.
        state: ecad_domain::DevicePartState,
    },
    /// Replace an occurrence assignment and its exact offline reference evidence atomically.
    DevicePartChoice {
        /// Actual existing device.
        device: DeviceId,
        /// Independent requirements and physical selection.
        state: ecad_domain::DevicePartState,
        /// Complete offline structural correspondence, or no saved reference intent.
        mapping: Option<ecad_domain::OccurrencePartMapping>,
    },
    /// Bundle an immutable connector profile without publishing to a shared library.
    InsertConnectorProfile(Arc<ecad_domain::ConnectorProfile>),
    /// Remove an unused profile, retaining its exact body in history.
    RemoveConnectorProfile(ecad_domain::ConnectorProfileRef),
    /// Replace one whole drawing representation; None removes only that representation.
    ConnectionLabel {
        /// Stable drawing identity.
        id: ecad_domain::ConnectionLabelId,
        /// Desired complete representation, whose identity must match.
        label: Option<ecad_domain::ConnectionLabel>,
    },
    /// Replace sheet-owned hierarchy layouts with exact addressed inverses.
    HierarchyDrawings(
        std::collections::BTreeMap<ecad_domain::SheetId, Option<ecad_domain::HierarchyDrawing>>,
    ),
    /// Replace complete cable bodies atomically, preserving cross-view references.
    ReplaceCables(std::collections::BTreeMap<CableId, Option<Cable>>),
    /// Replace complete cable construction with exact localized history.
    SetCableStructure {
        /// Real owning cable occurrence.
        cable: CableId,
        /// Full desired pairs, screens and bonds.
        structure: ecad_domain::CableStructure,
    },
    /// Replace one real conductor’s physical properties, retaining an exact inverse.
    SetCorePhysical(ConductorId, ecad_domain::ConductorPhysical),
    /// Install one explicit terminal bridge.
    InsertTerminalBridge(ecad_domain::TerminalBridge),
    /// Replace one installed bridge with an exact previous-body inverse.
    ReplaceTerminalBridge(ecad_domain::TerminalBridge),
    /// Remove an editable bridge without touching wires or drawing geometry.
    RemoveTerminalBridge(ecad_domain::TerminalBridgeId),
    /// Insert a device-local fixed conductive relation.
    InsertInternalLink {
        /// Editable owning device.
        device: DeviceId,
        /// Validated link identity and members.
        link: ecad_domain::InternalLink,
    },
    /// Remove a device-local fixed relation, retaining its exact members for undo.
    RemoveInternalLink {
        /// Owning device.
        device: DeviceId,
        /// Existing device-local identity.
        link: ecad_domain::InternalLinkId,
    },
    /// Simultaneously replace addressed project numbers, validating the final map and retaining exact old values.
    ReplaceWireNumbers(std::collections::BTreeMap<ConductorId, Option<String>>),
    /// Saved symbol bodies, complete placements and exact owned group layouts.
    Symbol(Box<crate::SymbolCommand>),
    /// Replace complete template/default assignments with exact localized undo.
    TemplateAssignments(ecad_domain::TemplateAssignments),
    /// Bundle an explicitly selected complete template revision; does not assign sheets.
    InsertTemplateRevision(Arc<ecad_domain::TemplateRevision>),
    /// Remove a bundled template body, with its exact body retained by undo.
    RemoveTemplateRevision(ecad_domain::TemplateRevisionRef),
    /// Replace only project creation-template choices; existing sheets keep their frame.
    TemplateDefaults(ecad_domain::DrawingTemplateDefaults),
    /// Logical drawing package metadata and sheet ownership with exact inverses.
    DrawingDocument(crate::DrawingDocumentCommand),
    /// Paper-sheet layout with exact localized history.
    Sheet(crate::SheetCommand),
    /// Replace portable project metadata with an exact localized inverse.
    ProjectMetadata(ecad_domain::ProjectMetadata),
    /// Whole-route geometry and placed-terminal layout with exact local inverses.
    Route(crate::RouteCommand),
    /// Drawing content, shared styles, and creation settings with localized inverses.
    Drawing(crate::DrawingCommand),
    /// Restore exact literal/override state, used for inheritance-aware undo and reset.
    SetPropertyState {
        /// Existing addressed object.
        target: ecad_domain::ObjectRef,
        /// Stable field identity.
        property: ecad_domain::PropertyId,
        /// Literal value or exact override/inheritance state.
        state: ecad_domain::PropertyState,
    },
    /// Change one supported real field with validated access and an exact localized inverse.
    SetProperty {
        /// Existing electrical object whose field changes.
        target: ecad_domain::ObjectRef,
        /// Stable property identity, independent of display names.
        property: ecad_domain::PropertyId,
        /// Typed proposed value.
        value: ecad_domain::PropertyValue,
    },
    /// Adopt one reviewed revision; inverse restores the previous binding and content.
    AdoptInstance {
        /// Pin observed during planning; rejects stale or locally detached content.
        expected: InstanceBinding,
        /// Same-lineage target with preserved surviving identities.
        target: InstanceBinding,
    },
    /// Restore a removed conductor and its exact project occurrence number.
    RestoreNumberedConductor {
        /// Exact removed conductor.
        conductor: Conductor,
        /// Retained project number.
        number: String,
    },
    /// Restore adoption and the previous occurrence parameters, including removed conductors.
    RestoreNumberedAdoption {
        /// Current source pin.
        expected: InstanceBinding,
        /// Pin being restored.
        target: InstanceBinding,
        /// Exact numbers on the restored occurrence.
        numbers: std::collections::BTreeMap<ConductorId, String>,
        /// Device source bodies introduced by the forward adoption, removed on restoration.
        remove_parts: Vec<ecad_domain::ManufacturerPartRef>,
        /// Cable source bodies introduced by the forward adoption, removed on restoration.
        remove_cable_parts: Vec<ecad_domain::ManufacturerPartRef>,
    },
    /// Bundle one immutable reusable revision into the project.
    InsertDefinition(Arc<SubsystemRevision>),
    /// Remove a bundled revision only when no pin or local origin references it.
    RemoveDefinition(DefinitionRef),
    /// Pin an already-materialized occurrence after exact correspondence checks.
    BindInstance(InstanceBinding),
    /// Make one occurrence project-local while retaining its objects and wiring.
    DetachInstance(SubsystemId),
    /// Deliberately forget a local variant's source ancestry without changing objects.
    ForgetLocalOrigin(SubsystemId),
    /// Reversible validated link/provenance transition, used by lifecycle undo.
    SetInstanceState {
        /// Placed root whose state changes.
        root: SubsystemId,
        /// Desired pin, local ancestry, or deliberate unlinking.
        state: InstanceState,
    },
    /// Insert a project-local functional block.
    InsertSubsystem(Subsystem),
    /// Remove an empty unreferenced block.
    RemoveSubsystem(SubsystemId),
    /// Change containment without altering identity or electrical connections.
    SetSubsystemParent {
        /// Occurrence to reparent.
        subsystem: SubsystemId,
        /// New containing block or project root.
        parent: Option<SubsystemId>,
    },
    /// Move a device between functional scopes.
    SetDeviceSubsystem {
        /// Device occurrence being moved.
        device: DeviceId,
        /// New block or project root.
        subsystem: Option<SubsystemId>,
    },
    /// Expose an internal terminal through a functional interface.
    InsertPort(InterfacePort),
    /// Remove an unused interface exposure.
    RemovePort(InterfacePortId),
    /// Group existing conductors into an overview cable.
    InsertCable(Cable),
    /// Remove a cable grouping while retaining the conductors.
    RemoveCable(CableId),
    /// Insert a generic device and its terminals.
    InsertDevice(Device),
    /// Remove an unconnected device.
    RemoveDevice(DeviceId),
    /// Insert one conductor, allowing unassigned ends.
    InsertConductor(Conductor),
    /// Remove one conductor without removing its devices.
    RemoveConductor(ConductorId),
    /// Change one attachment without changing conductor identity.
    SetTermination {
        /// Conductor being edited.
        conductor: ConductorId,
        /// Endpoint being edited.
        end: End,
        /// Existing terminal or `None` for a free end.
        terminal: Option<TerminalId>,
    },
}

impl Command {
    /// Apply one validated edit, returning its inverse or `None` for a no-op.
    pub(crate) fn apply(&self, project: &mut Project) -> Result<Option<Self>, ModelError> {
        let inverse = match self {
            Self::InsertCablePart(p) => {
                if !project.insert_cable_part(p.clone())? {
                    return Ok(None);
                }
                Self::RemoveCablePart(p.reference())
            }
            Self::RemoveCablePart(r) => Self::InsertCablePart(project.remove_cable_part(*r)?),
            Self::CablePartState { cable, state } => {
                let old = project.set_cable_part_state(*cable, state.clone())?;
                if &old == state {
                    return Ok(None);
                }
                Self::CablePartState {
                    cable: *cable,
                    state: old,
                }
            }

            Self::DeviceConnectors { device, groups } => {
                let old = project.set_device_connectors(*device, groups.clone())?;
                if &old == groups {
                    return Ok(None);
                }
                Self::DeviceConnectors {
                    device: *device,
                    groups: old,
                }
            }
            Self::SymbolCableLink { view, cable, link } => {
                let old = project.set_symbol_cable_link(*view, *cable, link.clone())?;
                if &old == link {
                    return Ok(None);
                }
                Self::SymbolCableLink {
                    view: *view,
                    cable: *cable,
                    link: old,
                }
            }
            Self::InsertManufacturerPart(p) => {
                if !project.insert_manufacturer_part(p.clone())? {
                    return Ok(None);
                }
                Self::RemoveManufacturerPart(p.reference())
            }
            Self::RemoveManufacturerPart(r) => {
                Self::InsertManufacturerPart(project.remove_manufacturer_part(*r)?)
            }
            Self::DevicePartState { device, state } => {
                let mapping = project.part_reference_mapping(*device).cloned();
                let old = project.set_device_part_state(*device, state.clone())?;
                if &old == state {
                    return Ok(None);
                }
                Self::DevicePartChoice {
                    device: *device,
                    state: old,
                    mapping,
                }
            }
            Self::DevicePartChoice {
                device,
                state,
                mapping,
            } => {
                let old =
                    project.set_device_part_choice(*device, state.clone(), mapping.clone())?;
                if old == (state.clone(), mapping.clone()) {
                    return Ok(None);
                }
                Self::DevicePartChoice {
                    device: *device,
                    state: old.0,
                    mapping: old.1,
                }
            }
            Self::InsertConnectorProfile(p) => {
                if !project.insert_connector_profile(p.clone())? {
                    return Ok(None);
                }
                Self::RemoveConnectorProfile(p.reference())
            }
            Self::RemoveConnectorProfile(r) => {
                Self::InsertConnectorProfile(project.remove_connector_profile(*r)?)
            }
            Self::ConnectionLabel { id, label } => {
                if project.connection_label(*id) == label.as_ref() {
                    return Ok(None);
                }
                let old = if let Some(label) = label {
                    if label.id != *id {
                        return Err(ecad_domain::ConnectionLabelError::Invalid(
                            "Label identity does not match command target".into(),
                        )
                        .into());
                    }
                    project.upsert_connection_label(label.clone())?
                } else {
                    Some(project.remove_connection_label(*id)?)
                };
                Self::ConnectionLabel {
                    id: *id,
                    label: old,
                }
            }
            Self::HierarchyDrawings(changes) => {
                let old = project.replace_hierarchy_drawings(changes.clone())?;
                if &old == changes {
                    return Ok(None);
                }
                Self::HierarchyDrawings(old)
            }
            Self::ReplaceCables(changes) => {
                let old = project.replace_cables(changes.clone())?;
                if &old == changes {
                    return Ok(None);
                }
                Self::ReplaceCables(old)
            }
            Self::SetCableStructure { cable, structure } => {
                let old = project.set_cable_structure(*cable, structure.clone())?;
                if &old == structure {
                    return Ok(None);
                }
                Self::SetCableStructure {
                    cable: *cable,
                    structure: old,
                }
            }
            Self::SetCorePhysical(id, value) => {
                let old = project.set_conductor_physical(*id, value.clone())?;
                if old == *value {
                    return Ok(None);
                }
                Self::SetCorePhysical(*id, old)
            }
            Self::InsertTerminalBridge(b) => {
                project.insert_terminal_bridge(b.clone())?;
                Self::RemoveTerminalBridge(b.id())
            }
            Self::RemoveTerminalBridge(id) => {
                Self::InsertTerminalBridge(project.remove_terminal_bridge(*id)?)
            }
            Self::ReplaceTerminalBridge(b) => {
                let old = project.replace_terminal_bridge(b.clone())?;
                if &old == b {
                    return Ok(None);
                }
                Self::ReplaceTerminalBridge(old)
            }
            Self::InsertInternalLink { device, link } => {
                project.insert_internal_link(*device, link.clone())?;
                Self::RemoveInternalLink {
                    device: *device,
                    link: link.id(),
                }
            }
            Self::RemoveInternalLink { device, link } => Self::InsertInternalLink {
                device: *device,
                link: project.remove_internal_link(*device, *link)?,
            },
            Self::ReplaceWireNumbers(changes) => {
                let previous = project.replace_wire_numbers(changes.clone())?;
                if &previous == changes {
                    return Ok(None);
                }
                Self::ReplaceWireNumbers(previous)
            }
            Self::Symbol(command) => {
                return Ok(command.apply(project)?.map(|c| Self::Symbol(Box::new(c))));
            }
            Self::TemplateAssignments(value) => {
                if &project.template_assignments() == value {
                    return Ok(None);
                }
                Self::TemplateAssignments(project.replace_template_assignments(value.clone())?)
            }
            Self::InsertTemplateRevision(revision) => {
                if !project.insert_template_revision(Arc::clone(revision))? {
                    return Ok(None);
                }
                Self::RemoveTemplateRevision(revision.reference())
            }
            Self::RemoveTemplateRevision(pin) => {
                Self::InsertTemplateRevision(project.remove_template_revision(*pin)?)
            }
            Self::DrawingDocument(command) => {
                return Ok(command.apply(project)?.map(Self::DrawingDocument));
            }
            Self::Sheet(command) => return Ok(command.apply(project)?.map(Self::Sheet)),
            Self::TemplateDefaults(value) => {
                if project.template_defaults() == value {
                    return Ok(None);
                }
                let previous = project.replace_template_defaults(value.clone())?;
                Self::TemplateDefaults(previous)
            }
            Self::GlobalLabel(id, label) => {
                let old = project.set_global_label(*id, *label)?;
                if old == *label {
                    return Ok(None);
                }
                Self::GlobalLabel(*id, old)
            }
            Self::NamedNet(id, name) => {
                let old = project.set_named_net(*id, name.as_deref())?;
                if old.as_ref() == project.named_nets().get(id) {
                    return Ok(None);
                }
                Self::NamedNet(*id, old)
            }
            Self::ProjectMetadata(value) => {
                let previous = project.replace_metadata(value.clone());
                if previous == *value {
                    return Ok(None);
                }
                Self::ProjectMetadata(previous)
            }
            Self::Route(command) => return Ok(command.apply(project)?.map(Self::Route)),
            Self::Drawing(command) => return Ok(command.apply(project)?.map(Self::Drawing)),
            Self::SetPropertyState {
                target,
                property,
                state,
            } => {
                let previous = project.set_property_state(*target, *property, state.clone())?;
                if previous == *state {
                    return Ok(None);
                }
                Self::SetPropertyState {
                    target: *target,
                    property: *property,
                    state: previous,
                }
            }
            Self::SetProperty {
                target,
                property,
                value,
            } => {
                let previous = project.property_state(*target, *property)?;
                project.set_property(*target, *property, value.clone())?;
                if previous == project.property_state(*target, *property)? {
                    return Ok(None);
                }
                Self::SetPropertyState {
                    target: *target,
                    property: *property,
                    state: previous,
                }
            }
            Self::AdoptInstance { expected, target } => {
                if expected == target {
                    project.validate_adoption(expected, target)?;
                    return Ok(None);
                }
                numbers::adopt(project, expected, target, None, (&[], &[]))?
            }
            Self::RestoreNumberedAdoption {
                expected,
                target,
                numbers,
                remove_parts,
                remove_cable_parts,
            } => numbers::adopt(
                project,
                expected,
                target,
                Some(numbers),
                (remove_parts, remove_cable_parts),
            )?,
            Self::RestoreNumberedConductor { conductor, number } => {
                let mut candidate = project.clone();
                candidate.insert_conductor(conductor.clone())?;
                candidate.set_wire_number(conductor.id(), Some(number.clone()))?;
                *project = candidate;
                Self::RemoveConductor(conductor.id())
            }
            Self::InsertDefinition(revision) => {
                if !project.insert_definition(Arc::clone(revision))? {
                    return Ok(None);
                }
                Self::RemoveDefinition(revision.source())
            }
            Self::RemoveDefinition(source) => {
                Self::InsertDefinition(project.remove_definition(*source)?)
            }
            Self::BindInstance(binding) => {
                let previous = project.instance_state(binding.root());
                project.bind_instance(binding.clone())?;
                Self::SetInstanceState {
                    root: binding.root(),
                    state: previous,
                }
            }
            Self::DetachInstance(root) => Self::SetInstanceState {
                root: *root,
                state: InstanceState::Pinned(project.detach_instance(*root)?),
            },
            Self::ForgetLocalOrigin(root) => Self::SetInstanceState {
                root: *root,
                state: InstanceState::Local(project.forget_local_origin(*root)?),
            },
            Self::SetInstanceState { root, state } => {
                let previous = project.set_instance_state(*root, state.clone())?;
                if previous == *state {
                    return Ok(None);
                }
                Self::SetInstanceState {
                    root: *root,
                    state: previous,
                }
            }
            Self::InsertSubsystem(subsystem) => {
                project.insert_subsystem(subsystem.clone())?;
                Self::RemoveSubsystem(subsystem.id())
            }
            Self::RemoveSubsystem(id) => Self::InsertSubsystem(project.remove_subsystem(*id)?),
            Self::SetSubsystemParent { subsystem, parent } => {
                let previous = project.set_subsystem_parent(*subsystem, *parent)?;
                if previous == *parent {
                    return Ok(None);
                }
                Self::SetSubsystemParent {
                    subsystem: *subsystem,
                    parent: previous,
                }
            }
            Self::SetDeviceSubsystem { device, subsystem } => {
                let previous = project.set_device_subsystem(*device, *subsystem)?;
                if previous == *subsystem {
                    return Ok(None);
                }
                Self::SetDeviceSubsystem {
                    device: *device,
                    subsystem: previous,
                }
            }
            Self::InsertPort(port) => {
                project.insert_port(port.clone())?;
                Self::RemovePort(port.id())
            }
            Self::RemovePort(id) => Self::InsertPort(project.remove_port(*id)?),
            Self::InsertCable(cable) => {
                project.insert_cable(cable.clone())?;
                Self::RemoveCable(cable.id())
            }
            Self::RemoveCable(id) => Self::InsertCable(project.remove_cable(*id)?),
            Self::InsertDevice(device) => {
                project.insert_device(device.clone())?;
                Self::RemoveDevice(device.id())
            }
            Self::RemoveDevice(id) => Self::InsertDevice(project.remove_device(*id)?),
            Self::InsertConductor(conductor) => {
                project.insert_conductor(conductor.clone())?;
                Self::RemoveConductor(conductor.id())
            }
            Self::RemoveConductor(id) => {
                let number = project.wire_number(*id).map(str::to_owned);
                let conductor = project.remove_conductor(*id)?;
                match number {
                    Some(number) => Self::RestoreNumberedConductor { conductor, number },
                    None => Self::InsertConductor(conductor),
                }
            }
            Self::SetTermination {
                conductor,
                end,
                terminal,
            } => {
                let previous = project.set_termination(*conductor, *end, *terminal)?;
                if previous == *terminal {
                    return Ok(None);
                }
                Self::SetTermination {
                    conductor: *conductor,
                    end: *end,
                    terminal: previous,
                }
            }
        };
        Ok(Some(inverse))
    }
}
