//! Native library window lifecycle and IPC; all document work stays in the shared bridge.
use crate::{Host, error};
use ecad_bridge::{BridgeError, LibraryWindowState, WindowRole};
use serde_json::Value;
use tauri::{Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const LABEL: &str = "symbol-library";
pub const CABLE: &str = "cable-library";
pub fn role(window: &WebviewWindow) -> Result<WindowRole, BridgeError> {
    match window.label() {
        "main" => Ok(WindowRole::Main),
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
        WindowRole::SymbolLibrary => Ok(host.library_state()),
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
                .title(format!("ECAD — {title} library"))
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
                    if window.label() == CABLE {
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
