//! Revision-bound symbol update proposals import exact bodies without changing electrical topology.
use crate::*;
use ecad_domain::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
/// Complete explicit pin mapping for each selected drawing occurrence.
pub type SymbolAdoptionMappings =
    BTreeMap<SymbolRepresentationId, BTreeMap<SymbolPinId, TerminalId>>;
/// Validate one-view selection of complete occurrences from one definition.
/// # Errors
/// Rejects empty/mixed selections, absent objects and different definition lineages.
pub fn symbol_adoption_selection(
    project: &Project,
    selection: &BTreeSet<ObjectRef>,
) -> Result<(ViewId, BTreeSet<SymbolRepresentationId>), ModelError> {
    let mut view = None;
    let mut definition = None;
    let mut ids = BTreeSet::new();
    for item in selection {
        let ObjectRef::Symbol(id) = item else {
            return Err(SymbolError::LayoutMismatch.into());
        };
        let r = project
            .symbol_representation(*id)
            .ok_or(SymbolError::MissingRepresentation(*id))?;
        if view.is_some_and(|v| v != r.view) || definition.is_some_and(|d| d != r.symbol.definition)
        {
            return Err(SymbolError::RevisionLineage.into());
        }
        view = Some(r.view);
        definition = Some(r.symbol.definition);
        ids.insert(*id);
    }
    Ok((view.ok_or(SymbolError::LayoutMismatch)?, ids))
}
/// Closed candidate at a captured project revision; never serialized or rebuilt on commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolAdoptionPreview {
    revision: Revision,
    view: ViewId,
    selection: BTreeSet<ObjectRef>,
    commands: Vec<Command>,
    candidate: Project,
    routes: BTreeSet<RouteId>,
}
impl SymbolAdoptionPreview {
    /// Captured project revision required for commit.
    pub fn revision(&self) -> Revision {
        self.revision
    }
    /// Single source drawing view.
    pub fn view(&self) -> ViewId {
        self.view
    }
    /// Exact original selected occurrences.
    pub fn selection(&self) -> &BTreeSet<ObjectRef> {
        &self.selection
    }
    /// Read-only candidate for scene/review projection.
    pub fn candidate(&self) -> &Project {
        &self.candidate
    }
    /// Routes whose exact geometry changes.
    pub fn routes(&self) -> &BTreeSet<RouteId> {
        &self.routes
    }
    pub(crate) fn commands(&self) -> Vec<Command> {
        self.commands.clone()
    }
}
/// Prepare one coherent body-import and occurrence-update transaction.
/// Surviving pins default to their existing mappings in the host; every supplied map is revalidated.
/// # Errors
/// Rejects incomplete or foreign maps, changed lineages and invalid/overflowing routing.
pub fn preview_symbol_adoption(
    session: &Session,
    selection: BTreeSet<ObjectRef>,
    body: Arc<SymbolRevision>,
    mappings: SymbolAdoptionMappings,
) -> Result<SymbolAdoptionPreview, ModelError> {
    let (view, ids) = symbol_adoption_selection(session.project(), &selection)?;
    if mappings.keys().copied().collect::<BTreeSet<_>>() != ids {
        return Err(SymbolError::LayoutMismatch.into());
    }
    let old = session.project().symbol_layout(ids.iter().copied())?;
    let commands: Vec<Command> = vec![
        SymbolCommand::InsertRevision(body.clone()).into(),
        SymbolCommand::Adopt {
            target: body.reference(),
            mappings,
        }
        .into(),
    ];
    let mut candidate = session.project().clone();
    for command in &commands {
        command.apply(&mut candidate)?;
    }
    candidate.validate()?;
    let routes = old
        .routes
        .routes
        .iter()
        .filter(|r| candidate.drawing().route(r.id) != Some(*r))
        .map(|r| r.id)
        .collect();
    Ok(SymbolAdoptionPreview {
        revision: session.revision(),
        view,
        selection,
        commands,
        candidate,
        routes,
    })
}
