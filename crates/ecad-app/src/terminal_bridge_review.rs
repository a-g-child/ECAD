//! Closed installed-bridge edits, independent of selection, wires and drawing geometry.
use crate::{Command, Revision, Session};
use ecad_domain::*;
/// Explicit insert/replace/remove intent, avoiding accidental upserts on identity collisions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TerminalBridgeEdit {
    /// Install a fresh occurrence identity.
    Insert(TerminalBridge),
    /// Replace one existing editable occurrence.
    Replace(TerminalBridge),
    /// Uninstall one existing editable occurrence.
    Remove(TerminalBridgeId),
}
/// Original revision and exact before/after values retained for one reviewed transaction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalBridgePreview {
    revision: Revision,
    before: Option<TerminalBridge>,
    after: Option<TerminalBridge>,
    commands: Vec<Command>,
}
impl TerminalBridgePreview {
    /// Original session revision, including epoch.
    pub fn revision(&self) -> Revision {
        self.revision
    }
    /// Previously installed body, absent for insertion.
    pub fn before(&self) -> Option<&TerminalBridge> {
        self.before.as_ref()
    }
    /// Proposed installed body, absent for removal.
    pub fn after(&self) -> Option<&TerminalBridge> {
        self.after.as_ref()
    }
    pub(crate) fn commands(&self) -> Vec<Command> {
        self.commands.clone()
    }
}
/// Validate a complete installed connection edit while preserving the live session.
/// # Errors
/// Rejects missing/colliding IDs, pinned structure, foreign scope and hidden pinned
/// terminals. No operation creates conductors, remaps endpoints or changes routes.
pub fn preview_terminal_bridge(
    session: &Session,
    edit: TerminalBridgeEdit,
) -> Result<TerminalBridgePreview, ModelError> {
    let id = match &edit {
        TerminalBridgeEdit::Insert(b) | TerminalBridgeEdit::Replace(b) => b.id(),
        TerminalBridgeEdit::Remove(id) => *id,
    };
    let before = session.project().terminal_bridge(id).cloned();
    let command = match edit {
        TerminalBridgeEdit::Insert(b) => Command::InsertTerminalBridge(b),
        TerminalBridgeEdit::Replace(b) => Command::ReplaceTerminalBridge(b),
        TerminalBridgeEdit::Remove(id) => Command::RemoveTerminalBridge(id),
    };
    let mut candidate = session.project().clone();
    let changed = command.apply(&mut candidate)?.is_some();
    candidate.validate()?;
    Ok(TerminalBridgePreview {
        revision: session.revision(),
        before,
        after: candidate.terminal_bridge(id).cloned(),
        commands: if changed { vec![command] } else { vec![] },
    })
}
