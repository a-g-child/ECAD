//! Indexed source ownership and atomic edits of installed terminal bridges.
use super::Project;
use crate::{
    ModelError, ReuseError, TerminalBridge, TerminalBridgeError, TerminalBridgeId, TerminalId,
    reuse::OwnedObject,
};
impl Project {
    /// Iterate actual installed bridges, independently of wires and drawings.
    pub fn terminal_bridges(&self) -> impl ExactSizeIterator<Item = &TerminalBridge> {
        self.terminal_bridges.values()
    }
    /// Inspect one installed bridge by real occurrence identity.
    pub fn terminal_bridge(&self, id: TerminalBridgeId) -> Option<&TerminalBridge> {
        self.terminal_bridges.get(&id)
    }
    /// Whether a bridge's body is pinned to a source revision.
    /// # Errors
    /// Rejects a missing bridge rather than treating it as editable.
    pub fn terminal_bridge_is_pinned(&self, id: TerminalBridgeId) -> Result<bool, ModelError> {
        self.terminal_bridge(id)
            .ok_or(TerminalBridgeError::Missing(id))?;
        Ok(self
            .instance_owners
            .contains_key(&OwnedObject::TerminalBridge(id)))
    }
    /// Whether a local installed bridge may reference this terminal without Make local.
    /// # Errors
    /// Rejects missing terminals; pinned private terminals return false.
    pub fn terminal_bridge_terminal_allowed(&self, id: TerminalId) -> Result<bool, ModelError> {
        self.check_terminal(Some(id))?;
        Ok(self
            .instance_owners
            .get(&OwnedObject::Terminal(id))
            .is_none_or(|root| self.exposes_terminal(*root, id)))
    }
    /// Insert an installed connection without changing conductors, routes or labels.
    /// # Errors
    /// Duplicate IDs, missing/foreign-scope terminals and private pinned references reject.
    pub fn insert_terminal_bridge(&mut self, bridge: TerminalBridge) -> Result<(), ModelError> {
        if self.terminal_bridges.contains_key(&bridge.id()) {
            return Err(TerminalBridgeError::Duplicate(bridge.id()).into());
        }
        self.check_terminal_bridge(&bridge)?;
        self.terminal_bridges.insert(bridge.id(), bridge);
        Ok(())
    }
    /// Replace one editable bridge, returning its exact previous body for history.
    /// # Errors
    /// Missing/pinned targets or invalid complete membership reject without mutation.
    pub fn replace_terminal_bridge(
        &mut self,
        bridge: TerminalBridge,
    ) -> Result<TerminalBridge, ModelError> {
        if !self.terminal_bridges.contains_key(&bridge.id()) {
            return Err(TerminalBridgeError::Missing(bridge.id()).into());
        }
        self.ensure_editable(OwnedObject::TerminalBridge(bridge.id()))?;
        self.check_terminal_bridge(&bridge)?;
        Ok(self
            .terminal_bridges
            .insert(bridge.id(), bridge)
            .expect("checked bridge"))
    }
    /// Remove an editable installed bridge; physical wires and drawings remain exact.
    /// # Errors
    /// Missing/pinned targets reject without mutation.
    pub fn remove_terminal_bridge(
        &mut self,
        id: TerminalBridgeId,
    ) -> Result<TerminalBridge, ModelError> {
        self.ensure_editable(OwnedObject::TerminalBridge(id))?;
        self.terminal_bridges
            .remove(&id)
            .ok_or_else(|| TerminalBridgeError::Missing(id).into())
    }
    pub(super) fn check_terminal_bridge(&self, bridge: &TerminalBridge) -> Result<(), ModelError> {
        self.require_subsystem(bridge.subsystem())?;
        let owner = self
            .instance_owners
            .get(&OwnedObject::TerminalBridge(bridge.id()));
        for terminal in bridge.terminals() {
            self.check_connector_terminal(terminal)?;
            let device = self
                .terminal_owner(terminal)
                .ok_or(ModelError::MissingTerminal(terminal))?;
            if self.devices[&device].subsystem() != bridge.subsystem() {
                return Err(TerminalBridgeError::Scope(bridge.id(), terminal).into());
            }
            if let Some(root) = self.instance_owners.get(&OwnedObject::Terminal(terminal))
                && owner != Some(root)
                && !self.exposes_terminal(*root, terminal)
            {
                return Err(ReuseError::UnexposedInstanceTerminal(*root).into());
            }
        }
        Ok(())
    }
}
