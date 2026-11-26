//! Device-local fixed continuity, independent of wires and drawing representations.

use crate::{InternalLinkId, ModelError, TerminalId};
use std::collections::BTreeSet;

/// A fixed conductive relation between at least two terminals of one device.
///
/// Identity is scoped to its device: use `(DeviceId, InternalLinkId)` in project
/// references. The same local ID in different device occurrences is independent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InternalLink {
    id: InternalLinkId,
    terminals: BTreeSet<TerminalId>,
}
impl InternalLink {
    /// Construct a fixed link without inferring continuity from terminal labels.
    /// # Errors
    /// Rejects repeated terminals or fewer than two distinct terminals. Device
    /// construction/insertion separately checks that every terminal belongs to it.
    pub fn new(
        id: InternalLinkId,
        terminals: impl IntoIterator<Item = TerminalId>,
    ) -> Result<Self, ModelError> {
        let mut members = BTreeSet::new();
        for terminal in terminals {
            if !members.insert(terminal) {
                return Err(ModelError::DuplicateLinkTerminal(id, terminal));
            }
        }
        if members.len() < 2 {
            return Err(ModelError::InternalLinkTooSmall(id));
        }
        Ok(Self {
            id,
            terminals: members,
        })
    }
    /// Return the stable identity within the owning device.
    pub fn id(&self) -> InternalLinkId {
        self.id
    }
    /// Iterate declared terminals in canonical identity order.
    pub fn terminals(&self) -> impl ExactSizeIterator<Item = TerminalId> + '_ {
        self.terminals.iter().copied()
    }
}

impl crate::Device {
    /// Copy fixed links into an uncommitted device value.
    /// # Errors
    /// Rejects duplicate link IDs and terminals not owned by this device.
    pub fn with_internal_links(
        mut self,
        links: impl IntoIterator<Item = InternalLink>,
    ) -> Result<Self, ModelError> {
        let mut candidate = std::collections::BTreeMap::new();
        for link in links {
            self.check_internal_link(&link)?;
            let id = link.id();
            if candidate.insert(id, link).is_some() {
                return Err(ModelError::DuplicateInternalLink(self.id(), id));
            }
        }
        self.internal_links = candidate;
        Ok(self)
    }
    /// Inspect fixed links without exposing committed mutable storage.
    pub fn internal_links(&self) -> impl ExactSizeIterator<Item = &InternalLink> {
        self.internal_links.values()
    }
    pub(crate) fn check_internal_link(&self, link: &InternalLink) -> Result<(), ModelError> {
        for terminal in link.terminals() {
            if !self.owns_terminal(terminal) {
                return Err(ModelError::LinkTerminalOutsideDevice(self.id(), terminal));
            }
        }
        Ok(())
    }
}
