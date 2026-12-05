//! New typed pages are drafts; a fresh schematic view is inserted only with the reviewed sheet.
use crate::{
    controller::DesktopBridge,
    dto::{BridgeError, Response},
    sheets::SheetRow,
};
use ecad_domain::*;
impl DesktopBridge {
    pub(crate) fn insert_page_copy(
        &mut self,
        context: ecad_app::ActionContext,
        paste: bool,
    ) -> Result<Response, BridgeError> {
        let project = self.document.session().project();
        let clip = if paste {
            self.document.session().copied_page().cloned()
        } else {
            context
                .sheet
                .and_then(|id| ecad_app::CopiedPage::capture(project, id))
        }
        .ok_or_else(|| BridgeError::new("sheet", "Copy a sheet first"))?;
        let (owner, index) = if let Some(sheet) = context.sheet {
            let (owner, index) = project
                .document_sheet_position(sheet)
                .map_err(|e| BridgeError::new("sheet", e))?;
            (owner, index + 1)
        } else {
            let owner = context.sheet_document.unwrap_or(
                project
                    .drawing_documents()
                    .first()
                    .expect("initial document")
                    .id,
            );
            (
                owner,
                project
                    .sheets_in_document(owner)
                    .map_err(|e| BridgeError::new("sheet", e))?
                    .len(),
            )
        };
        let id = ecad_adapters::RandomIds::sheet().map_err(|e| BridgeError::new("sheet", e))?;
        let mut sheet = clip.sheet;
        let default = project
            .drawing_document(owner)
            .expect("validated owner")
            .default_template;
        if sheet.template.is_none()
            && project
                .sheet_template_pin(&sheet, default)
                .map(SheetTemplate::Saved)
                .unwrap_or(default)
                != clip.template
        {
            sheet.template = Some(clip.template);
            sheet.inherited_variant = None;
        }
        if paste {
            sheet.folder = context
                .sheet
                .and_then(|id| project.sheet(id))
                .map(|s| s.folder.clone())
                .or(context.sheet_folder)
                .unwrap_or_default();
        }
        sheet.id = id;
        sheet.title = format!("{} (copy)", sheet.title);
        sheet.number = next_sheet_number(project);
        let mut commands = vec![ecad_app::Command::Sheet(
            ecad_app::SheetCommand::InsertInDocument {
                sheet,
                document: owner,
                index,
            },
        )];
        if let Some(layout) = clip.hierarchy {
            commands.push(ecad_app::Command::HierarchyDrawings(
                [(id, Some(layout))].into(),
            ));
        }
        let mut allocated = std::collections::BTreeSet::new();
        for original in clip.labels {
            let label_id = ecad_adapters::RandomIds::connection_label()
                .map_err(|e| BridgeError::new("sheet", e))?;
            if project.connection_label(label_id).is_some() || !allocated.insert(label_id) {
                return Err(BridgeError::new(
                    "sheet",
                    "Generated label identity already exists; retry",
                ));
            }
            commands.push(ecad_app::Command::ConnectionLabel {
                id: label_id,
                label: Some(ConnectionLabel {
                    id: label_id,
                    sheet: id,
                    ..original
                }),
            });
        }
        self.document
            .execute_batch(context.revision.expect("document action"), commands)
            .map_err(|e| BridgeError::new("sheet", e))?;
        let mut reply = self.snapshot();
        reply.activate_sheet = Some(id.to_string());
        reply.message = Some(
            if paste {
                "Sheet pasted · one undo operation"
            } else {
                "Sheet duplicated · one undo operation"
            }
            .into(),
        );
        Ok(reply)
    }
    pub(crate) fn new_sheet_draft(
        &mut self,
        context: serde_json::Value,
        kind: Option<String>,
    ) -> Result<Response, BridgeError> {
        self.sheet_tool.preview = None;
        self.sheet_tool.new_view = None;
        let context = self.context(context)?;
        let typed = kind.is_some();
        let kind = kind
            .map(|key| {
                SheetKind::from_key(&key)
                    .ok_or_else(|| BridgeError::new("sheet", "Unknown sheet type"))
            })
            .transpose()?
            .unwrap_or(SheetKind::Schematic);
        let id = ecad_adapters::RandomIds::sheet().map_err(|e| BridgeError::new("sheet", e))?;
        let catalog = self.saved_template_catalog()?;
        let choices = catalog.saved.clone();
        let project = self.document.session().project();
        if project.sheet(id).is_some() {
            return Err(BridgeError::new(
                "sheet",
                "Generated sheet identity already exists; retry",
            ));
        }
        let owner = project
            .drawing_documents()
            .first()
            .expect("initial document")
            .id;
        let number = next_sheet_number(project);
        let title = match kind {
            SheetKind::Schematic => "New schematic",
            SheetKind::Cover => "Cover sheet",
            SheetKind::DrawingList => "Drawing list",
        };
        let template = Some(project.template_defaults().for_kind(kind));
        let view = if typed && kind == SheetKind::Schematic {
            let view =
                ecad_adapters::RandomIds::view().map_err(|e| BridgeError::new("sheet", e))?;
            if project.drawing().view(view).is_some() {
                return Err(BridgeError::new(
                    "sheet",
                    "Generated view identity already exists; retry",
                ));
            }
            self.sheet_tool.new_view = Some((
                id,
                DrawingView {
                    id: view,
                    name: title.into(),
                    overrides: StylePatch::default(),
                },
            ));
            Some(view)
        } else if kind == SheetKind::Schematic {
            context.view
        } else {
            None
        };
        let paper = match template {
            Some(SheetTemplate::Saved(pin)) => project
                .saved_template(pin)
                .map_err(|e| BridgeError::new("template", e))?
                .layout()
                .paper()
                .clone(),
            _ => {
                return Err(BridgeError::new(
                    "template",
                    "Project defaults require a saved template",
                ));
            }
        };
        let sheet = DrawingSheet {
            entries: Default::default(),
            folder: String::new(),
            inherited_variant: None,
            id,
            kind,
            template,
            number,
            title: title.into(),
            paper,
            placement: view.map(|view| SheetViewPlacement {
                view,
                paper_origin: DrawingPoint {
                    x: 20_000,
                    y: 60_000,
                },
                view_origin: DrawingPoint::default(),
                numerator: 1,
                denominator: 1,
            }),
        };
        let mut row = SheetRow::from(&sheet);
        row.document = Some(owner.to_string());
        Ok(Response {
            project_templates: Some(catalog),
            sheet_draft: Some(row),
            sheet_templates: Some(choices),
            ..Response::default()
        })
    }
}

fn next_sheet_number(project: &Project) -> String {
    let used: std::collections::BTreeSet<_> =
        project.sheets().iter().map(|s| s.number.as_str()).collect();
    (1u64..)
        .map(|n| n.to_string())
        .find(|n| !used.contains(n.as_str()))
        .expect("finite sheets")
}
