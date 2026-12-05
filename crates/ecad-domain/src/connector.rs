//! Named device-owned terminal groups; collapsed presentations never create a conductive bus.
use crate::*;
use std::collections::{BTreeMap, BTreeSet};
/// Complete occurrence identity of a connector, independent of drawing representations.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConnectorRef {
    /// Owner of the actual contact terminals.
    pub device: DeviceId,
    /// Stable local connector identity within that device.
    pub connector: ConnectorId,
}
/// One named connector's real contacts and explicit external unwired intent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Connector {
    /// Stable device-local identity.
    pub id: ConnectorId,
    /// Engineering name such as ETH1 or J1; never an identity key.
    pub name: String,
    /// Existing actual terminals and unique connector-local printed references.
    pub contacts: BTreeMap<TerminalId, String>,
    /// Contacts explicitly declared externally unwired; absence means unresolved.
    pub unused: BTreeSet<TerminalId>,
    /// True when the containing device is the standalone connector itself.
    pub standalone: bool,
    /// Optional equipment-port MFP reference; standalone parts use device selection.
    pub part: Option<ManufacturerPartRef>,
}
impl Connector {
    pub(crate) fn validate(&self, device: &Device) -> Result<(), ModelError> {
        let invalid = |s: &str| ConnectorError(s.into());
        if self.name.trim().is_empty()
            || self.name.len() > 256
            || self.contacts.is_empty()
            || self.contacts.len() > 256
        {
            return Err(invalid("Give the connector a name and 1–256 real contacts").into());
        }
        if self.contacts.keys().any(|t| !device.owns_terminal(*t))
            || !self
                .unused
                .is_subset(&self.contacts.keys().copied().collect())
        {
            return Err(invalid("Connector contacts must belong to their actual device").into());
        }
        let names: BTreeSet<_> = self.contacts.values().collect();
        if names.len() != self.contacts.len()
            || names.iter().any(|s| s.trim().is_empty() || s.len() > 256)
        {
            return Err(invalid("Use unique nonblank references within each connector").into());
        }
        if self.standalone
            && (self.part.is_some() || self.contacts.len() != device.terminals().len())
        {
            return Err(invalid(
                "A standalone connector owns all device contacts; select its MFP on the device",
            )
            .into());
        }
        Ok(())
    }
}
/// Actionable connector/group/attachment validation failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectorError(pub String);
impl std::fmt::Display for ConnectorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for ConnectorError {}
impl Device {
    /// Inspect source-owned connector groups in stable local identity order.
    pub fn connectors(&self) -> impl ExactSizeIterator<Item = &Connector> {
        self.connectors.values()
    }
    /// Resolve an actual connector group.
    pub fn connector(&self, id: ConnectorId) -> Option<&Connector> {
        self.connectors.get(&id)
    }
    /// Resolve the physical group containing an actual terminal.
    pub fn terminal_connector(&self, terminal: TerminalId) -> Option<ConnectorId> {
        self.connector_contacts.get(&terminal).copied()
    }
    /// Build a device with validated, disjoint physical connector groups.
    /// # Errors
    /// Foreign contacts, repeated names/groups or overlapping contacts reject.
    pub fn with_connectors(mut self, connectors: Vec<Connector>) -> Result<Self, ModelError> {
        let mut groups = BTreeMap::new();
        let mut members = BTreeMap::new();
        let mut names = BTreeSet::new();
        for group in connectors {
            group.validate(&self)?;
            if !names.insert(group.name.clone())
                || groups.contains_key(&group.id)
                || group.contacts.keys().any(|t| members.contains_key(t))
            {
                return Err(ConnectorError(
                    "Use distinct connector groups, names and real contacts on each device".into(),
                )
                .into());
            }
            for t in group.contacts.keys() {
                members.insert(*t, group.id);
            }
            groups.insert(group.id, group);
        }
        self.connectors = groups;
        self.connector_contacts = members;
        Ok(self)
    }
}
