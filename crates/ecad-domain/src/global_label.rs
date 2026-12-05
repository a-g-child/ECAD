//! Logical net labels and their view-local attachment to real conductor representations.
use crate::{
    CableId, ConductorId, DrawingPoint, LabelId, ModelError, NetId, Project, RouteId, ViewId,
};

/// The tag's tip is free or follows a fraction of a run's length (0 to 10000).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetAttachment {
    /// An unconnected tag on the drawing.
    Free(DrawingPoint),
    /// A particular routed representation of a conductor.
    Wire(RouteId, u16),
    /// Reference to a whole cable without assigning a signal to all its cores.
    Cable(CableId, u16),
    /// A specific physical core on a cable overview.
    Core(CableId, ConductorId, u16),
}

/// One independently editable placement of a project net.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlobalLabel {
    /// Named signal identity, independent of its name.
    pub net: NetId,
    /// Local drawing scope.
    pub view: ViewId,
    /// Reference to geometry, or exact free coordinates.
    pub attachment: NetAttachment,
}

impl Project {
    /// Placed labels in stable identity order.
    pub fn global_labels(&self) -> &std::collections::BTreeMap<LabelId, GlobalLabel> {
        &self.global_labels
    }

    /// Validate the references and resolve their physical conductor, if attached.
    pub fn label_conductor(&self, label: GlobalLabel) -> Result<Option<ConductorId>, ModelError> {
        if !self.named_nets().contains_key(&label.net) || self.drawing().view(label.view).is_none()
        {
            return Err(ModelError::NetAttachment(
                "Choose an existing net and schematic view",
            ));
        }
        match label.attachment {
            NetAttachment::Free(_) => Ok(None),
            NetAttachment::Wire(id, along) => self
                .drawing()
                .route(id)
                .filter(|r| r.view == label.view && along <= 10000)
                .map(|r| Some(r.conductor))
                .ok_or(ModelError::NetAttachment(
                    "Choose a wire on the active sheet",
                )),
            NetAttachment::Cable(id, along) => {
                if self.symbol_cable_link(label.view, id).is_some() && along <= 10000 {
                    Ok(None)
                } else {
                    Err(ModelError::NetAttachment(
                        "Choose a cable on the active sheet",
                    ))
                }
            }
            NetAttachment::Core(cable, core, along)
                if self.conductor_cable(core) == Some(cable)
                    && self.symbol_cable_link(label.view, cable).is_some()
                    && along <= 10000 =>
            {
                Ok(Some(core))
            }
            NetAttachment::Core(..) => Err(ModelError::NetAttachment(
                "Choose a core belonging to the selected cable",
            )),
        }
    }

    /// Install or remove one placement, returning its exact prior value.
    pub fn set_global_label(
        &mut self,
        id: LabelId,
        label: Option<GlobalLabel>,
    ) -> Result<Option<GlobalLabel>, ModelError> {
        let Some(label) = label else {
            return Ok(self.global_labels.remove(&id));
        };
        if let Some(wire) = self.label_conductor(label)? {
            self.ensure_editable(crate::reuse::OwnedObject::Conductor(wire))?;
            for (&other, &placed) in &self.global_labels {
                if other != id
                    && placed.net != label.net
                    && self.label_conductor(placed)? == Some(wire)
                {
                    return Err(ModelError::NetAttachment(
                        "This conductor already belongs to another named net",
                    ));
                }
            }
        }
        Ok(self.global_labels.insert(id, label))
    }

    pub(crate) fn validate_global_labels(&self) -> Result<(), ModelError> {
        let mut membership = std::collections::BTreeMap::new();
        for &label in self.global_labels.values() {
            if let Some(wire) = self.label_conductor(label)?
                && membership
                    .insert(wire, label.net)
                    .is_some_and(|old| old != label.net)
            {
                return Err(ModelError::NetAttachment(
                    "A conductor cannot belong to two named nets",
                ));
            }
        }
        Ok(())
    }
}
