//! Complete read projections, keeping controller routing separate from snapshot assembly.
use super::*;
impl DesktopBridge {
    /// Return a fresh read projection for resynchronization without mutating the session.
    pub fn snapshot(&self) -> Response {
        let mut snapshot = projection::snapshot(
            &self.document,
            self.path.as_deref(),
            &self.registry,
            &self.keymap,
        );
        if self.path.is_none() && !self.demo {
            snapshot.name = "Untitled project".into();
        }
        snapshot.dirty = self.project_dirty();
        snapshot.project_handle = self.project_handle.clone();
        snapshot.hierarchy_trail = self.hierarchy_trail();
        snapshot.template_tab = self.template_tab();
        snapshot.symbol_tab = self.symbol_tab();
        snapshot.symbol_tabs = self.symbols.tabs();
        snapshot.symbol_bodies = self.symbol_bodies();
        snapshot.symbol_choices = snapshot
            .symbol_bodies
            .iter()
            .map(|b| (b.key.clone(), b.name.clone()))
            .collect();
        snapshot.symbol_editor = self.symbol_view();
        if let Some(draft) = self
            .symbols
            .current
            .draft
            .as_ref()
            .filter(|_| self.symbols.active)
        {
            let context = ActionContext {
                editor: Some(draft.revision()),
                symbol_editor: true,
                tool_active: self.symbols.current.gesture,
                focus: ActionFocus::Canvas,
                ..ActionContext::default()
            };
            for row in &mut snapshot.actions {
                let state = self.registry.symbol_state(
                    &ActionId::new(row.id.clone()).expect("registered"),
                    &context,
                    draft,
                );
                if row.id == "document.save" {
                    row.label = if self.symbols.current.library_origin {
                        "Save symbol revision to library"
                    } else {
                        "Save symbol revision to project"
                    }
                    .into();
                }
                row.enabled = state.enabled();
                row.reason = state.disabled.map(|r| match r {
                    ActionDisabled::IncompleteSymbol => {
                        "Finish the symbol's publication requirements before saving".into()
                    }
                    other => format!("{other:?}"),
                });
            }
        }
        snapshot.inspector_pending = self.inspector_pending.clone();
        snapshot.dirty |= self.inspector_pending.is_some();
        if self.templates.active {
            snapshot.template_editor = self.templates.view(self.document.session().project());
        }
        if let Some(editor) = self
            .templates
            .editor
            .as_ref()
            .filter(|_| self.templates.active)
        {
            let context = ActionContext {
                editor: Some(editor.revision()),
                focus: ActionFocus::Canvas,
                tool_active: self.templates.gesture.is_some(),
                ..ActionContext::default()
            };
            for row in &mut snapshot.actions {
                let id = ActionId::new(row.id.clone()).expect("registered ID");
                let state = self.registry.template_state(&id, &context, editor);
                row.enabled = state.disabled.is_none();
                row.reason = state.disabled.map(|e| format!("{e:?}"));
                if id.as_str() == "document.save" {
                    row.label = "Save template revision".into();
                }
            }
        }
        snapshot.next_input = self.last_input.saturating_add(1).to_string();
        Response {
            manufacturer_library: self
                .manufacturer_library
                .pending
                .then(|| self.manufacturer_library_row())
                .flatten(),
            subsystem_adoption: self
                .subsystem_adoption_review
                .as_ref()
                .map(|s| s.row.clone()),
            cable_parts: self.cable_part_review.as_ref().map(|s| s.row.clone()),
            manufacturer_parts: self.part_review.as_ref().map(|s| s.row.clone()),
            connection_labels: self.connection_label_review.as_ref().map(|s| s.row.clone()),
            snapshot: Some(snapshot),
            ..Response::default()
        }
    }
}
