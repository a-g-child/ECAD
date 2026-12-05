//! Captured project/template targets and protected focus, independent of request execution.
use crate::{controller::DesktopBridge, dto::*};
use ecad_app::*;
use std::collections::BTreeSet;
impl DesktopBridge {
    pub(crate) fn context(&self, value: serde_json::Value) -> Result<ActionContext, BridgeError> {
        let ctx: Context =
            serde_json::from_value(value).map_err(|e| BridgeError::new("context", e))?;
        if ctx.revision != Token::from(self.document.session().revision()) {
            return Err(BridgeError::new(
                "stale",
                "The document changed. Refresh before applying this operation",
            ));
        }
        if self.symbols.active {
            let draft = self
                .symbols
                .current
                .draft
                .as_ref()
                .ok_or_else(|| BridgeError::new("symbol", "No symbol draft"))?;
            if ctx.editor != Some(draft.revision().into())
                || !ctx.selection.is_empty()
                || ctx.view.is_some()
                || ctx.sheet.is_some()
                || ctx.template_selection.is_some()
                || ctx.route_segment.is_some()
                || !ctx.route_segments.is_empty()
                || !ctx.cable_segments.is_empty()
            {
                return Err(BridgeError::new(
                    "stale",
                    "The symbol editor changed or is not the captured editor",
                ));
            }
            let focus = match ctx.focus.as_str() {
                "canvas" => ActionFocus::Canvas,
                "tree" => ActionFocus::ProjectTree,
                "text" => ActionFocus::TextInput,
                "inspector" => ActionFocus::Inspector,
                "workspace" => ActionFocus::Workspace,
                "modal" => ActionFocus::Modal,
                _ => return Err(BridgeError::new("focus", "Unknown symbol focus")),
            };
            return Ok(ActionContext {
                editor: Some(draft.revision()),
                symbol_editor: true,
                symbol_selections: ctx
                    .symbol_selections
                    .into_iter()
                    .map(|s| s.selection(draft))
                    .collect::<Result<_, _>>()?,
                symbol_selection: ctx
                    .symbol_selection
                    .map(|s| s.selection(draft))
                    .transpose()?,
                focus,
                tool_active: self.symbols.current.gesture,
                ..ActionContext::default()
            });
        }
        if ctx.symbol_selection.is_some() || !ctx.symbol_selections.is_empty() {
            return Err(BridgeError::new(
                "symbol",
                "Local symbol selection requires an active symbol editor",
            ));
        }
        if let Some(token) = ctx.editor {
            if !self.templates.active {
                return Err(BridgeError::new(
                    "stale",
                    "The template is not the active editor",
                ));
            }
            let editor = self
                .templates
                .editor
                .as_ref()
                .ok_or_else(|| BridgeError::new("stale", "Template editor is closed"))?;
            if token != Token::from(editor.revision()) {
                return Err(BridgeError::new(
                    "stale",
                    "The template editor changed; refresh before applying",
                ));
            }
            if !ctx.selection.is_empty()
                || ctx.view.is_some()
                || ctx.sheet.is_some()
                || ctx.route_segment.is_some()
                || !ctx.route_segments.is_empty()
                || !ctx.cable_segments.is_empty()
            {
                return Err(BridgeError::new(
                    "template",
                    "Template context cannot address electrical drawing targets",
                ));
            }
            let focus = match ctx.focus.as_str() {
                "canvas" => ActionFocus::Canvas,
                "tree" => ActionFocus::ProjectTree,
                "inspector" => ActionFocus::Inspector,
                "text" => ActionFocus::TextInput,
                "modal" => ActionFocus::Modal,
                "workspace" => ActionFocus::Workspace,
                _ => return Err(BridgeError::new("focus", "Unknown input focus")),
            };
            let selection = ctx
                .template_selection
                .map(crate::template_selection::SelectionRow::selection)
                .transpose()?;
            if selection.as_ref().is_some_and(|s| !s.exists(editor)) {
                return Err(BridgeError::new(
                    "selection",
                    "Template selection is unavailable",
                ));
            }
            return Ok(ActionContext {
                template_selection: selection,
                editor: Some(editor.revision()),
                tool_active: self.templates.gesture.is_some(),
                focus,
                ..ActionContext::default()
            });
        }
        if ctx.template_selection.is_some() {
            return Err(BridgeError::new(
                "selection",
                "Template selection requires an editor context",
            ));
        }
        if self.templates.active {
            return Err(BridgeError::new(
                "stale",
                "The project drawing is not the active editor",
            ));
        }
        let selection = ctx
            .selection
            .iter()
            .map(Target::object)
            .collect::<Result<BTreeSet<_>, _>>()?;
        for target in &selection {
            self.document
                .session()
                .project()
                .require_object(*target)
                .map_err(|e| BridgeError::new("target", e))?;
        }
        let view = ctx
            .view
            .map(|id| id.parse())
            .transpose()
            .map_err(|e| BridgeError::new("view", e))?;
        let sheet = ctx
            .sheet
            .map(|id| id.parse::<ecad_domain::SheetId>())
            .transpose()
            .map_err(|e| BridgeError::new("sheet", e))?;
        if let Some(id) = sheet
            && self
                .document
                .session()
                .project()
                .sheet(id)
                .is_none_or(|s| s.placement.as_ref().map(|p| p.view) != view)
        {
            return Err(BridgeError::new(
                "sheet",
                "The captured sheet is missing or has a different drawing view",
            ));
        }
        if let Some(index) = ctx.route_segment {
            let route = match selection.iter().next().filter(|_| selection.len() == 1) {
                Some(ecad_domain::ObjectRef::Route(id)) => {
                    self.document.session().project().drawing().route(*id)
                }
                _ => None,
            };
            if route.is_none_or(|route| {
                Some(route.view) != view || index >= route.points.len().saturating_sub(1)
            }) {
                return Err(BridgeError::new(
                    "selection",
                    "The selected wire section is unavailable",
                ));
            }
        }
        let route_segments = ctx
            .route_segments
            .into_iter()
            .map(|(id, indices)| id.parse().map(|id| (id, indices)))
            .collect::<Result<std::collections::BTreeMap<ecad_domain::RouteId, _>, _>>()
            .map_err(|e| BridgeError::new("selection", e))?;
        let cable_segments = ctx
            .cable_segments
            .into_iter()
            .map(|(id, indices)| id.parse().map(|id| (id, indices)))
            .collect::<Result<std::collections::BTreeMap<ecad_domain::CableId, _>, _>>()
            .map_err(|e| BridgeError::new("selection", e))?;
        if !route_segments.is_empty() || !cable_segments.is_empty() {
            if ctx.route_segment.is_some() {
                return Err(BridgeError::new(
                    "selection",
                    "Choose either a cut section or a span group",
                ));
            }
            let c = ActionContext {
                selection: selection.clone(),
                view,
                route_segments: route_segments.clone(),
                cable_segments: cable_segments.clone(),
                ..ActionContext::default()
            };
            validate_connection_segments(self.document.session().project(), &c)
                .map_err(|e| BridgeError::new("selection", e))?;
        }
        let focus = match ctx.focus.as_str() {
            "canvas" => ActionFocus::Canvas,
            "tree" => ActionFocus::ProjectTree,
            "text" => ActionFocus::TextInput,
            "inspector" => ActionFocus::Inspector,
            "modal" => ActionFocus::Modal,
            "workspace" => ActionFocus::Workspace,
            _ => return Err(BridgeError::new("focus", "Unknown input focus")),
        };
        Ok(ActionContext {
            revision: Some(self.document.session().revision()),
            selection,
            route_segment: ctx.route_segment,
            route_segments,
            cable_segments,
            view,
            sheet,
            sheet_folder: ctx.sheet_folder,
            sheet_document: ctx
                .sheet_document
                .map(|id| id.parse())
                .transpose()
                .map_err(|e| BridgeError::new("sheet", e))?,
            focus,
            tool_active: self.has_active_tools(),
            ..ActionContext::default()
        })
    }
}
