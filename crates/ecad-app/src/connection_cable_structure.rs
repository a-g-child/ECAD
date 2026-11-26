//! Immutable physical construction observations scoped by real cable occurrence identity.
use ecad_domain::*;
/// A cable's captured construction groups; no extra wires or purchased parts are implied.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConnectionCableStructure {
    /// Pair identities and their two distinct actual cores.
    pub pairs: Vec<ConnectionPair>,
    /// Explicit screen coverage, including screens with no bonds.
    pub shields: Vec<ConnectionShield>,
    /// Explicit screen-port bonds to actual terminals.
    pub bonds: Vec<ConnectionScreenBond>,
}
/// A pair's complete identity includes its owning report cable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionPair {
    /// Cable-local identity.
    pub id: PairId,
    /// Unordered cores in canonical identity order.
    pub cores: [ConductorId; 2],
}
/// A continuous screen's complete identity includes its owning report cable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionShield {
    /// Cable-local identity; ports are (cable, screen, A/B).
    pub id: ShieldId,
    /// Explicit real-core coverage; it never creates a conductive edge.
    pub cores: Vec<ConductorId>,
}
/// A bond's complete identity includes its owning report cable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionScreenBond {
    /// Cable-local bond identity.
    pub id: ScreenBondId,
    /// Screen identity within the owning cable.
    pub shield: ShieldId,
    /// Cable-corresponding screen end.
    pub end: End,
    /// Real attached terminal.
    pub terminal: TerminalId,
}
impl From<&CableStructure> for ConnectionCableStructure {
    fn from(s: &CableStructure) -> Self {
        Self {
            pairs: s
                .pairs()
                .map(|p| ConnectionPair {
                    id: p.id(),
                    cores: p.cores(),
                })
                .collect(),
            shields: s
                .shields()
                .map(|p| ConnectionShield {
                    id: p.id(),
                    cores: p.cores().collect(),
                })
                .collect(),
            bonds: s
                .bonds()
                .map(|b| ConnectionScreenBond {
                    id: b.id(),
                    shield: b.shield(),
                    end: b.end(),
                    terminal: b.terminal(),
                })
                .collect(),
        }
    }
}
