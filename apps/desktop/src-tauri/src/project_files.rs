//! Deliver project files opened through the desktop shell to the document controller.
use crate::{Host, error, library_window};
use ecad_bridge::BridgeError;
use std::path::Path;
use tauri::{AppHandle, Emitter, Manager, RunEvent};
use tauri_plugin_dialog::DialogExt;

fn open(app: &AppHandle, path: &Path) -> Result<(), BridgeError> {
    let state = app.state::<Host>();
    let mut host = state.0.lock().map_err(error)?;
    if let Some(reason) = host.controller().close_blocker() {
        return Err(error(reason));
    }
    let response = host.controller_mut().open(path)?;
    crate::project_catalogue::remember(app, path);
    let reply = host.lifecycle_reply(response)?;
    app.emit_to("main", "ecad:workspace-reply", &reply)
        .map_err(error)?;
    library_window::refresh(app, &reply.sequence);
    Ok(())
}

pub(super) fn handle_open(app: &AppHandle, event: &RunEvent) {
    #[cfg(target_os = "macos")]
    let paths = match event {
        RunEvent::Opened { urls } => urls
            .iter()
            .filter_map(|url| url.to_file_path().ok())
            .collect::<Vec<_>>(),
        _ => return,
    };
    #[cfg(not(target_os = "macos"))]
    let paths = match event {
        RunEvent::Ready => std::env::args_os()
            .skip(1)
            .map(std::path::PathBuf::from)
            .collect::<Vec<_>>(),
        _ => return,
    };
    let mut projects = paths.iter().filter(|path| {
        path.extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("ecad"))
    });
    let Some(path) = projects.next() else { return };
    let result = if projects.next().is_some() {
        Err(error("Open one ŒCAD project at a time."))
    } else {
        open(app, path)
    };
    if let Err(reason) = result {
        app.dialog()
            .message(reason.message)
            .title("Open ŒCAD project")
            .show(|_| {});
    }
}
