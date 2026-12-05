//! Immutable schematic symbol bodies and explicit device-terminal representations in micrometres.
use crate::*;
use std::collections::BTreeMap;

/// Exact immutable symbol revision; never a project device identity or a live library lookup.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SymbolRef {
    /// Reusable symbol lineage.
    pub definition: SymbolDefinitionId,
    /// Complete immutable body revision.
    pub revision: SymbolRevisionId,
}
/// One definition-local connection point; its label never determines terminal identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolPin {
    /// Stable local pin identity across compatible symbol revisions.
    pub id: SymbolPinId,
    /// Definition-local pin label; placed terminal numbers are live electrical projections.
    pub label: String,
    /// Exact symbol-local coordinate in micrometres.
    pub position: DrawingPoint,
}
/// Validated immutable symbol body, safe to publish, bundle and place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolRevision {
    content: SymbolContent,
}
impl SymbolRevision {
    /// Import legacy paths with deterministic local artwork identities.
    /// # Errors
    /// Rejects incomplete publication content and invalid geometry/identities.
    pub fn new(
        reference: SymbolRef,
        name: String,
        strokes: Vec<Vec<DrawingPoint>>,
        pins: Vec<SymbolPin>,
    ) -> Result<Self, ModelError> {
        Self::from_content(SymbolContent::new(reference, name, strokes, pins)?)
    }
    /// Validate identified content for immutable publication.
    /// # Errors
    /// Rejects incomplete publication content and invalid geometry/identities.
    pub fn from_artwork(
        reference: SymbolRef,
        name: String,
        artwork: Vec<SymbolArtwork>,
        pins: Vec<SymbolPin>,
        presentation: BTreeMap<SymbolPinId, SymbolPinPresentation>,
    ) -> Result<Self, ModelError> {
        Self::from_content(SymbolContent::from_artwork(
            reference,
            name,
            artwork,
            pins,
            presentation,
        )?)
    }
    /// Validate all publication requirements without weakening editable-content invariants.
    /// # Errors
    /// Rejects every incomplete name, label or required-content state.
    pub fn from_content(content: SymbolContent) -> Result<Self, ModelError> {
        if let Some(issue) = content.issues().first() {
            return Err(issue.error().into());
        }
        Ok(Self { content })
    }
    /// Read-only content shared by editor and publication projections.
    pub fn content(&self) -> &SymbolContent {
        &self.content
    }
    /// Construct the first generic two-pin block with shared checked primitive geometry.
    /// # Errors
    /// Rejects duplicate supplied local pin IDs. Identities are allocated by the caller.
    pub fn generic_two_pin(
        reference: SymbolRef,
        pins: [SymbolPinId; 2],
    ) -> Result<Self, ModelError> {
        let point = |x, y| DrawingPoint { x, y };
        Self::new(
            reference,
            "Generic two-pin device".into(),
            vec![
                GraphicPrimitive::Rectangle.vertices(point(0, 0), point(20_000, 10_000))?,
                GraphicPrimitive::Line.vertices(point(-5_000, 5_000), point(0, 5_000))?,
                GraphicPrimitive::Line.vertices(point(20_000, 5_000), point(25_000, 5_000))?,
            ],
            vec![
                SymbolPin {
                    id: pins[0],
                    label: "1".into(),
                    position: point(-5_000, 5_000),
                },
                SymbolPin {
                    id: pins[1],
                    label: "2".into(),
                    position: point(25_000, 5_000),
                },
            ],
        )
    }

    /// Exact immutable reference.
    pub fn reference(&self) -> SymbolRef {
        self.content.reference()
    }
    /// Generic contact count when this body is a collapsed cable connector.
    pub fn connector_contacts(&self) -> Option<u16> {
        self.content.connector_contacts()
    }
    /// Literal display name.
    pub fn name(&self) -> &str {
        self.content.name()
    }
    /// Ordered identified artwork.
    pub fn artwork(&self) -> &[SymbolArtwork] {
        self.content.artwork()
    }
    /// Exact artwork lookup.
    pub fn artwork_item(&self, id: SymbolArtworkId) -> Option<&SymbolArtwork> {
        self.content.artwork_item(id)
    }
    /// Explicit pin presentation.
    pub fn presentation(&self) -> &BTreeMap<SymbolPinId, SymbolPinPresentation> {
        self.content.presentation()
    }
    /// Effective pin presentation, including defaults.
    pub fn pin_presentation(&self, id: SymbolPinId) -> SymbolPinPresentation {
        self.content.pin_presentation(id)
    }
    /// Compatibility projection of paths, excluding text and ellipses.
    pub fn strokes(&self) -> Vec<Vec<DrawingPoint>> {
        self.content.strokes()
    }
    /// Pins in local identity order.
    pub fn pins(&self) -> impl ExactSizeIterator<Item = &SymbolPin> {
        self.content.pins()
    }
    /// Exact local pin lookup.
    pub fn pin(&self, id: SymbolPinId) -> Option<&SymbolPin> {
        self.content.pin(id)
    }
}
/// Explicit association between one local pin, one real terminal and one owned placed anchor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolTerminal {
    /// Existing terminal owned by the represented device.
    pub terminal: TerminalId,
    /// Distinct view-local anchor owned by this representation.
    pub anchor: AnchorId,
}
/// A translated and optionally reflected graphical occurrence of an existing device; not additional equipment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolRepresentation {
    /// Detailed connector occurrence depicted by this single-contact overview symbol.
    pub overview_device: Option<DeviceId>,
    /// User placement delta for the live object caption, in document micrometres.
    pub label_offset: DrawingPoint,
    /// Optional real connector represented in collapsed or detailed form.
    pub connector: Option<ConnectorId>,
    /// Stable drawing representation identity.
    pub id: SymbolRepresentationId,
    /// Exact project-bundled symbol body.
    pub symbol: SymbolRef,
    /// Actual electrical equipment occurrence.
    pub device: DeviceId,
    /// Source-coordinate drawing view.
    pub view: ViewId,
    /// Exact source-space origin, in micrometres.
    pub origin: DrawingPoint,
    /// Local x/y reflections, applied before translation; immutable source bodies stay unchanged.
    pub mirrored: [bool; 2],
    /// Complete pin-to-terminal mapping; labels and coordinate coincidence are not keys.
    pub pins: BTreeMap<SymbolPinId, SymbolTerminal>,
    /// Stroke appearance with normal project/view/style/object inheritance.
    pub appearance: Appearance,
    /// Live designation/terminal text appearance, independent of electrical fields.
    pub text_appearance: Appearance,
}
impl SymbolRepresentation {
    /// Reflect a local point without translating it. Text glyphs retain their orientation.
    /// # Errors
    /// Rejects coordinates whose reflected value exceeds the signed micrometre range.
    pub fn local_point(&self, point: DrawingPoint) -> Result<DrawingPoint, DrawingError> {
        let reflect = |v: i64, mirrored: bool| {
            if mirrored {
                v.checked_neg().ok_or(DrawingError::CoordinateOverflow)
            } else {
                Ok(v)
            }
        };
        Ok(DrawingPoint {
            x: reflect(point.x, self.mirrored[0])?,
            y: reflect(point.y, self.mirrored[1])?,
        })
    }
    /// Project a definition-local point into exact drawing coordinates.
    /// # Errors
    /// Rejects reflection or translation overflow.
    pub fn project_point(&self, point: DrawingPoint) -> Result<DrawingPoint, DrawingError> {
        self.local_point(point)?.translated(self.origin)
    }
}
/// Exact local symbol/anchor/touching-route state for coherent movement and undo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolLayout {
    /// Complete affected representation values in stable identity order.
    pub representations: Vec<SymbolRepresentation>,
    /// Deduplicated owned anchors and the exact union of touching routes.
    pub routes: RouteLayout,
    /// Exact view-local cable paths touching the selected connector symbols.
    pub cables: Vec<crate::SymbolCableLink>,
}
