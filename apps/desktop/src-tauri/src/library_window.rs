//! Native library window lifecycle and IPC; all document work stays in the shared bridge.
use crate::{Host, error};
use ecad_bridge::{BridgeError, LibraryWindowState, WindowRole};
use serde_json::Value;
use tauri::{Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const MAPPING: &str = "symbol-part-mapping";
pub const LABEL: &str = "symbol-library";
pub const MANUFACTURER: &str = "manufacturer-library";
pub const TEMPLATE: &str = "template-library";
pub const CABLE: &str = "cable-library";
pub fn role(window: &WebviewWindow) -> Result<WindowRole, BridgeError> {
    match window.label() {
        "main" => Ok(WindowRole::Main),
        MAPPING => Ok(WindowRole::SymbolPartMapping),
        MANUFACTURER => Ok(WindowRole::ManufacturerLibrary),
        TEMPLATE => Ok(WindowRole::TemplateLibrary),
        CABLE => Ok(WindowRole::CableLibrary),
        LABEL => Ok(WindowRole::SymbolLibrary),
        _ => Err(error("Unknown workspace window")),
    }
}
pub fn main_only(window: &WebviewWindow) -> Result<(), BridgeError> {
    if role(window)? != WindowRole::Main {
        return Err(error("This operation belongs to the main workspace"));
    }
    Ok(())
}
pub fn refresh(app: &tauri::AppHandle, sequence: &str) {
    let _ = app.emit_to(MAPPING, "ecad:library-refresh", sequence);
    let _ = app.emit_to(MANUFACTURER, "ecad:library-refresh", sequence);
    let _ = app.emit_to(TEMPLATE, "ecad:library-refresh", sequence);
    let _ = app.emit_to(CABLE, "ecad:library-refresh", sequence);
    let _ = app.emit_to(LABEL, "ecad:library-refresh", sequence);
}
#[tauri::command]
pub async fn library_context(
    window: WebviewWindow,
    context: Value,
    client: String,
    blocked: bool,
    state: tauri::State<'_, Host>,
) -> Result<(), BridgeError> {
    main_only(&window)?;
    let mut host = state.0.lock().map_err(error)?;
    host.validate_client(WindowRole::Main, &client)?;
    host.set_context(context, blocked)?;
    refresh(window.app_handle(), &host.sequence());
    Ok(())
}
#[tauri::command]
pub async fn library_state(
    window: WebviewWindow,
    state: tauri::State<'_, Host>,
) -> Result<LibraryWindowState, BridgeError> {
    let host = state.0.lock().map_err(error)?;
    match role(&window)? {
        WindowRole::SymbolPartMapping => Ok(host.mapping_window_state()),
        WindowRole::SymbolLibrary | WindowRole::TemplateLibrary => Ok(host.library_state()),
        WindowRole::ManufacturerLibrary => Ok(host.manufacturer_window_state()),
        WindowRole::CableLibrary => Ok(host.cable_window_state()),
        WindowRole::Main => Err(error("Library state belongs to a library window")),
    }
}
#[tauri::command]
pub async fn open_symbol_library(
    window: WebviewWindow,
    context: Value,
    client: String,
    publish: bool,
    placing: Option<bool>,
    state: tauri::State<'_, Host>,
) -> Result<(), BridgeError> {
    main_only(&window)?;
    {
        let mut host = state.0.lock().map_err(error)?;
        host.validate_client(WindowRole::Main, &client)?;
        host.set_context(context, false)?;
        host.open_library(publish, placing.unwrap_or(false))?;
    }
    show_library(&window, LABEL, "Symbol", &state)
}
#[tauri::command]
pub async fn template_library_preview(
    window: WebviewWindow,
    key: String,
    state: tauri::State<'_, Host>,
) -> Result<Value, BridgeError> {
    if role(&window)? != WindowRole::TemplateLibrary {
        return Err(error("Select a template in its library"));
    }
    state
        .0
        .lock()
        .map_err(error)?
        .controller()
        .template_library_preview(&key)
}
#[tauri::command]
pub async fn open_template_library(
    window: WebviewWindow,
    client: String,
    state: tauri::State<'_, Host>,
) -> Result<(), BridgeError> {
    main_only(&window)?;
    state
        .0
        .lock()
        .map_err(error)?
        .validate_client(WindowRole::Main, &client)?;
    show_library(&window, TEMPLATE, "Drawing template", &state)
}
#[tauri::command]
pub async fn open_cable_library(
    window: WebviewWindow,
    context: Value,
    client: String,
    create: bool,
    state: tauri::State<'_, Host>,
) -> Result<(), BridgeError> {
    main_only(&window)?;
    {
        let mut host = state.0.lock().map_err(error)?;
        host.validate_client(WindowRole::Main, &client)?;
        host.set_context(context, false)?;
        host.open_cable_library(create)?;
    }
    show_library(&window, CABLE, "Cable", &state)
}
#[tauri::command]
pub async fn open_manufacturer_library(
    window: WebviewWindow,
    context: Value,
    client: String,
    state: tauri::State<'_, Host>,
) -> Result<(), BridgeError> {
    main_only(&window)?;
    {
        let mut host = state.0.lock().map_err(error)?;
        host.validate_client(WindowRole::Main, &client)?;
        host.set_context(context, false)?;
        host.open_manufacturer_library()?;
    }
    show_library(&window, MANUFACTURER, "Manufacturer parts", &state)
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MappingSource {
    symbol: Option<String>,
    part: Option<String>,
}
#[tauri::command]
pub async fn open_symbol_part_mapping(
    window: WebviewWindow,
    source: MappingSource,
    client: String,
    state: tauri::State<'_, Host>,
) -> Result<(), BridgeError> {
    let caller = role(&window)?;
    if !matches!(
        caller,
        WindowRole::Main | WindowRole::ManufacturerLibrary | WindowRole::SymbolLibrary
    ) {
        return Err(error("Open mappings from a source library or workspace"));
    }
    {
        let mut host = state.0.lock().map_err(error)?;
        host.validate_client(caller, &client)?;
        if (caller == WindowRole::ManufacturerLibrary && source.part.is_none())
            || (caller == WindowRole::SymbolLibrary && source.symbol.is_none())
        {
            return Err(error(
                "Select a published source revision before opening its mapping",
            ));
        }
        host.open_mapping(source.symbol, source.part)?;
    }
    show_library(&window, MAPPING, "Symbol / part mapping", &state)
}
fn show_library(
    window: &WebviewWindow,
    label: &str,
    title: &str,
    state: &Host,
) -> Result<(), BridgeError> {
    let app = window.app_handle();
    let library = if let Some(existing) = app.get_webview_window(label) {
        existing
    } else {
        let builder =
            WebviewWindowBuilder::new(app, label, WebviewUrl::App(format!("{label}.html").into()))
                .title(format!("ŒCAD — {title} library"))
                .inner_size(1200.0, 780.0)
                .min_inner_size(900.0, 600.0)
                .disable_drag_drop_handler();
        let builder = super::window_bounds::restore(app, label, builder);
        builder.build().map_err(error)?
    };
    library.show().map_err(error)?;
    library.set_focus().map_err(error)?;
    refresh(app, &state.0.lock().map_err(error)?.sequence());
    Ok(())
}
#[tauri::command]
pub async fn close_library_window(window: WebviewWindow) -> Result<(), BridgeError> {
    if role(&window)? == WindowRole::Main {
        return Err(error("Only the library can close itself"));
    }
    window.close().map_err(error)
}
pub fn event(window: &tauri::Window, event: &tauri::WindowEvent) {
    match event {
        tauri::WindowEvent::CloseRequested { api, .. } => {
            let pending = window
                .state::<Host>()
                .0
                .lock()
                .map(|h| {
                    if window.label() == TEMPLATE {
                        false // Drafts and pending fields belong to the main template editor.
                    } else if window.label() == MAPPING {
                        h.mapping_pending()
                    } else if window.label() == MANUFACTURER {
                        h.manufacturer_pending()
                    } else if window.label() == CABLE {
                        h.cable_pending()
                    } else {
                        h.library_pending()
                    }
                })
                .unwrap_or(true);
            if pending {
                api.prevent_close();
                let _ = window.emit(
                    "ecad:close-blocked",
                    "Save or revert pending library fields before closing the library",
                );
            }
        }
        tauri::WindowEvent::Moved(_) | tauri::WindowEvent::Resized(_) => {
            super::window_bounds::save(window)
        }
        _ => {}
    }
}
