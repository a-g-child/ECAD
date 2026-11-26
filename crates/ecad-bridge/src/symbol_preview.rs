//! Closed definition-local gesture previews validate captured selections and retain exact commands.
use super::*;
impl DesktopBridge {
    pub(crate) fn symbol_preview(
        &mut self,
        captured: serde_json::Value,
        mut value: serde_json::Value,
    ) -> Result<Response, BridgeError> {
        let context = self.context(captured)?;
        if !context.symbol_editor {
            return Err(BridgeError::new(
                "symbol",
                "Choose the active symbol editor",
            ));
        }
        if !self.symbols.current.gesture {
            return Err(BridgeError::new("symbol", "No active symbol gesture"));
        }
        self.symbols.current.preview = None;
        self.symbols.serial = self
            .symbols
            .serial
            .checked_add(1)
            .ok_or_else(|| BridgeError::new("symbol", "Preview identity exhausted"))?;
        let relation = crate::line_snap::LineSnap::take(&mut value)?;
        let raw_end = value.get("end").cloned();
        let mut edit = crate::grid_edit::resolve(value)?;
        let draft = self.symbols.current.draft.as_ref().expect("active draft");
        let mut line_snap = None;
        if let Some(mode) = relation
            && edit["kind"] == "primitive"
            && edit["primitive"] == "line"
        {
            let read = |v: serde_json::Value| {
                point(serde_json::from_value(v).map_err(|e| BridgeError::new("coordinate", e))?)
            };
            if let Some(hit) = mode.symbol(
                draft.body(),
                read(edit["start"].clone())?,
                read(raw_end.unwrap_or_default())?,
            )? {
                edit["end"] = serde_json::json!([hit.x.to_string(), hit.y.to_string()]);
                line_snap = Some((mode.label(), [hit.x.to_string(), hit.y.to_string()]));
            }
        }
        let line_points = if (edit["kind"] == "primitive" && edit["primitive"] == "line")
            || edit["kind"] == "polygon"
        {
            if let Some(locks) = crate::line_dimensions::LineDimensions::take(&mut edit)? {
                let before = edit["end"].clone();
                locks.apply(&mut edit)?;
                if before != edit["end"] {
                    line_snap = None;
                }
            }
            Some(
                serde_json::from_value(serde_json::json!([edit["start"], edit["end"]]))
                    .map_err(|e| BridgeError::new("line", e))?,
            )
        } else {
            None
        };
        let command = parse(edit, &context, draft)?;
        let target_matches = match &command {
            SymbolDraftCommand::Primitive(..)
            | SymbolDraftCommand::AddPin(_)
            | SymbolDraftCommand::InsertArtwork(_)
            | SymbolDraftCommand::Move(..)
            | SymbolDraftCommand::Layout(..) => true,
            SymbolDraftCommand::Artwork(a) => symbol_elements(
                &context,
                self.symbols.current.draft.as_ref().expect("draft"),
            )
            .is_ok_and(|s| s.contains(&SymbolElement::Artwork(a.id))),
            SymbolDraftCommand::PinPresentation(id, _) => symbol_elements(
                &context,
                self.symbols.current.draft.as_ref().expect("draft"),
            )
            .is_ok_and(|s| s.contains(&SymbolElement::Pin(*id))),
            SymbolDraftCommand::Pin(id, _) => {
                context.symbol_selection == Some(SymbolSelection::Pin(*id))
            }
            SymbolDraftCommand::Path(index, _) => {
                context.symbol_selection == Some(SymbolSelection::Path(*index))
            }
            _ => false,
        };
        if !target_matches {
            return Err(BridgeError::new(
                "symbol",
                "Preview a primitive or the captured selected pin/path",
            ));
        }
        let draft = self
            .symbols
            .current
            .draft
            .as_ref()
            .ok_or_else(|| BridgeError::new("symbol", "No symbol draft"))?;
        let candidate = draft
            .preview(command.clone())
            .map_err(|e| BridgeError::new("symbol", e))?;
        let token = format!(
            "symbol-primitive:{}:{}:{}",
            draft.revision().epoch().get(),
            draft.revision().get(),
            self.symbols.serial
        );
        self.symbols.current.preview = Some((token.clone(), context, command));
        Ok(Response {
            symbol_primitive: Some(SymbolPrimitiveRow {
                token,
                line_snap,
                line_points,
                pins: candidate
                    .pins()
                    .map(|p| {
                        (
                            p.id.to_string(),
                            [p.position.x.to_string(), p.position.y.to_string()],
                        )
                    })
                    .collect(),
                artwork: crate::symbol_artwork::rows(&candidate),
                pin_rows: crate::symbol_artwork::pins(&candidate),
                strokes: candidate
                    .strokes()
                    .iter()
                    .map(|s| {
                        s.iter()
                            .map(|p| [p.x.to_string(), p.y.to_string()])
                            .collect()
                    })
                    .collect(),
            }),
            ..Response::default()
        })
    }
    pub(crate) fn commit_symbol_primitive(
        &mut self,
        token: String,
        input: String,
    ) -> Result<Response, BridgeError> {
        let (valid, context, command) = self
            .symbols
            .current
            .preview
            .as_ref()
            .ok_or_else(|| BridgeError::new("symbol", "No valid symbol geometry"))?;
        if *valid != token {
            return Err(BridgeError::new("symbol", "Symbol preview was superseded"));
        }
        let invocation = ActionInvocation {
            input_id: crate::controller::input_id(&input)?,
            action: ActionId::new("symbol.apply").expect("registered"),
            source: InvocationSource::Toolbar,
            repeat: false,
            context: context.clone(),
            parameters: ActionParameters::SymbolEdit(command.clone()),
        };
        self.symbols.current.preview = None;
        self.invoke(invocation)
    }
}
#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct SymbolPrimitiveRow {
    pub token: String,
    pub line_points: Option<[[String; 2]; 2]>,
    pub line_snap: Option<(&'static str, [String; 2])>,
    pub strokes: Vec<Vec<[String; 2]>>,
    pub pins: std::collections::BTreeMap<String, [String; 2]>,
    pub artwork: Vec<crate::symbol_artwork::ArtworkRow>,
    pub pin_rows: Vec<crate::symbol_workspace::SymbolPinRow>,
}
