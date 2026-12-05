//! Cable-owned construction groups and explicit screen bonds; coverage never conducts.
use crate::{CableId, ConductorId, End, ModelError, PairId, ScreenBondId, ShieldId, TerminalId};
use std::collections::{BTreeMap, BTreeSet};

/// Two unordered distinct cores; full occurrence identity is (CableId, PairId).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CablePair {
    id: PairId,
    cores: [ConductorId; 2],
}
impl CablePair {
    /// Construct an unordered pair. Equal core IDs reject.
    /// # Errors
    /// Returns a structure error if the same core is listed twice.
    pub fn new(id: PairId, mut cores: [ConductorId; 2]) -> Result<Self, ModelError> {
        if cores[0] == cores[1] {
            return Err(CableStructureError::RepeatedCore(cores[0]).into());
        }
        cores.sort();
        Ok(Self { id, cores })
    }
    /// Cable-local stable identity.
    pub fn id(&self) -> PairId {
        self.id
    }
    /// Canonically ordered real cores.
    pub fn cores(&self) -> [ConductorId; 2] {
        self.cores
    }
}
/// One continuous screen covering explicit cores; its two ports have identities
/// (CableId, ShieldId, End), independent of pair membership.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CableShield {
    id: ShieldId,
    cores: BTreeSet<ConductorId>,
}
impl CableShield {
    /// Construct explicit nonempty coverage.
    /// # Errors
    /// Empty coverage and repeated core references reject.
    pub fn new(
        id: ShieldId,
        cores: impl IntoIterator<Item = ConductorId>,
    ) -> Result<Self, ModelError> {
        let mut set = BTreeSet::new();
        for core in cores {
            if !set.insert(core) {
                return Err(CableStructureError::RepeatedCore(core).into());
            }
        }
        if set.is_empty() {
            return Err(CableStructureError::EmptyShield(id).into());
        }
        Ok(Self { id, cores: set })
    }
    /// Cable-local stable screen identity.
    pub fn id(&self) -> ShieldId {
        self.id
    }
    /// Explicit coverage in real core identity order.
    pub fn cores(&self) -> impl ExactSizeIterator<Item = ConductorId> + '_ {
        self.cores.iter().copied()
    }
}
/// An explicit screen-port to real-terminal bond, not an additional conductor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScreenBond {
    id: ScreenBondId,
    shield: ShieldId,
    end: End,
    terminal: TerminalId,
}
impl ScreenBond {
    /// Construct a reference; structure/project insertion validates its targets.
    pub fn new(id: ScreenBondId, shield: ShieldId, end: End, terminal: TerminalId) -> Self {
        Self {
            id,
            shield,
            end,
            terminal,
        }
    }
    /// Cable-local stable bond identity.
    pub fn id(&self) -> ScreenBondId {
        self.id
    }
    /// Screen whose port is bonded.
    pub fn shield(&self) -> ShieldId {
        self.shield
    }
    /// A/B screen port corresponding to the cable overview end.
    pub fn end(&self) -> End {
        self.end
    }
    /// Actual terminal, never a label or graphical anchor.
    pub fn terminal(&self) -> TerminalId {
        self.terminal
    }
}
/// Complete source-owned cable structure, replaced atomically with exact history.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CableStructure {
    pairs: BTreeMap<PairId, CablePair>,
    shields: BTreeMap<ShieldId, CableShield>,
    bonds: BTreeMap<ScreenBondId, ScreenBond>,
}
impl CableStructure {
    /// Validate complete identified groups and bonds without changing a cable.
    /// # Errors
    /// Duplicate identities, multiply paired cores, missing screens and repeated
    /// port/terminal bonds reject. Cable insertion additionally validates real ownership.
    pub fn new(
        pairs: impl IntoIterator<Item = CablePair>,
        shields: impl IntoIterator<Item = CableShield>,
        bonds: impl IntoIterator<Item = ScreenBond>,
    ) -> Result<Self, ModelError> {
        let mut result = Self::default();
        let mut paired = BTreeSet::new();
        for pair in pairs {
            for core in pair.cores() {
                if !paired.insert(core) {
                    return Err(CableStructureError::PairedCore(core).into());
                }
            }
            if result.pairs.insert(pair.id(), pair.clone()).is_some() {
                return Err(CableStructureError::DuplicatePair(pair.id()).into());
            }
        }
        for shield in shields {
            if result.shields.insert(shield.id(), shield.clone()).is_some() {
                return Err(CableStructureError::DuplicateShield(shield.id()).into());
            }
        }
        let mut targets = BTreeSet::new();
        for bond in bonds {
            if !result.shields.contains_key(&bond.shield()) {
                return Err(CableStructureError::MissingShield(bond.shield()).into());
            }
            if !targets.insert((bond.shield(), bond.end(), bond.terminal())) {
                return Err(CableStructureError::DuplicateBondTarget(bond.id()).into());
            }
            if result.bonds.insert(bond.id(), bond.clone()).is_some() {
                return Err(CableStructureError::DuplicateBond(bond.id()).into());
            }
        }
        Ok(result)
    }
    /// Whether this cable has no pair, screen or bond records.
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty() && self.shields.is_empty() && self.bonds.is_empty()
    }
    /// Pairs in cable-local identity order.
    pub fn pairs(&self) -> impl ExactSizeIterator<Item = &CablePair> {
        self.pairs.values()
    }
    /// Screens in cable-local identity order, including unbonded screens.
    pub fn shields(&self) -> impl ExactSizeIterator<Item = &CableShield> {
        self.shields.values()
    }
    /// Explicit bonds in cable-local identity order.
    pub fn bonds(&self) -> impl ExactSizeIterator<Item = &ScreenBond> {
        self.bonds.values()
    }
    pub(crate) fn validate_cores(&self, members: &BTreeSet<ConductorId>) -> Result<(), ModelError> {
        for core in self
            .pairs()
            .flat_map(|p| p.cores())
            .chain(self.shields().flat_map(|s| s.cores()))
        {
            if !members.contains(&core) {
                return Err(CableStructureError::ForeignCore(core).into());
            }
        }
        Ok(())
    }
    /// Rebuild construction with mapped real core and terminal identities.
    /// # Errors
    /// Rejects mappings that collapse distinct cores or create invalid groups.
    pub fn remap(
        &self,
        core: impl Fn(ConductorId) -> ConductorId,
        terminal: impl Fn(TerminalId) -> TerminalId,
    ) -> Result<Self, ModelError> {
        Self::new(
            self.pairs()
                .map(|p| CablePair::new(p.id(), p.cores().map(&core)))
                .collect::<Result<Vec<_>, _>>()?,
            self.shields()
                .map(|s| CableShield::new(s.id(), s.cores().map(&core)))
                .collect::<Result<Vec<_>, _>>()?,
            self.bonds()
                .map(|b| ScreenBond::new(b.id(), b.shield(), b.end(), terminal(b.terminal()))),
        )
    }
}
/// Invalid cable construction or screen termination; failures leave the design intact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CableStructureError {
    /// The same core appears twice in an input group.
    RepeatedCore(ConductorId),
    /// A core belongs to more than one pair.
    PairedCore(ConductorId),
    /// A group references a core outside its cable.
    ForeignCore(ConductorId),
    /// A screen must cover at least one core.
    EmptyShield(ShieldId),
    /// A pair identity was supplied twice.
    DuplicatePair(PairId),
    /// A screen identity was supplied twice.
    DuplicateShield(ShieldId),
    /// A bond identity was supplied twice.
    DuplicateBond(ScreenBondId),
    /// A referenced screen is absent.
    MissingShield(ShieldId),
    /// An existing port/terminal bond was repeated.
    DuplicateBondTarget(ScreenBondId),
    /// A bond terminal does not satisfy the ordered cable endpoint.
    BondEndpoint(CableId, ScreenBondId, TerminalId),
    /// Grouping-only operations must retain structure or require a separate explicit review.
    ReviewRequired,
}
impl std::fmt::Display for CableStructureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::RepeatedCore(id) => write!(f, "Core {id} appears twice"),
            Self::PairedCore(id) => write!(f, "Core {id} already belongs to a pair"),
            Self::ForeignCore(id) => write!(
                f,
                "Core {id} is outside this cable; resolve its pair or screen coverage first"
            ),
            Self::EmptyShield(id) => write!(f, "Screen {id} requires at least one covered core"),
            Self::DuplicatePair(id) => write!(f, "Pair {id} appears twice"),
            Self::DuplicateShield(id) => write!(f, "Screen {id} appears twice"),
            Self::DuplicateBond(id) => write!(f, "Bond {id} appears twice"),
            Self::MissingShield(id) => {
                write!(f, "Screen {id} is missing; resolve its bonds explicitly")
            }
            Self::DuplicateBondTarget(id) => write!(
                f,
                "Bond {id} repeats an existing screen port/terminal connection"
            ),
            Self::BondEndpoint(c, b, t) => write!(
                f,
                "Bond {b} terminal {t} does not match cable {c}'s ordered endpoint"
            ),
            Self::ReviewRequired => f.write_str(
                "Review pairs, screens and bonds explicitly before removing this cable grouping",
            ),
        }
    }
}
impl std::error::Error for CableStructureError {}
