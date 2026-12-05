//! Closed view-local cable path edits using the same geometry rules as individual wire routes.
use crate::{Command, Document, EditError, Revision, Session, VersionedProjectStore};
use ecad_domain::*;
/// A geometry-only cable edit captured at its original session revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CablePathPreview {
    revision: Revision,
    link: SymbolCableLink,
}
impl CablePathPreview {
    /// Original revision; no implicit rebasing during commit.
    pub fn revision(&self) -> Revision {
        self.revision
    }
    /// Exact proposed depiction, preserving physical cable and A/B connector identities.
    pub fn link(&self) -> &SymbolCableLink {
        &self.link
    }
    pub(crate) fn commands(self) -> Vec<Command> {
        vec![Command::SymbolCableLink {
            view: self.link.view,
            cable: self.link.cable,
            link: Some(self.link),
        }]
    }
    /// Commit only the retained path through normal document history.
    /// # Errors
    /// Stale sessions or validation errors reject without an edit.
    pub fn commit<S: VersionedProjectStore>(self, d: &mut Document<S>) -> Result<bool, EditError> {
        d.execute_batch(self.revision, self.commands())
    }
}
/// Move a cable span/bend or collapse a section without changing its core map.
/// # Errors
/// Rejects unavailable view depictions, fixed endpoint moves and invalid geometry.
pub fn preview_cable_path_edit(
    session: &Session,
    view: ViewId,
    cable: CableId,
    edit: RouteEdit,
) -> Result<CablePathPreview, ModelError> {
    let p = session.project();
    let original = p.cable_path(view, cable)?;
    let next = original
        .edited(&edit)
        .map_err(|e| ConnectorError(e.to_string()))?;
    let mut link = p
        .symbol_cable_link(view, cable)
        .expect("validated depiction")
        .clone();
    // A legacy derived line becomes an explicit authored path when the edit is applied.
    // Equal-valued edits of an already authored path remain normal command no-ops.
    link.points = next.points;
    let mut candidate = p.clone();
    candidate.set_symbol_cable_link(view, cable, Some(link.clone()))?;
    candidate.validate()?;
    Ok(CablePathPreview {
        revision: session.revision(),
        link,
    })
}
