//! Captured conductor numbering with exact integer generation and one final-map command.
use crate::{Command, Revision, Session};
use ecad_domain::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
    num::NonZeroU64,
};

/// Explicit treatment of existing project numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WireNumberingMode {
    /// Number only unnumbered selected conductors; existing values do not consume sequence values.
    FillUnnumbered,
    /// Replace every selected conductor's number, with final-map uniqueness allowing swaps.
    Replace,
}
/// Literal numbering parameters; integers never pass through floating-point conversion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WireNumberingOptions {
    /// Whether existing selected numbers are preserved or replaced.
    pub mode: WireNumberingMode,
    /// Literal prefix, including any intended internal spaces.
    pub prefix: String,
    /// Literal suffix, with no interpolation language.
    pub suffix: String,
    /// First positive sequence value.
    pub start: NonZeroU64,
    /// Positive sequence increment.
    pub step: NonZeroU64,
    /// Minimum digit width, 1–20; larger numbers are never truncated.
    pub min_digits: u8,
}
/// Rejected numbering input; planning leaves data, history and checkpoints untouched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WireNumberingError {
    /// Select one or more real conductors; no route or other-object inference occurs.
    Selection,
    /// Minimum digit width must be between 1 and 20.
    Width,
    /// A subsequent sequence value exceeded u64; numbers are never skipped or wrapped.
    Overflow,
    /// Invalid/missing objects, label bounds or a final project-wide collision.
    Model(ModelError),
}
impl From<ModelError> for WireNumberingError {
    fn from(e: ModelError) -> Self {
        Self::Model(e)
    }
}
impl fmt::Display for WireNumberingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Selection => write!(
                f,
                "Select one or more real conductors in the Electrical explorer"
            ),
            Self::Width => write!(f, "Minimum digits must be between 1 and 20"),
            Self::Overflow => write!(
                f,
                "The numbering sequence exceeds the supported integer range"
            ),
            Self::Model(e) => e.fmt(f),
        }
    }
}
impl Error for WireNumberingError {}

/// One captured row, including preserved or already-matching numbers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WireNumberChange {
    /// Actual physical conductor identity.
    pub conductor: ConductorId,
    /// Exact preceding value, including an unnumbered draft.
    pub before: Option<String>,
    /// Exact proposed or preserved value.
    pub after: String,
    /// True when fill mode preserves an existing number rather than consuming sequence input.
    pub preserved: bool,
}
/// Closed proposal: commit retains these values and original selection/revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WireNumberingPreview {
    revision: Revision,
    selection: BTreeSet<ConductorId>,
    rows: Vec<WireNumberChange>,
    changes: BTreeMap<ConductorId, Option<String>>,
}
impl WireNumberingPreview {
    /// Original runtime session revision, including epoch.
    pub fn revision(&self) -> Revision {
        self.revision
    }
    /// Deduplicated original real conductors, in stable ID order.
    pub fn selection(&self) -> &BTreeSet<ConductorId> {
        &self.selection
    }
    /// Complete old/new review in conductor-ID order.
    pub fn rows(&self) -> &[WireNumberChange] {
        &self.rows
    }
    /// Number of actual changes; zero is a valid no-op preserving redo.
    pub fn changed(&self) -> usize {
        self.changes.len()
    }
    pub(crate) fn commands(&self) -> Vec<Command> {
        if self.changes.is_empty() {
            vec![]
        } else {
            vec![Command::ReplaceWireNumbers(self.changes.clone())]
        }
    }
}

/// Resolve an explicit conductor-only selection without converting routes or expanding cables.
/// # Errors
/// Rejects an empty/mixed selection or a missing real conductor. Duplicate inputs deduplicate.
pub fn numbering_selection(
    project: &Project,
    selection: impl IntoIterator<Item = ObjectRef>,
) -> Result<BTreeSet<ConductorId>, WireNumberingError> {
    let mut ids = BTreeSet::new();
    for target in selection {
        project.require_object(target)?;
        let ObjectRef::Conductor(id) = target else {
            return Err(WireNumberingError::Selection);
        };
        ids.insert(id);
    }
    if ids.is_empty() {
        return Err(WireNumberingError::Selection);
    }
    Ok(ids)
}

/// Generate one closed numbering map against the entire current project.
/// Existing numbers outside the proposal remain reserved. Fill mode advances only for unnumbered
/// targets. Final-map validation permits selected swaps; collision/overflow never skips a value.
/// # Errors
/// Rejects invalid targets/width/labels, integer overflow or project-wide duplicate numbers.
pub fn preview_wire_numbering(
    session: &Session,
    selection: impl IntoIterator<Item = ObjectRef>,
    options: &WireNumberingOptions,
) -> Result<WireNumberingPreview, WireNumberingError> {
    let selection = numbering_selection(session.project(), selection)?;
    if !(1..=20).contains(&options.min_digits) {
        return Err(WireNumberingError::Width);
    }
    let label = |value| -> Result<String, WireNumberingError> {
        let number = format!(
            "{}{:0width$}{}",
            options.prefix,
            value,
            options.suffix,
            width = usize::from(options.min_digits)
        );
        validate_wire_number_text(&number)?;
        Ok(number)
    };
    // Validate the pattern even when every selected conductor is already numbered.
    label(options.start.get())?;
    let mut value = options.start.get();
    let mut generated = false;
    let mut changes = BTreeMap::new();
    let mut rows = Vec::new();
    for id in &selection {
        let before = session.project().wire_number(*id).map(str::to_owned);
        let preserved = options.mode == WireNumberingMode::FillUnnumbered && before.is_some();
        let after = if preserved {
            before.clone().expect("preserved number")
        } else {
            if generated {
                value = value
                    .checked_add(options.step.get())
                    .ok_or(WireNumberingError::Overflow)?;
            }
            generated = true;
            label(value)?
        };
        if before.as_ref() != Some(&after) {
            changes.insert(*id, Some(after.clone()));
        }
        rows.push(WireNumberChange {
            conductor: *id,
            before,
            after,
            preserved,
        });
    }
    let mut candidate = session.project().clone();
    candidate.replace_wire_numbers(changes.clone())?;
    Ok(WireNumberingPreview {
        revision: session.revision(),
        selection,
        rows,
        changes,
    })
}
