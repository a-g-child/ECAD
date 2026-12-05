//! Window roles, captured workspace destinations and globally allocated desktop inputs.
//! Tauri supplies the authenticated role; callers cannot obtain a second document controller.
use crate::{
    BridgeError, CableLibraryRequest, DesktopBridge, ManufacturerLibraryRequest, Request, Response,
    SymbolLibraryRequest,
};
use serde::Serialize;
use serde_json::Value;

/// Authenticated desktop webview role, supplied by the host rather than request JSON.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowRole {
    /// Owns project/editor interaction and native file choosers.
    Main,
    /// Only browses/operates the symbol catalogue and requests explicit main-window handoffs.
    SymbolLibrary,
    /// Operates the cable catalogue and hands project cable creation back to the main window.
    CableLibrary,
    /// Operates reusable manufacturer declarations and explicitly imports into the captured project.
    ManufacturerLibrary,
    /// Edits structural symbol-to-part links, never the document directly.
    SymbolPartMapping,
    /// Browses saved drawing templates and hands selected drafts to the template editor.
    TemplateLibrary,
}
/// Ordered native reply. Sequence numbers are exact strings across IPC.
#[derive(Clone, Debug, Serialize)]
pub struct WindowReply {
    /// Host operation order; stale projections must not replace newer ones.
    pub sequence: String,
    /// Normal bridge response, including closed preview tokens allocated by the host.
    pub reply: Response,
    /// Captured destination for a Place handoff, never a later unrelated sheet.
    pub destination: Option<Value>,
    #[serde(skip)]
    refresh: bool,
}
impl WindowReply {
    /// Whether other windows should refresh their read projections.
    pub fn changes_projection(&self) -> bool {
        self.refresh
    }
    /// Whether this reply needs reconciliation/effects in the main workspace.
    pub fn updates_workspace(&self) -> bool {
        self.reply.snapshot.is_some() || self.reply.request.is_some()
    }
}
/// Read state for the detached browser; reading never activates a main editor.
#[derive(Clone, Debug, Serialize)]
pub struct LibraryWindowState {
    /// Host operation order.
    pub sequence: String,
    /// Valid captured main context; absent while it is stale or the main window is busy.
    pub context: Option<Value>,
    /// Main document/editor projection, without any main frontend state duplication.
    pub reply: Response,
    /// Incremented on explicit Open requests so an existing window can enter publication mode.
    pub opening: String,
    /// Whether this opening requests publication of the current symbol draft.
    pub publish: bool,
    /// Activate a result to place it onto the destination sheet.
    pub placing: bool,
    /// Enter a new cable type on this explicit opening.
    pub new_cable: bool,
    /// Exact source preselected by an explicit mapping-window opening.
    pub mapping_symbol: Option<String>,
    /// Exact manufacturer preselected by an explicit mapping-window opening.
    pub mapping_part: Option<String>,
}
/// Single document owner shared by native webviews, with role-scoped replay detection.
pub struct WindowBridge {
    bridge: DesktopBridge,
    client_inputs: [u64; 6],
    client_sessions: [u64; 6],
    sequence: u64,
    context: Option<Value>,
    blocked: bool,
    mapping_symbol: Option<String>,
    mapping_part: Option<String>,
    mapping_opening: u64,
    manufacturer_opening: u64,
    cable_opening: u64,
    new_cable: bool,
    opening: u64,
    publish: bool,
    placing: bool,
}
impl WindowBridge {
    /// Wrap an already configured controller without loading another project.
    pub fn new(bridge: DesktopBridge) -> Self {
        Self {
            bridge,
            client_inputs: [0; 6],
            client_sessions: [0; 6],
            sequence: 0,
            context: None,
            blocked: false,
            mapping_symbol: None,
            mapping_part: None,
            mapping_opening: 0,
            manufacturer_opening: 0,
            cable_opening: 0,
            new_cable: false,
            opening: 0,
            publish: false,
            placing: false,
        }
    }
    /// Register a newly loaded webview, invalidating queued requests from its previous page.
    /// # Errors
    /// Reports session counter exhaustion without resetting another role's replay state.
    pub fn connect(&mut self, role: WindowRole) -> Result<String, BridgeError> {
        let index = role as usize;
        let session = self.client_sessions[index]
            .checked_add(1)
            .ok_or_else(|| error("Window session counter exhausted"))?;
        self.client_sessions[index] = session;
        self.client_inputs[index] = 0;
        if role == WindowRole::Main {
            self.context = None;
            self.blocked = true;
        }
        Ok(session.to_string())
    }
    /// Check an authenticated webview page identity before accepting delayed host commands.
    /// # Errors
    /// Rejects messages from an unloaded or superseded frontend page.
    pub fn validate_client(&self, role: WindowRole, session: &str) -> Result<(), BridgeError> {
        let index = role as usize;
        if self.client_sessions[index] == 0 || session != self.client_sessions[index].to_string() {
            return Err(BridgeError::new(
                "replayed",
                "This window page was replaced. Reload its current state",
            ));
        }
        Ok(())
    }
    /// Current native operation order without rebuilding document projections.
    pub fn sequence(&self) -> String {
        self.sequence.to_string()
    }
    /// Read the authoritative document for native lifecycle checks.
    pub fn controller(&self) -> &DesktopBridge {
        &self.bridge
    }
    /// Configure/open/save the same controller behind native lifecycle guards.
    pub fn controller_mut(&mut self) -> &mut DesktopBridge {
        &mut self.bridge
    }
    /// Whether closing only the library window would discard pending library fields.
    pub fn library_pending(&self) -> bool {
        self.bridge.symbol_library.pending
    }
    /// Capture the main frontend's explicit destination after successful reconciliation.
    /// # Errors
    /// Rejects stale/invalid document and editor identities without replacing the capture.
    pub fn set_context(&mut self, context: Value, blocked: bool) -> Result<(), BridgeError> {
        self.bridge.context(context.clone())?;
        self.context = Some(context);
        self.blocked = blocked;
        self.advance()?;
        Ok(())
    }
    /// Start/focus one browser opening; preserve unsaved fields instead of replacing them.
    /// # Errors
    /// Rejects a publication-mode switch while library fields are pending.
    pub fn open_library(&mut self, publish: bool, placing: bool) -> Result<(), BridgeError> {
        if publish && self.library_pending() {
            return Err(error(
                "Save or revert pending library fields before publishing a draft",
            ));
        }
        self.opening = self
            .opening
            .checked_add(1)
            .ok_or_else(|| error("Window opening counter exhausted"))?;
        self.publish = publish;
        self.placing = placing;
        self.advance()?;
        Ok(())
    }
    /// Read the current browser state without modifying editor activation or history.
    pub fn library_state(&self) -> LibraryWindowState {
        LibraryWindowState {
            sequence: self.sequence.to_string(),
            context: self
                .context
                .as_ref()
                .filter(|c| !self.blocked && self.bridge.context((*c).clone()).is_ok())
                .cloned(),
            reply: self.bridge.snapshot(),
            opening: self.opening.to_string(),
            publish: self.publish,
            placing: self.placing,
            new_cable: false,
            mapping_symbol: None,
            mapping_part: None,
        }
    }
    /// Whether the cable catalogue has uncommitted fields.
    pub fn cable_pending(&self) -> bool {
        self.bridge.cable_library.pending
    }
    /// Record a cable-window opening without disturbing the symbol browser.
    /// # Errors
    /// Rejects replacing pending edits or exhausting the host sequence.
    pub fn open_cable_library(&mut self, create: bool) -> Result<(), BridgeError> {
        if create && self.cable_pending() {
            return Err(error("Save or revert pending cable fields first"));
        }
        self.cable_opening = self
            .cable_opening
            .checked_add(1)
            .ok_or_else(|| error("Window opening counter exhausted"))?;
        self.new_cable = create;
        self.advance()
    }
    /// Capture the shared workspace destination and cable-specific opening intent.
    pub fn cable_window_state(&self) -> LibraryWindowState {
        LibraryWindowState {
            opening: self.cable_opening.to_string(),
            new_cable: self.new_cable,
            publish: false,
            placing: false,
            ..self.library_state()
        }
    }
    /// Whether closing the manufacturer window would discard unpublished fields.
    pub fn manufacturer_pending(&self) -> bool {
        self.bridge.manufacturer_library.pending
    }
    /// Focus/open the manufacturer catalogue without replacing its pending fields.
    /// # Errors
    /// Reports exhaustion of the opening or host operation counters.
    pub fn open_manufacturer_library(&mut self) -> Result<(), BridgeError> {
        self.manufacturer_opening = self
            .manufacturer_opening
            .checked_add(1)
            .ok_or_else(|| error("Window opening counter exhausted"))?;
        self.advance()
    }
    /// Read the manufacturer window's opening and current captured main context.
    pub fn manufacturer_window_state(&self) -> LibraryWindowState {
        LibraryWindowState {
            opening: self.manufacturer_opening.to_string(),
            new_cable: false,
            publish: false,
            placing: false,
            ..self.library_state()
        }
    }
    /// Whether closing the mapper would discard unfinished links or defaults.
    pub fn mapping_pending(&self) -> bool {
        self.bridge.manufacturer_library.mapping_pending
    }
    /// Open or refocus the mapper, preserving a pending mapping instead of replacing it.
    /// # Errors
    /// Unsaved source catalogue fields and invalid references reject.
    pub fn open_mapping(
        &mut self,
        symbol: Option<String>,
        part: Option<String>,
    ) -> Result<(), BridgeError> {
        if self.mapping_pending() {
            return Ok(());
        }
        if self.manufacturer_pending() || self.library_pending() {
            return Err(error("Save or revert library fields before mapping"));
        }
        if let Some(s) = &symbol {
            self.bridge.mapping_symbol(s)?;
        }
        self.bridge.load_manufacturer_library(false)?;
        if let Some(p) = &part {
            let reference = crate::manufacturer_part_values::reference(p)?;
            if self
                .bridge
                .manufacturer_library_catalog()
                .part(reference)
                .is_none()
            {
                return Err(error("Publish this manufacturer part before mapping it"));
            }
        }
        self.mapping_symbol = symbol;
        self.mapping_part = part;
        self.mapping_opening = self
            .mapping_opening
            .checked_add(1)
            .ok_or_else(|| error("Mapping opening counter exhausted"))?;
        self.advance()
    }
    /// Current mapper selection and the shared captured workspace context.
    pub fn mapping_window_state(&self) -> LibraryWindowState {
        LibraryWindowState {
            opening: self.mapping_opening.to_string(),
            mapping_symbol: self.mapping_symbol.clone(),
            mapping_part: self.mapping_part.clone(),
            ..self.library_state()
        }
    }
    /// Validate role/captured destination and allocate inputs inside the host's single lock.
    ///
    /// Frontend input numbers detect repeated delivery per webview; the host replaces them
    /// with its global input number before normal core dispatch. Preview tokens are returned
    /// from that dispatch and remain opaque to callers. Reloaded clients resync from snapshots.
    /// # Errors
    /// Rejects role violations, repeated client inputs, stale destinations and normal bridge
    /// validation/IO failures. No role can execute another window's arbitrary requests.
    pub fn dispatch(
        &mut self,
        role: WindowRole,
        session: &str,
        mut value: Value,
    ) -> Result<WindowReply, BridgeError> {
        self.validate_client(role, session)?;
        let request: Request =
            serde_json::from_value(value.clone()).map_err(|e| error(e.to_string()))?;
        let mut destination = None;
        if role == WindowRole::SymbolLibrary {
            match &request {
                Request::SymbolLibrary {
                    request:
                        SymbolLibraryRequest::Mutate {
                            context, action, ..
                        },
                } => {
                    if self.blocked || self.context.as_ref() != Some(context) {
                        return Err(error(
                            "The workspace destination changed or is busy. Refresh and try again",
                        ));
                    }
                    if action == "library.symbols.place" {
                        destination = Some(context.clone());
                    }
                }
                Request::ManufacturerLibrary {
                    request:
                        ManufacturerLibraryRequest::Mutate {
                            context,
                            action,
                            values,
                            ..
                        },
                } if action == "library.manufacturer_parts.save_mapping"
                    && values.get("kind").and_then(Value::as_str) == Some("mapping") =>
                {
                    if self.blocked || self.context.as_ref() != Some(context) {
                        return Err(error(
                            "The workspace destination changed or is busy. Refresh and try again",
                        ));
                    }
                }
                Request::SymbolLibrary { .. }
                | Request::ManufacturerLibrary {
                    request: ManufacturerLibraryRequest::Query {},
                } => {}
                _ => {
                    return Err(error(
                        "The symbol library window cannot operate the project directly",
                    ));
                }
            }
        }
        if role == WindowRole::TemplateLibrary {
            match &request {
                Request::TemplateOperation {
                    context,
                    action,
                    source,
                    values: None,
                    ..
                } if self.bridge.templates.active
                    && !self.blocked
                    && self.context.as_ref() == Some(context)
                    && matches!(
                        (action.as_str(), source.is_some()),
                        ("template.new", false)
                            | (
                                "template.open" | "template.duplicate" | "template.library.delete",
                                true
                            )
                    ) => {}
                _ => {
                    return Err(error(
                        "The template editor is busy or changed. Reopen Drawing templates and try again",
                    ));
                }
            }
        }
        if role == WindowRole::CableLibrary {
            match &request {
                Request::CableLibrary {
                    request:
                        CableLibraryRequest::Mutate {
                            context, action, ..
                        },
                } => {
                    if self.blocked || self.context.as_ref() != Some(context) {
                        return Err(error(
                            "The workspace destination changed or is busy. Try again when it is ready",
                        ));
                    }
                    if action == "library.cables.use" {
                        destination = Some(context.clone());
                    }
                }
                Request::CableLibrary { .. } | Request::ImportPicture { .. } => {}
                _ => {
                    return Err(error(
                        "The cable library window cannot operate the project directly",
                    ));
                }
            }
        }
        if role == WindowRole::ManufacturerLibrary {
            match &request {
                Request::ManufacturerLibrary {
                    request: ManufacturerLibraryRequest::Mutate { context, .. },
                } => {
                    if self.blocked || self.context.as_ref() != Some(context) {
                        return Err(error(
                            "The workspace destination changed or is busy. Refresh and try again",
                        ));
                    }
                }
                Request::ManufacturerLibrary { .. }
                | Request::ImportPicture { .. }
                | Request::SymbolLibrary {
                    request: SymbolLibraryRequest::Query {},
                } => {}
                _ => {
                    return Err(error(
                        "The manufacturer library window cannot operate the project directly",
                    ));
                }
            }
        }
        if role == WindowRole::SymbolPartMapping
            && !matches!(
                &request,
                Request::SymbolLibrary {
                    request: SymbolLibraryRequest::Query {}
                } | Request::ManufacturerLibrary {
                    request: ManufacturerLibraryRequest::Query {}
                        | ManufacturerLibraryRequest::MappingPending { .. }
                } | Request::Snapshot {}
            )
            && !matches!(&request, Request::ManufacturerLibrary { request: ManufacturerLibraryRequest::Mutate { action, .. } } if action == "library.manufacturer_parts.save_mapping")
        {
            return Err(error(
                "The mapping window can only read sources and save structural mappings",
            ));
        }
        let slot = if value.get("input").is_some() {
            value.get_mut("input")
        } else {
            value.get_mut("request").and_then(|r| r.get_mut("input"))
        };
        if let Some(slot) = slot {
            let local = slot
                .as_str()
                .and_then(|s| s.parse::<u64>().ok())
                .filter(|v| *v > 0)
                .ok_or_else(|| error("Invalid window input identity"))?;
            let index = role as usize;
            if local <= self.client_inputs[index] {
                return Err(BridgeError::new(
                    "replayed",
                    "Window input was already handled",
                ));
            }
            self.client_inputs[index] = local;
            *slot = Value::String(
                self.bridge
                    .last_input
                    .checked_add(1)
                    .ok_or_else(|| error("Host input counter exhausted"))?
                    .to_string(),
            );
        }
        let request = serde_json::from_value(value).map_err(|e| error(e.to_string()))?;
        let query = matches!(
            &request,
            Request::SymbolLibrary {
                request: SymbolLibraryRequest::Query {}
            } | Request::CableLibrary {
                request: CableLibraryRequest::Query {}
            } | Request::ManufacturerLibrary {
                request: ManufacturerLibraryRequest::Query {}
            }
        );
        let pending = matches!(
            &request,
            Request::TemplatePending { .. }
                | Request::ManufacturerLibrary {
                    request: ManufacturerLibraryRequest::Pending { .. }
                        | ManufacturerLibraryRequest::MappingPending { .. }
                }
                | Request::CableLibrary {
                    request: CableLibraryRequest::Pending { .. }
                }
                | Request::SymbolLibrary {
                    request: SymbolLibraryRequest::Pending { .. }
                }
        );
        let reply = self.bridge.handle(request)?;
        let refresh = !query
            && (pending
                || reply.snapshot.is_some()
                || reply.symbol_library.is_some()
                || reply.cable_library.is_some()
                || reply.manufacturer_library.is_some());
        self.advance()?;
        Ok(WindowReply {
            sequence: self.sequence.to_string(),
            reply,
            destination,
            refresh,
        })
    }
    /// Order a native file-chooser result from this same locked controller.
    /// # Errors
    /// Reports host sequence exhaustion; callers must retain the controller on failure.
    pub fn lifecycle_reply(&mut self, reply: Response) -> Result<WindowReply, BridgeError> {
        self.advance()?;
        Ok(WindowReply {
            sequence: self.sequence.to_string(),
            reply,
            destination: None,
            refresh: true,
        })
    }
    fn advance(&mut self) -> Result<(), BridgeError> {
        self.sequence = self
            .sequence
            .checked_add(1)
            .ok_or_else(|| error("Window sequence exhausted"))?;
        Ok(())
    }
}
fn error(message: impl ToString) -> BridgeError {
    BridgeError::new("window", message.to_string())
}
