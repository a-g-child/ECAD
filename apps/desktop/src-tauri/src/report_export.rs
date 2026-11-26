//! Native destination consent followed by revision-checked CSV output under the host lock.
use crate::{Host, error, library_window};
use ecad_bridge::{BridgeError, WindowReply};
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
pub(crate) async fn choose_wire_list(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    client: String,
    token: String,
) -> Result<WindowReply, BridgeError> {
    library_window::main_only(&window)?;
    let filename = app
        .state::<Host>()
        .0
        .lock()
        .map_err(error)?
        .wire_list_export_filename(&client, &token)?;
    let picker = app.clone();
    let parent = window.clone();
    let path = tauri::async_runtime::spawn_blocking(move || {
        picker
            .dialog()
            .file()
            .set_parent(&parent)
            .add_filter(
                if filename == "cable-structure.csv" {
                    "Cable structure CSV"
                } else if filename == "terminal-bridges.csv" {
                    "Terminal bridges CSV"
                } else if filename == "device-inventory.csv" {
                    "Device inventory CSV"
                } else {
                    "Wire list CSV"
                },
                &["csv"],
            )
            .set_file_name(filename)
            .blocking_save_file()
    })
    .await
    .map_err(error)?;
    let path = path.map(|p| p.into_path().map_err(error)).transpose()?;
    app.state::<Host>()
        .0
        .lock()
        .map_err(error)?
        .complete_wire_list_export(&client, &token, path.as_deref())
}
