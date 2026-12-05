//! Real connector ownership, external termination intent and independent cable depictions.
use super::Project;
use crate::*;
use std::collections::BTreeMap;
/// A view-local cable line between existing connector-symbol representations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolCableLink {
    /// Whether this is a freeform overview attached to ordinary single-contact symbols.
    pub overview: bool,
    /// User placement delta for the live object caption, in document micrometres.
    pub label_offset: DrawingPoint,
    /// Actual cable, counted once regardless of depictions.
    pub cable: CableId,
    /// Drawing view owning this depiction.
    pub view: ViewId,
    /// Symbol at the actual A-side connector.
    pub a: SymbolRepresentationId,
    /// Symbol at the actual B-side connector.
    pub b: SymbolRepresentationId,
    /// Complete authored orthogonal path; empty retains the legacy direct depiction.
    pub points: Vec<DrawingPoint>,
    /// View-local drawing intent, independent of the connector and physical cable colours.
    pub appearance: Appearance,
}
impl Project {
    /// Position of a cable attachment on a legacy port or the sole real pin of an overview symbol.
    pub fn cable_attachment_position(&self, id: SymbolRepresentationId) -> Option<DrawingPoint> {
        let symbol = self.symbol_representation(id)?;
        if symbol.pins.len() == 1 {
            let pin = symbol.pins.values().next()?;
            Some(self.drawing().terminal_anchor(pin.anchor)?.position)
        } else if self
            .symbol_revision(symbol.symbol)?
            .connector_contacts()
            .is_some()
        {
            Some(symbol.origin)
        } else {
            None
        }
    }
    /// Resolve a real named connector without consulting any drawing.
    pub fn connector(&self, r: ConnectorRef) -> Option<&Connector> {
        self.device(r.device)?.connector(r.connector)
    }
    /// Iterate independent connector-to-connector cable depictions.
    pub fn symbol_cable_links(&self) -> impl ExactSizeIterator<Item = &SymbolCableLink> {
        self.symbol_cables.values()
    }
    /// Resolve a depiction in one exact view.
    pub fn symbol_cable_link(&self, view: ViewId, cable: CableId) -> Option<&SymbolCableLink> {
        self.symbol_cables.get(&(view, cable))
    }
    /// Find the unique actual cable end attached to a connector.
    pub fn connector_cable(&self, r: ConnectorRef) -> Option<(CableId, End)> {
        self.connector_cables.get(&r).copied()
    }
    /// Replace source-owned groups coherently, retaining exact prior state for history.
    /// # Errors
    /// Pinned ownership, invalid contact membership, unused-state contradictions and dangling references reject atomically.
    pub fn set_device_connectors(
        &mut self,
        device: DeviceId,
        groups: Vec<Connector>,
    ) -> Result<Vec<Connector>, ModelError> {
        self.ensure_editable(crate::reuse::OwnedObject::Device(device))?;
        let old = self
            .device(device)
            .ok_or(ModelError::MissingDevice(device))?;
        let previous = old.connectors().cloned().collect();
        let next = old.clone().with_connectors(groups)?;
        let mut candidate = self.clone();
        candidate.devices.insert(device, next);
        candidate.validate()?;
        *self = candidate;
        Ok(previous)
    }
    /// Install/remove only the view-local cable depiction, preserving electrical state.
    /// # Errors
    /// Foreign views, endpoints or groups reject without mutation.
    pub fn set_symbol_cable_link(
        &mut self,
        view: ViewId,
        cable: CableId,
        link: Option<SymbolCableLink>,
    ) -> Result<Option<SymbolCableLink>, ModelError> {
        if let Some(value) = &link {
            if value.view != view || value.cable != cable {
                return Err(ConnectorError(
                    "Cable depiction does not match its captured target".into(),
                )
                .into());
            }
            self.check_symbol_cable_link(value)?;
        }
        if link.is_none()
            && self.global_labels.values().any(|l| {
                l.view == view
                    && matches!(l.attachment, crate::NetAttachment::Cable(c,_) | crate::NetAttachment::Core(c, _, _) if c == cable)
            })
        {
            return Err(ModelError::NetAttachment(
                "Remove or reposition the attached global labels first",
            ));
        }
        let old = self.symbol_cables.remove(&(view, cable));
        if let Some(value) = link {
            self.symbol_cables.insert((view, cable), value);
        }
        Ok(old)
    }
    /// Actual source-space endpoints; layout follows connector symbols without altering topology.
    /// # Errors
    /// Missing/invalid endpoint representations reject.
    pub fn symbol_cable_points(
        &self,
        value: &SymbolCableLink,
    ) -> Result<Vec<DrawingPoint>, ModelError> {
        self.check_symbol_cable_link(value)?;
        if !value.points.is_empty() {
            return Ok(value.points.clone());
        }
        Ok(vec![
            self.cable_attachment_position(value.a).expect("validated"),
            self.cable_attachment_position(value.b).expect("validated"),
        ])
    }
    pub(super) fn check_symbol_cable_link(
        &self,
        value: &SymbolCableLink,
    ) -> Result<(), ModelError> {
        let error = || {
            ConnectorError("Place the cable between representations of its actual two connectors in the same view".into())
        };
        self.drawing
            .check_appearance(&value.appearance, DrawingRole::Stroke)?;
        if !value.points.is_empty() {
            if value.points.len() > 4096 {
                return Err(
                    ConnectorError("A cable path supports at most 4096 vertices".into()).into(),
                );
            }
            ConnectionPath {
                points: value.points.clone(),
                mode: value.authored_mode(),
                attached: [true; 2],
            }
            .validate_geometry()
            .map_err(|e| ConnectorError(e.to_string()))?;
            for (index, id) in [(0, value.a), (value.points.len() - 1, value.b)] {
                if self
                    .cable_attachment_position(id)
                    .is_none_or(|point| point != value.points[index])
                {
                    return Err(ConnectorError(
                        "Cable path endpoints must stay on their connector symbols".into(),
                    )
                    .into());
                }
            }
        }
        let cable = self.cable(value.cable).ok_or_else(error)?;
        let ends =
            [value.a, value.b].map(|id| self.cable_attachment_position(id).ok_or_else(error));
        if value.label_offset != DrawingPoint::default() {
            crate::object_label::cable_anchor([ends[0].clone()?, ends[1].clone()?])?
                .translated(value.label_offset)?;
        }
        for (end, id) in [(End::A, value.a), (End::B, value.b)] {
            let symbol = self
                .symbol_representation(id)
                .filter(|s| s.view == value.view)
                .ok_or_else(error)?;
            if value.overview {
                if symbol.pins.len() != 1 || value.a == value.b {
                    return Err(error().into());
                }
                continue;
            }
            let group = symbol
                .connector
                .map(|connector| ConnectorRef {
                    device: symbol.device,
                    connector,
                })
                .ok_or_else(error)?;
            if cable.connector(end) != Some(group)
                || self
                    .symbol_revision(symbol.symbol)
                    .is_none_or(|b| b.connector_contacts().is_none())
            {
                return Err(error().into());
            }
        }
        Ok(())
    }
    pub(super) fn check_connector_terminal(&self, terminal: TerminalId) -> Result<(), ModelError> {
        if let Some(owner) = self.terminal_owner(terminal).and_then(|d| self.device(d))
            && let Some(id) = owner.terminal_connector(terminal)
            && owner
                .connector(id)
                .is_some_and(|c| c.unused.contains(&terminal))
        {
            return Err(ConnectorError("This connector contact is marked unused; clear that declaration before connecting it".into()).into());
        }
        Ok(())
    }
    pub(super) fn validate_connectors(&self) -> Result<(), ModelError> {
        let mut unused = std::collections::BTreeSet::new();
        for device in self.devices() {
            let groups: Vec<_> = device.connectors().cloned().collect();
            if device.clone().with_connectors(groups)? != *device {
                return Err(
                    ConnectorError("Connector membership index is inconsistent".into()).into(),
                );
            }
            for group in device.connectors() {
                if let Some(part) = group.part
                    && self.manufacturer_part(part).is_none()
                {
                    return Err(ConnectorError(
                        "The connector's exact MFP revision must be bundled in the project".into(),
                    )
                    .into());
                }
                unused.extend(group.unused.iter().copied());
            }
        }
        if self
            .terminal_bridges()
            .any(|b| b.terminals().any(|t| unused.contains(&t)))
            || self.cables().any(|c| {
                c.structure()
                    .bonds()
                    .any(|b| unused.contains(&b.terminal()))
            })
        {
            return Err(ConnectorError(
                "An unused contact cannot have an installed external bridge or screen bond".into(),
            )
            .into());
        }
        let mut attached = BTreeMap::new();
        for cable in self.cables() {
            for end in [End::A, End::B] {
                if let Some(r) = cable.connector(end)
                    && attached.insert(r, (cable.id(), end)).is_some()
                {
                    return Err(ConnectorError(
                        "A connector can have only one attached cable end".into(),
                    )
                    .into());
                }
            }
        }
        if attached != self.connector_cables {
            return Err(ConnectorError("Cable connector index is inconsistent".into()).into());
        }
        for link in self.symbol_cable_links() {
            self.check_symbol_cable_link(link)?;
        }
        Ok(())
    }
}
