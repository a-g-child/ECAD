//! Installed conductive terminal groups, separate from physical wires and drawing hops.
use crate::{ModelError, SubsystemId, TerminalBridgeId, TerminalId};
use std::{collections::BTreeSet, error::Error, fmt};
/// An identified installed bridge over real terminals in one immediate scope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalBridge {
    id: TerminalBridgeId,
    subsystem: Option<SubsystemId>,
    terminals: BTreeSet<TerminalId>,
}
impl TerminalBridge {
    /// Construct an explicit continuous connection, with no implied wire or rating.
    /// # Errors
    /// Rejects duplicate terminals and groups smaller than two. Project insertion
    /// validates real membership, common scope and pinned terminal exposure.
    pub fn new(
        id: TerminalBridgeId,
        subsystem: Option<SubsystemId>,
        terminals: impl IntoIterator<Item = TerminalId>,
    ) -> Result<Self, ModelError> {
        let mut members = BTreeSet::new();
        for terminal in terminals {
            if !members.insert(terminal) {
                return Err(TerminalBridgeError::DuplicateMember(terminal).into());
            }
        }
        if members.len() < 2 {
            return Err(TerminalBridgeError::TooSmall.into());
        }
        Ok(Self {
            id,
            subsystem,
            terminals: members,
        })
    }
    /// Stable project occurrence identity, independent of terminal labels.
    pub fn id(&self) -> TerminalBridgeId {
        self.id
    }
    /// Common immediate owner of the terminal devices; None means project root.
    pub fn subsystem(&self) -> Option<SubsystemId> {
        self.subsystem
    }
    /// Declared real terminals in canonical identity order.
    pub fn terminals(&self) -> impl ExactSizeIterator<Item = TerminalId> + '_ {
        self.terminals.iter().copied()
    }
}
/// Invalid installed bridge references or membership, without partial mutation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TerminalBridgeError {
    /// At least two distinct real terminals are required.
    TooSmall,
    /// An input terminal appeared more than once.
    DuplicateMember(TerminalId),
    /// This bridge identity already exists.
    Duplicate(TerminalBridgeId),
    /// The addressed bridge is missing.
    Missing(TerminalBridgeId),
    /// A terminal's device is outside the bridge's immediate scope.
    Scope(TerminalBridgeId, TerminalId),
}
impl fmt::Display for TerminalBridgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooSmall => {
                f.write_str("A terminal bridge requires at least two distinct terminals")
            }
            Self::DuplicateMember(t) => write!(f, "Terminal {t} was listed twice"),
            Self::Duplicate(id) => write!(f, "Terminal bridge {id} already exists"),
            Self::Missing(id) => write!(f, "Terminal bridge {id} does not exist"),
            Self::Scope(id, t) => write!(
                f,
                "Terminal {t} is outside terminal bridge {id}'s immediate scope"
            ),
        }
    }
}
impl Error for TerminalBridgeError {}
