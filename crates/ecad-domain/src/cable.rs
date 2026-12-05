//! Cable-level overview intent over the same conductors used in detailed wiring.

use crate::{CableId, ConductorId, DeviceId, End, ModelError, SubsystemId};
use std::collections::BTreeSet;

/// A cable overview endpoint; subsystem cores must use exposed terminals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CableEndpoint {
    /// A particular device occurrence.
    Device(DeviceId),
    /// A functional subsystem's external interface.
    Subsystem(SubsystemId),
}

/// One assembly with ordered overview ends and individually identified conductors.
///
/// Conductor A/B attachments correspond to cable A/B ends. Empty assemblies and
/// unterminated cores are valid drafts. Pairs/screens/bonds are cable-owned; manufacturer type data remains later work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cable {
    id: CableId,
    designation: String,
    class: String,
    endpoints: [CableEndpoint; 2],
    connectors: [Option<crate::ConnectorRef>; 2],
    conductors: BTreeSet<ConductorId>,
    structure: crate::CableStructure,
}

impl Cable {
    /// Construct a cable value; insertion validates endpoint existence and core wiring.
    /// # Errors
    /// Rejects blank designations or duplicate core identities within the supplied list.
    pub fn new(
        id: CableId,
        designation: impl Into<String>,
        a: CableEndpoint,
        b: CableEndpoint,
        conductors: impl IntoIterator<Item = ConductorId>,
    ) -> Result<Self, ModelError> {
        let designation = designation.into();
        if designation.trim().is_empty() {
            return Err(ModelError::EmptyLabel);
        }
        let mut members = BTreeSet::new();
        for conductor in conductors {
            if !members.insert(conductor) {
                return Err(ModelError::DuplicateCableMember(conductor));
            }
        }
        Ok(Self {
            id,
            designation,
            class: String::new(),
            endpoints: [a, b],
            connectors: [None; 2],
            conductors: members,
            structure: Default::default(),
        })
    }

    /// Functional cable class copied from the library at creation (empty when unspecified).
    pub fn class(&self) -> &str {
        &self.class
    }
    /// Set the functional class used for overview drawing defaults.
    pub fn with_class(mut self, class: String) -> Result<Self, ModelError> {
        if class.len() > 256 {
            return Err(crate::ConductorPhysicalError::Text.into());
        }
        self.class = class;
        Ok(self)
    }
    /// Borrow source-owned pair, screen and bond records.
    pub fn structure(&self) -> &crate::CableStructure {
        &self.structure
    }
    /// Install complete construction intent on a cable value.
    /// # Errors
    /// References outside this cable's core membership reject without changing a project.
    pub fn with_structure(mut self, structure: crate::CableStructure) -> Result<Self, ModelError> {
        structure.validate_cores(&self.conductors)?;
        self.structure = structure;
        Ok(self)
    }

    /// Return the assembly identity.
    pub fn id(&self) -> CableId {
        self.id
    }
    /// Return the human-readable cable identifier.
    pub fn designation(&self) -> &str {
        &self.designation
    }
    /// Return an ordered overview endpoint; this does not imply signal direction.
    pub fn endpoint(&self, end: End) -> CableEndpoint {
        self.endpoints[match end {
            End::A => 0,
            End::B => 1,
        }]
    }
    /// Update an ordered whole-device overview endpoint on a detached cable value.
    /// Installing the value validates all retained construction and core wiring.
    pub fn with_endpoint(mut self, end: End, endpoint: CableEndpoint) -> Self {
        self.endpoints[usize::from(end == End::B)] = endpoint;
        self
    }
    /// Iterate core identities deterministically.
    pub fn conductors(&self) -> impl ExactSizeIterator<Item = ConductorId> + '_ {
        self.conductors.iter().copied()
    }
}

impl Cable {
    /// Real connector at an ordered cable end; None retains the legacy whole-device/interface endpoint.
    pub fn connector(&self, end: End) -> Option<crate::ConnectorRef> {
        self.connectors[match end {
            End::A => 0,
            End::B => 1,
        }]
    }
    /// Capture connector attachments without changing any core terminations.
    /// # Errors
    /// Existence, exclusivity and endpoint/contact ownership are validated on project insertion.
    pub fn with_connectors(mut self, connectors: [Option<crate::ConnectorRef>; 2]) -> Self {
        self.connectors = connectors;
        self
    }
}
