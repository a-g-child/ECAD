//! One retained-review lifecycle and action guard order for the desktop host.
use super::*;
impl DesktopBridge {
    /// Opaque current session token for guarding asynchronous native file choosers.
    pub fn revision_key(&self) -> String {
        let r = self.document.session().revision();
        format!(
            "{}:{}:{:?}:{:?}",
            r.epoch().get(),
            r.get(),
            self.templates
                .editor
                .as_ref()
                .map(TemplateDocument::revision),
            (
                self.symbols.lifecycle_key(),
                (self.symbol_library.pending, self.cable_library.pending),
                self.symbols.current.pending,
                self.symbols.current.gesture,
                self.wire_draft.as_ref().map(|w| w.key()),
                (
                    self.route_segment_draft.as_ref().map(|w| w.key()),
                    self.route_cut_review.as_ref().map(|w| w.key())
                ),
                (
                    self.cable_review.as_ref().map(|w| w.key()),
                    (
                        self.hierarchy_review.as_ref().map(|w| w.key()),
                        (
                            self.connection_label_review.as_ref().map(|w| w.key()),
                            (
                                self.part_review.as_ref().map(|w| w.key()),
                                (
                                    self.cable_part_review.as_ref().map(|w| w.key()),
                                    self.subsystem_adoption_review.as_ref().map(|w| w.key())
                                )
                            )
                        )
                    )
                ),
                (
                    self.numbering_review.as_ref().map(|w| w.key()),
                    (
                        self.junction_review.as_ref().map(|w| w.key()),
                        self.bridge_review.as_ref().map(|w| w.key())
                    )
                ),
                self.termination_review.as_ref().map(|w| w.key()),
                self.symbol_adoption.as_ref().map(|w| w.key()),
                self.template_adoption.as_ref().map(|w| w.key()),
                self.sheet_tool.entry_pending.as_ref().map(|p| &p.token)
            )
        )
    }
    /// Whether the native host must protect unsaved edits before replacing/closing a document.
    pub fn is_dirty(&self) -> bool {
        self.project_dirty()
            || self.templates.dirty()
            || self.sheet_tool.entry_pending.is_some()
            || self.inspector_pending.is_some()
            || self.symbol_pointer.is_some()
            || self.wire_draft.is_some()
            || self.subsystem_adoption_review.is_some()
            || self.cable_part_review.is_some()
            || self.part_review.is_some()
            || self.connection_label_review.is_some()
            || self.hierarchy_review.is_some()
            || self.cable_review.is_some()
            || self.numbering_review.is_some()
            || self.junction_review.is_some()
            || self.bridge_review.is_some()
            || self.termination_review.is_some()
            || self.symbol_adoption.is_some()
            || self.template_adoption.is_some()
            || self.route_segment_draft.is_some()
            || self.route_cut_review.is_some()
            || self.symbol_library.pending
            || self.cable_library.pending
            || self.symbols.dirty()
            || self.symbols.current.gesture
    }
    pub(super) fn project_dirty(&self) -> bool {
        self.document.session().is_dirty()
            && (!self.demo
                || self.document.session().undo_len() > 0
                || self.document.session().redo_len() > 0)
    }
    pub(crate) fn has_active_tools(&self) -> bool {
        self.has_project_tools() || self.symbols.current.gesture
    }
    pub(crate) fn has_project_tools(&self) -> bool {
        self.movement.is_some()
            || self.layout.is_some()
            || self.annotation.is_some()
            || self.symbol_pointer.is_some()
            || self.wire_draft.is_some()
            || self.subsystem_adoption_review.is_some()
            || self.cable_part_review.is_some()
            || self.part_review.is_some()
            || self.connection_label_review.is_some()
            || self.hierarchy_review.is_some()
            || self.cable_review.is_some()
            || self.numbering_review.is_some()
            || self.junction_review.is_some()
            || self.bridge_review.is_some()
            || self.termination_review.is_some()
            || self.symbol_adoption.is_some()
            || self.template_adoption.is_some()
            || self.route_segment_draft.is_some()
            || self.route_cut_review.is_some()
            || self.path_draft.is_some()
    }
    pub(super) fn guard_review_action(&self, action: &str) -> Result<(), BridgeError> {
        if self.route_cut_review.is_some() && action != "placement.cancel" {
            return Err(BridgeError::new(
                "route_cut",
                "Finish or cancel the wire cut review first",
            ));
        }
        if self.subsystem_adoption_review.is_some()
            && !matches!(action, "project.subsystems.update" | "placement.cancel")
        {
            return Err(BridgeError::new(
                "subsystem_adoption",
                "Finish or cancel the subsystem revision review first",
            ));
        }
        if self.cable_part_review.is_some()
            && !matches!(action, "project.cable_parts.edit" | "placement.cancel")
        {
            return Err(BridgeError::new(
                "manufacturer_part",
                "Finish or cancel cable part review first",
            ));
        }
        if self.part_review.is_some()
            && !matches!(
                action,
                "project.manufacturer_parts.edit" | "placement.cancel"
            )
        {
            return Err(BridgeError::new(
                "manufacturer_part",
                "Finish or cancel manufacturer part review first",
            ));
        }
        if self.connection_label_review.is_some()
            && !matches!(
                action,
                "project.connection_labels.edit" | "placement.cancel"
            )
        {
            return Err(BridgeError::new(
                "connection_label",
                "Finish or cancel connection label review first",
            ));
        }
        if self.hierarchy_review.is_some()
            && !matches!(action, "project.hierarchy.edit" | "placement.cancel")
        {
            return Err(BridgeError::new(
                "hierarchy",
                "Finish or cancel hierarchy review first",
            ));
        }
        if self.bridge_review.is_some()
            && !matches!(action, "project.terminal_bridges.edit" | "placement.cancel")
        {
            return Err(BridgeError::new(
                "terminal_bridge",
                "Finish or cancel terminal bridge review first",
            ));
        }
        if self.junction_review.is_some()
            && !matches!(action, "project.junctions.create" | "placement.cancel")
        {
            return Err(BridgeError::new(
                "junction",
                "Finish or cancel junction/splice creation first",
            ));
        }
        if self.numbering_review.is_some()
            && !matches!(action, "project.wires.number" | "placement.cancel")
        {
            return Err(BridgeError::new(
                "numbering",
                "Finish or cancel wire numbering first",
            ));
        }
        if self.cable_review.is_some()
            && !matches!(action, "project.cables.edit" | "placement.cancel")
        {
            return Err(BridgeError::new(
                "cables",
                "Finish or cancel cable review first",
            ));
        }
        if self.termination_review.is_some()
            && !matches!(action, "drawing.conductor.termination" | "placement.cancel")
        {
            return Err(BridgeError::new(
                "termination",
                "Finish or cancel the wire endpoint review first",
            ));
        }
        if self.symbol_adoption.is_some()
            && !matches!(action, "drawing.symbol.update" | "placement.cancel")
        {
            return Err(BridgeError::new(
                "symbol_update",
                "Finish or cancel the revision review first",
            ));
        }
        if self.template_adoption.is_some()
            && !matches!(action, "drawing.templates.update" | "placement.cancel")
        {
            return Err(BridgeError::new(
                "template_update",
                "Finish or cancel the template revision review first",
            ));
        }
        Ok(())
    }
}
