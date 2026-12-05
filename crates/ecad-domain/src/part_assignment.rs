//! Explicit project occurrence requirements and terminal maps; missing declarations stay unverified.
use crate::*;
use std::collections::BTreeMap;
/// Generic design intent on an existing real terminal.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TerminalRequirement {
    /// Required function; None is not a wildcard compatibility claim.
    pub role: Option<TerminalRole>,
    /// Required voltage capability in millivolts; zero explicitly declares no voltage demand.
    pub voltage_mv: Option<u64>,
    /// Required current capability in milliamperes; zero explicitly declares no current demand.
    pub current_ma: Option<u64>,
}
/// Generic-first occurrence requirements, independent of the selected orderable item.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DevicePartRequirements {
    /// Explicit desired item class, or unknown.
    pub kind: Option<PartKind>,
    /// Explicit desired interface, or unknown.
    pub interface: Option<ConnectorInterface>,
    /// Real-terminal keyed requirements; omitted terminals remain unverified.
    pub terminals: BTreeMap<TerminalId, TerminalRequirement>,
}
/// Complete deliberate assignment; no project terminal is created or renamed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartAssignment {
    /// Selection without a checked physical-contact correspondence; never a declaration of spare contacts.
    pub selection_only: bool,
    /// Exact bundled part body.
    pub part: ManufacturerPartRef,
    /// Every part-local terminal maps to one real device terminal or an explicit spare.
    pub terminals: BTreeMap<PartTerminalId, Option<TerminalId>>,
    /// Explicitly permit incomplete declarations; this never permits incompatibility.
    pub allow_unverified: bool,
}
/// Exact localized occurrence state for commands and undo.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DevicePartState {
    /// Independent generic requirements.
    pub requirements: DevicePartRequirements,
    /// Optional current selection; removing it keeps requirements intact.
    pub assignment: Option<PartAssignment>,
}
/// Deterministic compatibility finding category.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartFindingCode {
    /// The part has no checked contact declaration; catalogue references do not establish capabilities.
    ContactsUnknown,
    /// An MFP was selected without defining its detailed physical contact map.
    MappingUnknown,
    /// Generic class is unknown.
    KindUnknown,
    /// Explicit classes differ.
    KindMismatch,
    /// Connector interface is absent on either side.
    InterfaceUnknown,
    /// Explicit interface declarations differ.
    InterfaceMismatch,
    /// Generic role is unknown.
    RoleUnknown,
    /// Part terminal does not support the declared role.
    RoleMismatch,
    /// Required voltage is unspecified.
    VoltageRequirementUnknown,
    /// Part voltage limit is absent.
    VoltageCapacityUnknown,
    /// Voltage demand exceeds the declared limit.
    VoltageExceeded,
    /// Required current is unspecified.
    CurrentRequirementUnknown,
    /// Part current limit is absent.
    CurrentCapacityUnknown,
    /// Current demand exceeds the declared limit.
    CurrentExceeded,
}
/// One finding, retaining typed real and part-local identities rather than text matches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartFinding {
    /// Stable diagnostic code.
    pub code: PartFindingCode,
    /// Real device terminal, absent for item-level findings.
    pub terminal: Option<TerminalId>,
    /// Exact part-local terminal, absent for item-level findings.
    pub part_terminal: Option<PartTerminalId>,
    /// True for a hard incompatibility; false means unverified information.
    pub incompatible: bool,
}
/// Part data, mapping, ownership or compatibility failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PartError {
    /// Invalid metadata, references or total mapping.
    Invalid(String),
    /// Exact source is missing.
    Missing(ManufacturerPartRef),
    /// An immutable reference has a different body.
    Conflict(ManufacturerPartRef),
    /// A bundled body remains selected.
    InUse(ManufacturerPartRef),
    /// Declared data conflicts; never overrideable by accepting unknowns.
    Incompatible(Vec<PartFinding>),
    /// Unknowns require explicit acceptance and remain visible in reports.
    Unverified(Vec<PartFinding>),
}
impl std::fmt::Display for PartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(v) => f.write_str(v),
            Self::Missing(r) => write!(f, "Manufacturer part {r:?} is missing"),
            Self::Conflict(r) => write!(
                f,
                "Manufacturer part {r:?} is immutable; create a new revision"
            ),
            Self::InUse(r) => write!(f, "Manufacturer part {r:?} remains selected"),
            Self::Incompatible(v) => write!(f, "Declared part data is incompatible: {v:?}"),
            Self::Unverified(v) => write!(
                f,
                "Part compatibility is unverified and needs explicit acceptance: {v:?}"
            ),
        }
    }
}
impl std::error::Error for PartError {}
