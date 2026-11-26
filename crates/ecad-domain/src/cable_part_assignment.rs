//! Independent cable-core requirements, complete bijections and declared compatibility observations.
use crate::*;
use std::collections::BTreeMap;
/// Electrical requirements on a real conductor. Area remains on its physical attributes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CoreRequirement {
    /// Required electrical role; absent is unknown.
    pub role: Option<TerminalRole>,
    /// Required voltage in exact millivolts; explicit zero demand is allowed.
    pub voltage_mv: Option<u64>,
    /// Required current in exact milliamperes; explicit zero demand is allowed.
    pub current_ma: Option<u64>,
}
/// Complete explicit selection; spare physical cores must map to actual project conductors too.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CablePartAssignment {
    /// Exact project-bundled cable declaration.
    pub part: ManufacturerPartRef,
    /// Every physical part core maps bijectively to every real member of the cable.
    pub cores: BTreeMap<PartCoreId, ConductorId>,
    /// Explicit permission for missing declarations, retaining all findings.
    pub allow_unverified: bool,
}
/// Localized exact cable requirements/selection for commands and undo.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CablePartState {
    /// Independent real-core keyed electrical requirements; omissions remain unknown.
    pub requirements: BTreeMap<ConductorId, CoreRequirement>,
    /// Optional part selection; unassignment can retain requirements.
    pub assignment: Option<CablePartAssignment>,
}
/// Modeled cable declaration mismatch or unknown; no sizing or derating inference occurs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CablePartFindingCode {
    /// Required role absent.
    RoleUnknown,
    /// Declared role unsupported.
    RoleMismatch,
    /// Required voltage absent.
    VoltageRequirementUnknown,
    /// Declared voltage absent.
    VoltageCapacityUnknown,
    /// Required voltage too high.
    VoltageExceeded,
    /// Required current absent.
    CurrentRequirementUnknown,
    /// Declared current absent.
    CurrentCapacityUnknown,
    /// Required current too high.
    CurrentExceeded,
    /// Real conductor area unspecified.
    AreaRequirementUnknown,
    /// Part nominal area unspecified.
    AreaDeclarationUnknown,
    /// Exact physical areas differ.
    AreaMismatch,
    /// Part construction unspecified.
    ConstructionUnknown,
    /// Complete mapped pair groups differ.
    PairMismatch,
    /// Continuous-screen coverage or layer multiplicity differs.
    ScreenMismatch,
}
/// Typed cable finding retaining both namespaces, or no core for construction findings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CablePartFinding {
    /// Stable diagnostic category.
    pub code: CablePartFindingCode,
    /// Exact real cable core.
    pub conductor: Option<ConductorId>,
    /// Exact part-local core.
    pub part_core: Option<PartCoreId>,
    /// Hard incompatibility cannot be acknowledged away.
    pub incompatible: bool,
}
/// Inspectable declared compatibility failure; structural errors use the common part error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CablePartError {
    /// Hard mismatches; acknowledgement never bypasses them.
    Incompatible(Vec<CablePartFinding>),
    /// Unknown declarations require explicit acceptance and stay unverified in reports.
    Unverified(Vec<CablePartFinding>),
}
impl std::fmt::Display for CablePartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Incompatible(v) => write!(f, "Cable part declarations are incompatible: {v:?}"),
            Self::Unverified(v) => write!(
                f,
                "Cable part declarations require explicit acceptance of unknowns: {v:?}"
            ),
        }
    }
}
impl std::error::Error for CablePartError {}
