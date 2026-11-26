//! Sheet-owned hierarchy layouts and explicit navigation; no electrical objects are copied.
use crate::*;
use std::collections::BTreeMap;
/// A real occurrence represented once within a hierarchy sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum HierarchyNode {
    /// A device occurrence, independent of symbol representations.
    Device(DeviceId),
    /// A functional subsystem occurrence.
    Subsystem(SubsystemId),
}
impl From<CableEndpoint> for HierarchyNode {
    fn from(end: CableEndpoint) -> Self {
        match end {
            CableEndpoint::Device(id) => Self::Device(id),
            CableEndpoint::Subsystem(id) => Self::Subsystem(id),
        }
    }
}
/// An identified off-sheet marker; complete identity is (source sheet, source port).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HierarchyContinuation {
    /// Exact source-view position in micrometres.
    pub position: DrawingPoint,
    /// Explicit destination, independent of sheet number/order.
    pub sheet: SheetId,
    /// An interface exposing the same actual terminal in the destination.
    pub port: InterfacePortId,
}
/// One schematic sheet's functional focus and its separate drawing/navigation intent.
/// Node/overview/marker identities are scoped by the owning SheetId. Positions/bends
/// are exact micrometres; cable endpoints derive from the real ordered cable ends.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HierarchyDrawing {
    /// Functional focus, or project root. Sheets never own these electrical objects.
    pub scope: Option<SubsystemId>,
    /// Explicit node origins for immediate devices/child subsystems.
    pub nodes: BTreeMap<HierarchyNode, DrawingPoint>,
    /// Existing cable occurrences and independently drawn interior bend points.
    pub cables: BTreeMap<CableId, Vec<DrawingPoint>>,
    /// Explicit subsystem detail destinations.
    pub details: BTreeMap<SubsystemId, SheetId>,
    /// Explicit off-sheet links preserving source and destination interface identities.
    pub continuations: BTreeMap<InterfacePortId, HierarchyContinuation>,
}
/// Invalid hierarchy drawing references, scope, navigation or checked geometry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HierarchyDrawingError(pub String);
impl std::fmt::Display for HierarchyDrawingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for HierarchyDrawingError {}
impl Project {
    /// Inspect sheet-owned hierarchy layouts in stable sheet identity order.
    pub fn hierarchy_drawings(&self) -> &BTreeMap<SheetId, HierarchyDrawing> {
        &self.drawing().hierarchy
    }
    /// Whether a specific real interface is represented in a hierarchy layout.
    pub fn hierarchy_shows_port(&self, sheet: SheetId, port: InterfacePortId) -> bool {
        let Some(d) = self.hierarchy_drawings().get(&sheet) else {
            return false;
        };
        self.port(port).is_some_and(|p| {
            d.scope == Some(p.subsystem())
                || d.nodes
                    .contains_key(&HierarchyNode::Subsystem(p.subsystem()))
        })
    }
    /// Resolve an overview path from actual ordered cable endpoints and explicit bends.
    /// # Errors
    /// Missing layout/cable/placed endpoints or coordinate overflow reject.
    pub fn hierarchy_cable_points(
        &self,
        sheet: SheetId,
        cable: CableId,
    ) -> Result<Vec<DrawingPoint>, ModelError> {
        let fail = |message: &str| ModelError::from(HierarchyDrawingError(message.into()));
        let layout = self
            .hierarchy_drawings()
            .get(&sheet)
            .ok_or_else(|| fail("Hierarchy sheet is missing"))?;
        let c = self.cable(cable).ok_or(ModelError::MissingCable(cable))?;
        let mut points = Vec::new();
        for end in [End::A, End::B] {
            let p = layout.nodes.get(&c.endpoint(end).into()).ok_or_else(|| {
                fail("Place both actual cable overview ends before drawing this cable")
            })?;
            points.push(DrawingPoint {
                x: p.x
                    .checked_add(20000)
                    .ok_or_else(|| fail("Hierarchy coordinate overflow"))?,
                y: p.y
                    .checked_add(12000)
                    .ok_or_else(|| fail("Hierarchy coordinate overflow"))?,
            });
        }
        let bends = layout
            .cables
            .get(&cable)
            .ok_or_else(|| fail("Cable overview is missing"))?;
        points.splice(1..1, bends.iter().copied());
        Ok(points)
    }
}
impl std::fmt::Display for HierarchyNode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Device(id) => write!(f, "device:{id}"),
            Self::Subsystem(id) => write!(f, "subsystem:{id}"),
        }
    }
}
impl std::str::FromStr for HierarchyNode {
    type Err = HierarchyDrawingError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let error = |e| HierarchyDrawingError(format!("{e}"));
        match value.split_once(':') {
            Some(("device", id)) => Ok(Self::Device(id.parse().map_err(error)?)),
            Some(("subsystem", id)) => Ok(Self::Subsystem(id.parse().map_err(error)?)),
            _ => Err(HierarchyDrawingError(
                "Choose a real device or subsystem occurrence".into(),
            )),
        }
    }
}
