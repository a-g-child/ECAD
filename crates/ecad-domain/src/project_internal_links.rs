//! Ownership-checked edits of device-local fixed conductive relations.
use super::Project;
use crate::{DeviceId, InternalLink, InternalLinkId, ModelError, reuse::OwnedObject};

impl Project {
    /// Insert a fixed link on an editable device, without changing any wire or route.
    /// # Errors
    /// Missing/pinned devices, duplicate IDs and foreign terminals reject atomically.
    pub fn insert_internal_link(
        &mut self,
        device: DeviceId,
        link: InternalLink,
    ) -> Result<(), ModelError> {
        let owner = self
            .devices
            .get(&device)
            .ok_or(ModelError::MissingDevice(device))?;
        self.ensure_editable(OwnedObject::Device(device))?;
        owner.check_internal_link(&link)?;
        if owner.internal_links.contains_key(&link.id()) {
            return Err(ModelError::DuplicateInternalLink(device, link.id()));
        }
        self.devices
            .get_mut(&device)
            .expect("checked device")
            .internal_links
            .insert(link.id(), link);
        Ok(())
    }
    /// Remove one fixed link, returning its exact identity and members for undo.
    /// # Errors
    /// Missing devices/links and pinned ownership reject without mutation.
    pub fn remove_internal_link(
        &mut self,
        device: DeviceId,
        link: InternalLinkId,
    ) -> Result<InternalLink, ModelError> {
        self.devices
            .get(&device)
            .ok_or(ModelError::MissingDevice(device))?;
        self.ensure_editable(OwnedObject::Device(device))?;
        self.devices
            .get_mut(&device)
            .expect("checked device")
            .internal_links
            .remove(&link)
            .ok_or(ModelError::MissingInternalLink(device, link))
    }
}
