//! Independent symbol-definition drafts with validated commands and exact local history.
use crate::Revision;
use ecad_domain::*;
/// One coherent edit to definition-local geometry; placed electrical objects are never supplied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SymbolDraftCommand {
    /// Switch normal symbol content between detailed contacts and a collapsed cable attachment.
    ConnectorContacts(Option<u16>),
    /// Add a fresh definition-local pin; publication requires a unique nonblank label.
    AddPin(SymbolPin),
    /// Duplicate an exact path by a checked micrometre offset.
    DuplicatePath(usize, SymbolArtworkId, DrawingPoint),
    /// Duplicate a pin under a fresh local identity and explicit label, retaining its source.
    DuplicatePin(SymbolPinId, SymbolPinId, String, DrawingPoint),
    /// Insert one newly identified artwork object.
    InsertArtwork(SymbolArtwork),
    /// Replace geometry/content while retaining identity.
    Artwork(SymbolArtwork),
    /// Remove exact artwork identity.
    RemoveArtwork(SymbolArtworkId),
    /// Set pin-facing/lead intent without moving the terminal point.
    PinPresentation(SymbolPinId, SymbolPinPresentation),
    /// Translate each unique local target exactly once.
    Move(Vec<SymbolElement>, DrawingPoint),
    /// Share exact origin alignment/distribution and orthogonal transform geometry with drawing editors.
    Layout(Vec<SymbolElement>, crate::LayoutOperation),
    /// Apply an explicit shared orthogonal transform; text glyphs remain upright.
    Transform(Vec<SymbolElement>, DrawingTransform),
    /// Remove a complete unique local selection atomically.
    Delete(Vec<SymbolElement>),
    /// Duplicate selected objects with fresh identities and explicit labels.
    Duplicate(Vec<SymbolDuplicate>, DrawingPoint),
    /// Remove one local pin, including the last pin of an unfinished draft.
    RemovePin(SymbolPinId),
    /// Change a retained local pin label without changing identity or mappings.
    PinLabel(SymbolPinId, String),
    /// Apply pending definition fields together, validating the complete candidate.
    Batch(Vec<SymbolDraftCommand>),
    /// Literal reusable display name.
    Name(String),
    /// Move a retained local pin without changing its identity or label.
    Pin(SymbolPinId, DrawingPoint),
    /// Add shared checked line/rectangle geometry.
    Primitive(
        SymbolArtworkId,
        GraphicPrimitive,
        DrawingPoint,
        DrawingPoint,
    ),
    /// Replace one whole graphical path, preserving its position in the body.
    Path(usize, Vec<DrawingPoint>),
    /// Remove one whole path; an unfinished draft may be left empty.
    RemovePath(usize),
}
/// An independent editable-content session. Publication is a separate validated transaction.
pub struct SymbolDraft {
    revision: Revision,
    body: SymbolContent,
    saved: Option<SymbolContent>,
    publication_present: bool,
    undo: Vec<SymbolContent>,
    redo: Vec<SymbolContent>,
}
impl SymbolDraft {
    /// Start an independent clean draft of an exact bundled body.
    pub fn new(body: SymbolRevision) -> Self {
        Self {
            revision: Revision::fresh(),
            saved: Some(body.content().clone()),
            publication_present: true,
            body: body.content().clone(),
            undo: vec![],
            redo: vec![],
        }
    }
    /// Start a new definition whose body has not yet been bundled in the project.
    pub fn new_unsaved(body: SymbolRevision) -> Self {
        let mut draft = Self::new(body);
        draft.saved = None;
        draft
    }
    /// Start a genuinely empty unsaved definition with independent local history.
    pub fn blank(reference: SymbolRef) -> Self {
        Self {
            revision: Revision::fresh(),
            body: SymbolContent::from_artwork(
                reference,
                "New symbol".into(),
                vec![],
                vec![],
                Default::default(),
            )
            .expect("empty content is structurally valid"),
            saved: None,
            publication_present: false,
            undo: vec![],
            redo: vec![],
        }
    }
    /// Whether all immutable-publication requirements are currently satisfied.
    pub fn can_publish(&self) -> bool {
        self.body.issues().is_empty()
    }
    /// Runtime draft epoch and monotonic sequence, independent of published symbol revisions.
    pub fn revision(&self) -> Revision {
        self.revision
    }
    /// Current structurally valid content, which may be unfinished.
    pub fn body(&self) -> &SymbolContent {
        &self.body
    }
    /// Whether content differs from its owning publication, or that publication is absent.
    pub fn is_dirty(&self) -> bool {
        !self.publication_present || self.saved.as_ref() != Some(&self.body)
    }
    /// Whether local Undo can restore an earlier complete body.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    /// Whether local Redo can restore a later complete body.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    /// Validate a command and return its candidate body without editing draft/history.
    /// # Errors
    /// Propagates the same content and geometry failures as execution.
    pub fn preview(&self, command: SymbolDraftCommand) -> Result<SymbolContent, ModelError> {
        crate::symbol_draft_edit::apply(&self.body, command)
    }
    /// Apply a validated definition-local edit, retaining exact prior content.
    /// # Errors
    /// Rejects missing targets, invalid geometry/identities and revision exhaustion atomically.
    pub fn execute(&mut self, command: SymbolDraftCommand) -> Result<bool, ModelError> {
        let next = crate::symbol_draft_edit::apply(&self.body, command)?;
        self.replace(next)
    }
    fn replace(&mut self, next: SymbolContent) -> Result<bool, ModelError> {
        if next == self.body {
            return Ok(false);
        }
        let revision = self
            .revision
            .next()
            .ok_or(SymbolError::DraftRevisionExhausted)?;
        self.undo.push(std::mem::replace(&mut self.body, next));
        self.redo.clear();
        self.revision = revision;
        Ok(true)
    }
    /// Restore exact prior draft geometry without editing any project occurrences.
    /// # Errors
    /// Revision exhaustion preserves content and history.
    pub fn undo(&mut self) -> Result<bool, ModelError> {
        self.history(false)
    }
    /// Restore exact later draft geometry without editing any project occurrences.
    /// # Errors
    /// Revision exhaustion preserves content and history.
    pub fn redo(&mut self) -> Result<bool, ModelError> {
        self.history(true)
    }
    fn history(&mut self, redo: bool) -> Result<bool, ModelError> {
        let (from, to) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        if from.is_empty() {
            return Ok(false);
        }
        let revision = self
            .revision
            .next()
            .ok_or(SymbolError::DraftRevisionExhausted)?;
        to.push(std::mem::replace(
            &mut self.body,
            from.pop().expect("checked history"),
        ));
        self.revision = revision;
        Ok(true)
    }
    /// Build a new immutable revision; existing placements remain pinned to their exact bodies.
    /// # Errors
    /// Propagates body validation without changing the draft or project.
    pub fn publication(&self, reference: SymbolRef) -> Result<SymbolRevision, ModelError> {
        SymbolRevision::from_content(
            SymbolContent::from_artwork(
                reference,
                self.body.name().into(),
                self.body.artwork().to_vec(),
                self.body.pins().cloned().collect(),
                self.body.presentation().clone(),
            )?
            .with_connector_contacts(self.body.connector_contacts())?,
        )
    }
    /// Retain content/history while its last project publication is absent after project Undo.
    pub fn mark_unsaved(&mut self) {
        self.publication_present = false;
    }
    /// Observe a restored immutable publication without changing its checkpoint or local history.
    /// A dirty draft can later Undo back to that checkpoint and become clean again.
    pub fn mark_publication_present(&mut self) {
        self.publication_present = true;
    }
    /// Mark content saved only after the owning project transaction or external library write succeeds.
    pub fn mark_saved(&mut self) {
        self.saved = Some(self.body.clone());
        self.publication_present = true;
    }
}

/// Caller-allocated identities for exact local duplication proposals.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SymbolDuplicate {
    /// Copy a complete artwork object.
    Artwork {
        /// Source local identity.
        source: SymbolArtworkId,
        /// Fresh copy identity.
        copy: SymbolArtworkId,
    },
    /// Copy one pin with explicit unique label.
    Pin {
        /// Source local identity.
        source: SymbolPinId,
        /// Fresh pin identity.
        copy: SymbolPinId,
        /// Unique local label.
        label: String,
    },
}
