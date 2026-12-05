//! Immutable declared manufacturer data; identities, electrical capabilities and schematic geometry are distinct.
use crate::*;
use std::collections::BTreeSet;
/// Exact project-bundled part lineage/revision, independent of order-code text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ManufacturerPartRef {
    /// Part lineage.
    pub definition: ManufacturerPartId,
    /// Immutable declared body revision.
    pub revision: ManufacturerPartRevisionId,
}
/// Supported orderable-item classes in the first part-selection slice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PartKind {
    /// General electrical equipment.
    Device,
    /// Connector equipment; geometry remains independently pinned.
    Connector,
}
/// Explicit electrical function, never inferred from numbering or geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TerminalRole {
    /// Unpolarized passive function.
    Passive,
    /// Signal connection.
    Signal,
    /// Positive supply connection.
    Supply,
    /// Supply return.
    Return,
    /// Protective earth.
    ProtectiveEarth,
    /// Screening connection.
    Shield,
}
/// Declared contact gender, without a viewing-direction transform.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartContactGender {
    /// Pin contact.
    Pin,
    /// Socket contact.
    Socket,
    /// Explicit genderless interface.
    Genderless,
}
/// Exact declared connector interface; this is not a mating-pair or standards certification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectorInterface {
    /// Declared interface family, including relevant size/series.
    pub family: String,
    /// Declared coding/keying.
    pub keying: String,
    /// Contact gender of this item.
    pub gender: PartContactGender,
}
/// One immutable part-local terminal capability.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartTerminal {
    /// Part-local identity; not a project terminal or connector drawing contact.
    pub id: PartTerminalId,
    /// Manufacturer terminal designation, independent of mapping.
    pub designation: String,
    /// Explicit declared supported functions; at least one is required.
    pub roles: BTreeSet<TerminalRole>,
    /// Declared positive voltage limit in integer millivolts; None is unknown.
    pub max_voltage_mv: Option<u64>,
    /// Declared positive current limit in integer milliamperes; None is unknown.
    pub max_current_ma: Option<u64>,
}
/// Editable candidate frozen by validation before project bundling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManufacturerPartContent {
    /// Exact immutable reference.
    pub reference: ManufacturerPartRef,
    /// Manufacturer name, not a lookup key.
    pub manufacturer: String,
    /// Orderable code, retaining leading zeroes and case.
    pub order_code: String,
    /// Optional human description.
    pub description: String,
    /// Required provenance/declaration source; no verification is inferred.
    pub source: String,
    /// Explicit item classification.
    pub kind: PartKind,
    /// Optional connector interface declaration.
    pub interface: Option<ConnectorInterface>,
    /// All physical part terminals, including deliberately unmapped spares.
    pub terminals: Vec<PartTerminal>,
}
/// Validated immutable declared data, bundled offline in a project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManufacturerPart {
    content: ManufacturerPartContent,
}
impl ManufacturerPart {
    /// Freeze declared data in stable local-terminal order.
    /// # Errors
    /// Blank/oversized metadata, duplicate local identity/designation, empty functions,
    /// zero capacity or inconsistent connector metadata reject.
    pub fn new(mut c: ManufacturerPartContent) -> Result<Self, ModelError> {
        for (label, value) in [
            ("Manufacturer", &c.manufacturer),
            ("Order code", &c.order_code),
            ("Declaration source", &c.source),
        ] {
            named_part_text(label, value)?;
        }
        if c.description.chars().count() > 4000 || c.terminals.len() > 256 {
            return Err(PartError::Invalid(
                "Part description or terminal count exceeds its bound".into(),
            )
            .into());
        }
        if c.kind == PartKind::Device && c.interface.is_some() {
            return Err(PartError::Invalid(
                "Connector interface data requires connector classification".into(),
            )
            .into());
        }
        if let Some(i) = &c.interface {
            named_part_text("Part interface family", &i.family)?;
            named_part_text("Part interface keying", &i.keying)?;
        }
        let mut ids = BTreeSet::new();
        let mut names = BTreeSet::new();
        for t in &c.terminals {
            named_part_text("Part contact identifier", &t.designation)?;
            if !ids.insert(t.id)
                || !names.insert(t.designation.trim().to_owned())
                || t.roles.is_empty()
                || t.max_voltage_mv == Some(0)
                || t.max_current_ma == Some(0)
            {
                return Err(PartError::Invalid("Part terminals need unique identities/designations, explicit roles and positive declared capacities".into()).into());
            }
        }
        c.terminals.sort_by_key(|t| t.id);
        Ok(Self { content: c })
    }
    /// Exact immutable declared body.
    pub fn content(&self) -> &ManufacturerPartContent {
        &self.content
    }
    /// Exact lineage and revision.
    pub fn reference(&self) -> ManufacturerPartRef {
        self.content.reference
    }
}
pub(crate) fn check_part_text(v: &str) -> Result<(), ModelError> {
    if v.trim().is_empty() || v.chars().count() > 2000 || v.chars().any(char::is_control) {
        return Err(
            PartError::Invalid("Part text needs 1–2000 printable characters".into()).into(),
        );
    }
    Ok(())
}

fn named_part_text(label: &str, value: &str) -> Result<(), ModelError> {
    check_part_text(value).map_err(|_| {
        PartError::Invalid(format!(
            "{label} is required and must contain 1–2000 printable characters"
        ))
        .into()
    })
}
