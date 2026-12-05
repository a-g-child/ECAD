//! Project-owned immutable symbol publication and an independent retained definition draft.
use crate::{controller::DesktopBridge, dto::*};
use ecad_adapters::RandomIds;
use ecad_app::*;
use ecad_domain::*;
#[derive(Default)]
pub(crate) struct SymbolWorkspace {
    pub library_choice: Option<std::sync::Arc<SymbolRevision>>,
    pub current: SymbolSession,
    pub retained: std::collections::BTreeMap<String, SymbolSession>,
    pub active: bool,
    pub serial: u64,
    snap_cache: std::cell::RefCell<Option<(Revision, Vec<SymbolSnapPoint>)>>,
}
/// One editor's body/history/checkpoint and transient pending/proposal state.
#[derive(Default)]
pub(crate) struct SymbolSession {
    pub base: Option<SymbolRef>,
    pub library_origin: bool,
    pub library_saved: Option<SymbolRef>,
    /// Saving this draft requires its previously published catalogue body to still exist.
    pub requires_library_base: bool,
    pub draft: Option<SymbolDraft>,
    pub pending: bool,
    pub gesture: bool,
    pub published: Option<SymbolRef>,
    pub preview: Option<(String, ActionContext, SymbolDraftCommand)>,
    pub copy_review: Option<Revision>,
}
impl SymbolSession {
    pub fn dirty(&self) -> bool {
        self.pending || self.draft.as_ref().is_some_and(SymbolDraft::is_dirty)
    }
    pub fn session(&self) -> Option<String> {
        self.draft
            .as_ref()
            .map(|d| d.revision().epoch().get().to_string())
    }
}
#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct SymbolEditorRow {
    pub connector_contacts: Option<u16>,
    pub definition: String,
    pub revision: Token,
    pub name: String,
    pub dirty: bool,
    pub pins: Vec<SymbolPinRow>,
    pub strokes: Vec<Vec<[String; 2]>>,
    pub artwork: Vec<crate::symbol_artwork::ArtworkRow>,
    pub snap_points: Vec<SymbolSnapPoint>,
    pub published: Option<String>,
    pub issues: Vec<SymbolIssueRow>,
}
#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct SymbolSnapPoint {
    artwork: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    other: Option<String>,
    kind: &'static str,
    position: [String; 2],
}

fn snap_points(body: &SymbolContent) -> Vec<SymbolSnapPoint> {
    let mut result = Vec::new();
    let mut primitives = Vec::new();
    for item in body.artwork() {
        let mut add = |kind, p: DrawingPoint| {
            result.push(SymbolSnapPoint {
                artwork: item.id.to_string(),
                other: None,
                kind,
                position: [p.x.to_string(), p.y.to_string()],
            })
        };
        let bounds = match &item.shape {
            SymbolArtworkShape::Path(points) if item.corner_radii != [0; 4] => {
                for (i, (side, arc)) in DrawingRectangle::rounded_sides(points, item.corner_radii)
                    .expect("validated rectangle")
                    .into_iter()
                    .enumerate()
                {
                    let SnapPrimitive::Segment(a, b) = side else {
                        unreachable!()
                    };
                    add("Endpoint", a);
                    add("Endpoint", b);
                    if a != b {
                        add("Midpoint", a.midpoint(b));
                        primitives.push(((item.id, i), side));
                    }
                    if let Some(arc) = arc {
                        primitives.push(((item.id, 4 + i), arc));
                    }
                }
                DrawingRectangle::from_outline(points)
            }
            SymbolArtworkShape::Path(points) => {
                for (i, pair) in points.windows(2).enumerate() {
                    add("Endpoint", pair[0]);
                    add("Midpoint", pair[0].midpoint(pair[1]));
                    primitives.push(((item.id, i), SnapPrimitive::Segment(pair[0], pair[1])));
                }
                if let Some(last) = points.last()
                    && Some(last) != points.first()
                {
                    add("Endpoint", *last);
                }
                DrawingRectangle::from_outline(points)
            }
            SymbolArtworkShape::Ellipse { a, b } => {
                primitives.push(((item.id, 0), SnapPrimitive::Ellipse(*a, *b)));
                DrawingRectangle::from_corners(*a, *b)
            }
            SymbolArtworkShape::Text(_) => None,
        };
        let Some(bounds) = bounds else { continue };
        add("Centre", bounds.centre());
        if matches!(item.shape, SymbolArtworkShape::Ellipse { .. }) {
            for (_, p) in bounds.quadrants() {
                add("Quadrant", p);
            }
        }
    }
    visit_drafting_intersections(primitives, |(first, _), (second, _), p| {
        result.push(SymbolSnapPoint {
            artwork: first.to_string(),
            other: Some(second.to_string()),
            kind: "Intersection",
            position: [p.x.to_string(), p.y.to_string()],
        });
    });
    result
}
#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct SymbolPinRow {
    pub id: String,
    pub label: String,
    pub position: [String; 2],
    pub facing: String,
    pub lead_length: String,
    pub marker: String,
    pub label_offset: [String; 2],
}
#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct SymbolTabRow {
    pub session: String,
    pub title: String,
    pub dirty: bool,
    pub save_to: &'static str,
}
pub(crate) fn key(reference: SymbolRef) -> String {
    format!("{}:{}", reference.definition, reference.revision)
}
pub(crate) fn source(
    project: &Project,
    value: &str,
) -> Result<std::sync::Arc<SymbolRevision>, BridgeError> {
    let (definition, revision) = value
        .split_once(':')
        .ok_or_else(|| BridgeError::new("symbol", "Select an exact saved symbol body"))?;
    let pin = SymbolRef {
        definition: definition
            .parse()
            .map_err(|e| BridgeError::new("symbol", e))?,
        revision: revision
            .parse()
            .map_err(|e| BridgeError::new("symbol", e))?,
    };
    project
        .symbol_revision(pin)
        .cloned()
        .map(std::sync::Arc::new)
        .ok_or_else(|| BridgeError::new("symbol", "Saved symbol body is no longer bundled"))
}
impl DesktopBridge {
    pub(crate) fn reconcile_symbol_publication(&mut self) {
        let project = self.document.session().project();
        for state in
            std::iter::once(&mut self.symbols.current).chain(self.symbols.retained.values_mut())
        {
            if state.library_origin {
                continue;
            }
            if let (Some(reference), Some(draft)) = (state.published, state.draft.as_mut()) {
                if project.symbol_revision(reference).is_some() {
                    draft.mark_publication_present();
                } else {
                    draft.mark_unsaved();
                }
            }
        }
    }
    pub(crate) fn symbol_tab(&self) -> Option<SymbolTabRow> {
        let draft = self.symbols.current.draft.as_ref()?;
        Some(SymbolTabRow {
            session: draft.revision().epoch().get().to_string(),
            title: if draft.body().name().trim().is_empty() {
                "Untitled symbol".into()
            } else {
                draft.body().name().into()
            },
            dirty: self.symbols.current.dirty(),
            save_to: if self.symbols.current.library_origin {
                "library"
            } else {
                "project"
            },
        })
    }
    pub(crate) fn symbol_view(&self) -> Option<SymbolEditorRow> {
        let draft = self
            .symbols
            .current
            .draft
            .as_ref()
            .filter(|_| self.symbols.active)?;
        let mut cache = self.symbols.snap_cache.borrow_mut();
        let revision = draft.revision();
        if cache.as_ref().is_none_or(|(key, _)| *key != revision) {
            *cache = Some((revision, snap_points(draft.body())));
        }
        let snap_points = cache.as_ref()?.1.clone();
        Some(SymbolEditorRow {
            definition: draft.body().reference().definition.to_string(),
            issues: draft
                .body()
                .issues()
                .iter()
                .map(SymbolIssueRow::from)
                .collect(),
            revision: draft.revision().into(),
            name: draft.body().name().into(),
            connector_contacts: draft.body().connector_contacts(),
            dirty: self.symbols.current.dirty(),
            pins: crate::symbol_artwork::pins(draft.body()),
            artwork: crate::symbol_artwork::rows(draft.body()),
            snap_points,
            strokes: draft
                .body()
                .strokes()
                .iter()
                .map(|s| {
                    s.iter()
                        .map(|p| [p.x.to_string(), p.y.to_string()])
                        .collect()
                })
                .collect(),
            published: self
                .symbols
                .current
                .published
                .or(self.symbols.current.library_saved)
                .map(key),
        })
    }
    pub(crate) fn open_symbol(
        &mut self,
        context: ActionContext,
        new: bool,
    ) -> Result<Response, BridgeError> {
        self.require_no_inspector()?;
        if self.has_active_tools()
            || self.templates.active
            || self.symbols.current.pending
            || self.symbols.current.gesture
        {
            return Err(BridgeError::new(
                "symbol",
                "Finish the current operation and return to a project sheet first",
            ));
        }
        let selected_body = context
            .selection
            .iter()
            .any(|target| matches!(target, ObjectRef::Symbol(_)));
        if self.symbols.current.draft.is_none() || new || selected_body {
            let project = self.document.session().project();
            let selected = context.selection.iter().find_map(|t| {
                if let ObjectRef::Symbol(id) = t {
                    project
                        .symbol_representation(*id)
                        .and_then(|r| project.symbol_revision(r.symbol))
                } else {
                    None
                }
            });
            let saved = if new {
                None
            } else {
                selected.or_else(|| project.symbol_revisions().next())
            };
            let (draft, published) = if let Some(body) = saved {
                (SymbolDraft::new(body.clone()), Some(body.reference()))
            } else {
                let reference = SymbolRef {
                    definition: RandomIds::symbol_definition()
                        .map_err(|e| BridgeError::new("identity", e))?,
                    revision: RandomIds::symbol_revision()
                        .map_err(|e| BridgeError::new("identity", e))?,
                };
                if new {
                    (SymbolDraft::blank(reference), None)
                } else {
                    let body = SymbolRevision::generic_two_pin(
                        reference,
                        [
                            RandomIds::symbol_pin().map_err(|e| BridgeError::new("identity", e))?,
                            RandomIds::symbol_pin().map_err(|e| BridgeError::new("identity", e))?,
                        ],
                    )
                    .map_err(|e| BridgeError::new("symbol", e))?;
                    (SymbolDraft::new_unsaved(body), None)
                }
            };
            if let Some(reference) = published
                && let Some(session) = self.symbols.find_revision(reference)
            {
                self.symbols.activate(&session)?;
            } else {
                self.symbols.install(SymbolSession {
                    base: published,
                    draft: Some(draft),
                    published,
                    ..Default::default()
                });
            }
        }
        self.symbols.active = true;
        self.router.cancel_pending();
        Ok(self.snapshot())
    }
}

#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct SymbolBodyRow {
    pub connector_contacts: Option<u16>,
    pub key: String,
    pub name: String,
    pub pins: Vec<SymbolPinRow>,
    pub preset: bool,
    pub library: bool,
    pub strokes: Vec<Vec<[String; 2]>>,
    pub artwork: Vec<crate::symbol_artwork::ArtworkRow>,
}
impl DesktopBridge {
    pub(crate) fn symbol_bodies(&self) -> Vec<SymbolBodyRow> {
        let mut bodies = self
            .document
            .session()
            .project()
            .symbol_revisions()
            .collect::<Vec<_>>();
        if let Some(body) = &self.generic_symbol
            && !bodies.iter().any(|b| b.reference() == body.reference())
        {
            bodies.push(body);
        }
        if let Some(body) = &self.symbols.library_choice
            && !bodies.iter().any(|b| b.reference() == body.reference())
        {
            bodies.push(body);
        }
        bodies
            .into_iter()
            .map(|body| SymbolBodyRow {
                connector_contacts: body.connector_contacts(),
                key: key(body.reference()),
                strokes: body
                    .strokes()
                    .iter()
                    .map(|path| {
                        path.iter()
                            .map(|point| [point.x.to_string(), point.y.to_string()])
                            .collect()
                    })
                    .collect(),
                name: format!(
                    "{} · {} · {}",
                    body.name(),
                    body.connector_contacts()
                        .map(|n| format!("{n} contacts, cable attachment"))
                        .unwrap_or_else(|| format!("{} pins", body.pins().len())),
                    &body.reference().revision.to_string()[26..]
                ),
                library: self
                    .symbols
                    .library_choice
                    .as_ref()
                    .is_some_and(|b| b.reference() == body.reference())
                    && self
                        .document
                        .session()
                        .project()
                        .symbol_revision(body.reference())
                        .is_none(),
                preset: self
                    .generic_symbol
                    .as_ref()
                    .is_some_and(|b| b.reference() == body.reference()),
                pins: crate::symbol_artwork::pins(body.content()),
                artwork: crate::symbol_artwork::rows(body.content()),
            })
            .collect()
    }
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum SymbolSelectionRow {
    Pin { id: String },
    Path { index: usize },
    Artwork { id: String },
}
impl SymbolSelectionRow {
    pub fn selection(self, draft: &SymbolDraft) -> Result<SymbolSelection, BridgeError> {
        match self {
            Self::Pin { id } => {
                let id = id.parse().map_err(|e| BridgeError::new("pin", e))?;
                if draft.body().pin(id).is_none() {
                    return Err(BridgeError::new(
                        "pin",
                        "Selected local pin is no longer available",
                    ));
                }
                Ok(SymbolSelection::Pin(id))
            }
            Self::Artwork { id } => {
                let id = id.parse().map_err(|e| BridgeError::new("identity", e))?;
                if draft.body().artwork_item(id).is_none() {
                    return Err(BridgeError::new(
                        "symbol",
                        "Selected artwork is no longer available",
                    ));
                }
                Ok(SymbolSelection::Artwork(id))
            }
            Self::Path { index } => {
                if index >= draft.body().strokes().len() {
                    return Err(BridgeError::new(
                        "path",
                        "Selected path is no longer available",
                    ));
                }
                Ok(SymbolSelection::Path(index))
            }
        }
    }
}

/// Bridge diagnostics carry a stable field and optional exact local target.
#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct SymbolIssueRow {
    pub field: &'static str,
    pub message: &'static str,
    pub pin: Option<String>,
}
impl From<&SymbolIssue> for SymbolIssueRow {
    fn from(issue: &SymbolIssue) -> Self {
        Self {
            field: match issue.kind {
                SymbolIssueKind::BlankName => "name",
                SymbolIssueKind::MissingArtwork => "artwork",
                SymbolIssueKind::MissingPins => "pins",
                SymbolIssueKind::BlankPinLabel | SymbolIssueKind::DuplicatePinLabel => "pin_label",
            },
            message: issue.message(),
            pin: match issue.target {
                Some(SymbolElement::Pin(id)) => Some(id.to_string()),
                _ => None,
            },
        }
    }
}
