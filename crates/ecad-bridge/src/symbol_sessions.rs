//! Retained definition sessions: changing editor focus never replaces another draft/history.
use crate::{
    dto::BridgeError,
    symbol_workspace::{SymbolSession, SymbolTabRow, SymbolWorkspace},
};
use ecad_domain::SymbolRef;
impl SymbolWorkspace {
    pub fn sessions(&self) -> impl Iterator<Item = &SymbolSession> {
        std::iter::once(&self.current)
            .chain(self.retained.values())
            .filter(|s| s.draft.is_some())
    }
    pub fn has_drafts(&self) -> bool {
        self.sessions().next().is_some()
    }
    pub fn dirty(&self) -> bool {
        self.sessions().any(|s| s.dirty() || s.gesture)
    }
    pub fn lifecycle_key(&self) -> String {
        format!(
            "{:?}",
            self.sessions()
                .map(|s| (
                    s.draft.as_ref().map(|d| d.revision()),
                    s.pending,
                    s.gesture,
                    s.library_origin,
                    s.library_saved,
                    s.published
                ))
                .collect::<Vec<_>>()
        )
    }
    pub fn find_revision(&self, reference: SymbolRef) -> Option<String> {
        self.sessions()
            .find(|s| s.base == Some(reference))
            .and_then(SymbolSession::session)
    }
    fn park_current(&mut self) {
        let mut previous = std::mem::take(&mut self.current);
        previous.preview = None;
        if let Some(key) = previous.session() {
            self.retained.insert(key, previous);
        }
    }
    pub fn install(&mut self, session: SymbolSession) {
        self.park_current();
        self.current = session;
        self.active = true;
    }
    pub fn contains(&self, session: &str) -> bool {
        self.current.session().as_deref() == Some(session) || self.retained.contains_key(session)
    }
    /// Resolve the target before parking current state, so invalid activation is read-only.
    pub fn activate(&mut self, session: &str) -> Result<(), BridgeError> {
        if self.current.session().as_deref() == Some(session) {
            self.active = true;
            return Ok(());
        }
        let target = self
            .retained
            .remove(session)
            .ok_or_else(|| BridgeError::new("stale", "The symbol editor is no longer open"))?;
        self.install(target);
        Ok(())
    }
    pub fn close_current(&mut self) {
        self.current = SymbolSession::default();
        self.active = false;
    }
    pub fn tabs(&self) -> Vec<SymbolTabRow> {
        let mut rows = self
            .sessions()
            .map(|s| SymbolTabRow {
                session: s.session().expect("filtered session"),
                title: {
                    let name = s.draft.as_ref().expect("filtered session").body().name();
                    if name.trim().is_empty() {
                        "Untitled symbol".into()
                    } else {
                        name.into()
                    }
                },
                dirty: s.dirty(),
                save_to: if s.library_origin {
                    "library"
                } else {
                    "project"
                },
            })
            .collect::<Vec<_>>();
        rows.sort_by_key(|r| r.session.parse::<u64>().unwrap_or(0));
        rows
    }
}
