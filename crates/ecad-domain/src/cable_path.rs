//! Authored cable depiction geometry; connector and core identities never change here.
use crate::*;
use std::collections::BTreeMap;
impl SymbolCableLink {
    /// Preserve arbitrary-angle wire geometry when it becomes a single-contact overview.
    pub(crate) fn authored_mode(&self) -> RouteMode {
        if self.overview
            && self
                .points
                .windows(2)
                .any(|p| p[0].x != p[1].x && p[0].y != p[1].y)
        {
            RouteMode::Free
        } else {
            RouteMode::Orthogonal
        }
    }
    /// Adjust authored path ends using the shared local endpoint rule; legacy direct links stay direct.
    /// # Errors
    /// Invalid geometry, missing source symbols or coordinate overflow reject coherently.
    pub fn reanchored(&self, p: &Project, ends: [DrawingPoint; 2]) -> Result<Self, ModelError> {
        let mut result = self.clone();
        if !self.points.is_empty() {
            result.points = ConnectionPath {
                points: p.symbol_cable_points(self)?,
                mode: self.authored_mode(),
                attached: [true; 2],
            }
            .reanchored(ends)
            .map_err(|e| ConnectorError(e.to_string()))?
            .points;
        }
        if result.points.len() > 4096 {
            return Err(
                ConnectorError("Cable path movement exceeds the 4096-vertex limit".into()).into(),
            );
        }
        Ok(result)
    }
}
impl Project {
    /// Resolve an editable orthogonal cable path, providing a local elbow for legacy diagonal depictions.
    /// # Errors
    /// Missing representations and zero-length/invalid paths reject without document mutation.
    pub fn cable_path(&self, view: ViewId, cable: CableId) -> Result<ConnectionPath, ModelError> {
        let link = self
            .symbol_cable_link(view, cable)
            .ok_or_else(|| ConnectorError("Choose a cable drawn on this sheet".into()))?;
        let mut points = self.symbol_cable_points(link)?;
        if link.points.is_empty()
            && points.len() == 2
            && points[0].x != points[1].x
            && points[0].y != points[1].y
        {
            points.insert(
                1,
                DrawingPoint {
                    x: points[1].x,
                    y: points[0].y,
                },
            );
        }
        let path = ConnectionPath {
            points,
            mode: link.authored_mode(),
            attached: [true; 2],
        };
        path.validate_geometry()
            .map_err(|e| ConnectorError(e.to_string()))?;
        Ok(path)
    }
    pub(crate) fn moved_cable_paths(
        &self,
        symbols: &[SymbolRepresentation],
        anchors: &BTreeMap<AnchorId, DrawingPoint>,
    ) -> Result<Vec<SymbolCableLink>, ModelError> {
        let attachments = symbols
            .iter()
            .map(|s| {
                let position = s
                    .pins
                    .values()
                    .next()
                    .and_then(|pin| anchors.get(&pin.anchor))
                    .copied()
                    .unwrap_or(s.origin);
                (s.id, position)
            })
            .collect();
        self.changed_cable_paths(&attachments, None)
    }
    pub(crate) fn changed_cable_paths(
        &self,
        attachments: &BTreeMap<SymbolRepresentationId, DrawingPoint>,
        transform: Option<DrawingTransform>,
    ) -> Result<Vec<SymbolCableLink>, ModelError> {
        self.symbol_cable_links()
            .filter(|l| attachments.contains_key(&l.a) || attachments.contains_key(&l.b))
            .map(|link| {
                let ends = [link.a, link.b].map(|id| {
                    attachments.get(&id).copied().unwrap_or_else(|| {
                        self.cable_attachment_position(id)
                            .expect("validated attachment")
                    })
                });
                let mut next = link.clone();
                if let Some(transform) = transform.filter(|_| {
                    attachments.contains_key(&link.a) && attachments.contains_key(&link.b)
                }) {
                    next.points = link
                        .points
                        .iter()
                        .map(|p| transform.point(*p))
                        .collect::<Result<_, _>>()?;
                } else {
                    next = link.reanchored(self, ends)?;
                }
                if next.label_offset != DrawingPoint::default() {
                    crate::object_label::cable_anchor(ends)?.translated(next.label_offset)?;
                }
                Ok(next)
            })
            .collect()
    }
}
