//! Atomic hierarchy layout replacement and reference validation against real electrical identities.
use super::Project;
use crate::*;
use std::collections::BTreeMap;
fn error(message: impl Into<String>) -> ModelError {
    HierarchyDrawingError(message.into()).into()
}
impl Project {
    /// Replace addressed sheet layouts together; exact old values form the history inverse.
    /// # Errors
    /// Dangling/wrong-scope nodes, cables, detail links, continuations and overflow reject
    /// atomically, including cross-sheet edits requiring a complete candidate.
    pub fn replace_hierarchy_drawings(
        &mut self,
        changes: BTreeMap<SheetId, Option<HierarchyDrawing>>,
    ) -> Result<BTreeMap<SheetId, Option<HierarchyDrawing>>, ModelError> {
        let old = self.drawing.hierarchy.clone();
        let previous = changes
            .keys()
            .map(|id| (*id, old.get(id).cloned()))
            .collect();
        for (id, value) in changes {
            match value {
                Some(value) => {
                    self.drawing.hierarchy.insert(id, value);
                }
                None => {
                    self.drawing.hierarchy.remove(&id);
                }
            }
        }
        if let Err(e) = self.validate_hierarchy_drawings() {
            self.drawing.hierarchy = old;
            return Err(e);
        }
        Ok(previous)
    }
    pub(super) fn validate_hierarchy_drawings(&self) -> Result<(), ModelError> {
        for (id, layout) in &self.drawing.hierarchy {
            let sheet = self
                .sheet(*id)
                .ok_or_else(|| error(format!("Hierarchy sheet {id} is missing")))?;
            if sheet.kind != SheetKind::Schematic || sheet.placement.is_none() {
                return Err(error(
                    "Hierarchy drawings require a schematic sheet with a placed view",
                ));
            }
            self.require_subsystem(layout.scope)?;
            for (node, point) in &layout.nodes {
                match node {
                    HierarchyNode::Device(d) => {
                        if self
                            .device(*d)
                            .ok_or(ModelError::MissingDevice(*d))?
                            .subsystem()
                            != layout.scope
                        {
                            return Err(error(
                                "Hierarchy devices must belong to the sheet's immediate functional scope",
                            ));
                        }
                    }
                    HierarchyNode::Subsystem(s) => {
                        if self
                            .subsystem(*s)
                            .ok_or(ModelError::MissingSubsystem(*s))?
                            .parent()
                            != layout.scope
                        {
                            return Err(error(
                                "Hierarchy blocks must be immediate child occurrences of the sheet's functional scope",
                            ));
                        }
                    }
                }
                if point.x.checked_add(40000).is_none() || point.y.checked_add(24000).is_none() {
                    return Err(error(
                        "Hierarchy node geometry overflows micrometre coordinates",
                    ));
                }
            }
            for cable in layout.cables.keys() {
                self.hierarchy_cable_points(*id, *cable)?;
            }
            for (subsystem, target) in &layout.details {
                if !layout
                    .nodes
                    .contains_key(&HierarchyNode::Subsystem(*subsystem))
                    || self
                        .drawing
                        .hierarchy
                        .get(target)
                        .is_none_or(|d| d.scope != Some(*subsystem))
                {
                    return Err(error(
                        "A detail link requires a placed subsystem and a destination focused on that exact occurrence",
                    ));
                }
            }
            for (port, link) in &layout.continuations {
                if !self.hierarchy_shows_port(*id, *port)
                    || !self.hierarchy_shows_port(link.sheet, link.port)
                    || link.sheet == *id
                {
                    return Err(error(
                        "Continuation interfaces must be represented on two distinct hierarchy sheets",
                    ));
                }
                if self.port(*port).expect("visible port").terminal()
                    != self
                        .port(link.port)
                        .expect("visible destination port")
                        .terminal()
                {
                    return Err(error(
                        "Continuation interfaces must expose the same real terminal occurrence",
                    ));
                }
                if link.position.x.checked_add(30000).is_none()
                    || link.position.y.checked_add(6000).is_none()
                {
                    return Err(error(
                        "Continuation geometry overflows micrometre coordinates",
                    ));
                }
            }
        }
        Ok(())
    }
    pub(crate) fn hierarchy_sheet_referenced(&self, id: SheetId) -> bool {
        self.drawing.hierarchy.contains_key(&id)
            || self.drawing.hierarchy.values().any(|d| {
                d.details.values().any(|s| *s == id)
                    || d.continuations.values().any(|c| c.sheet == id)
            })
    }
}
