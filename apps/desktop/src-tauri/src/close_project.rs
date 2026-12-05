//! Review project changes on native close and quit, and consume discard consent once.
use crate::{Host, error, library_window, pick_project_file};
use ecad_bridge::{BridgeError, DesktopBridge};
use serde::Serialize;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

#[derive(Default)]
pub(crate) struct DiscardApproval(Mutex<Option<String>>);

#[derive(Serialize, Clone)]
struct CloseReview {
    revision: String,
    blocker: Option<&'static str>,
}

pub(crate) fn needs_prompt(app: &AppHandle) -> bool {
    let approval = app
        .state::<DiscardApproval>()
        .0
        .lock()
        .ok()
        .and_then(|mut a| a.take());
    let host = app.state::<Host>();
    let Ok(host) = host.0.lock() else { return true };
    let controller = host.controller();
    controller.is_dirty()
        && (controller.close_blocker().is_some() || approval != Some(controller.revision_key()))
}

pub(crate) fn prompt(app: &AppHandle) {
    let host = app.state::<Host>();
    let review = match host.0.lock() {
        Ok(host) => CloseReview {
            revision: host.controller().revision_key(),
            blocker: host.controller().close_blocker(),
        },
        Err(_) => CloseReview {
            revision: String::new(),
            blocker: Some("The project controller is unavailable."),
        },
    };
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.unminimize();
        let _ = main.set_focus();
        let _ = main.emit("ecad:review-close", &review);
    }
    // Detached windows keep their local explanation when Quit originates there.
    if let Some(message) = review.blocker {
        let _ = app.emit(
            "ecad:close-blocked",
            format!("Resolve the pending work before quitting ŒCAD. {message}"),
        );
    }
}

fn validate(controller: &DesktopBridge, revision: &str) -> Result<(), BridgeError> {
    if let Some(reason) = controller.close_blocker() {
        return Err(error(reason));
    }
    if controller.revision_key() != revision {
        return Err(error(
            "The project changed. Cancel and close again to review the latest changes.",
        ));
    }
    Ok(())
}

#[tauri::command]
pub(crate) async fn confirm_project_close(
    window: WebviewWindow,
    revision: String,
    save: bool,
) -> Result<bool, BridgeError> {
    library_window::main_only(&window)?;
    let app = window.app_handle();
    let host = app.state::<Host>();
    let needs_file = {
        let host = host.0.lock().map_err(error)?;
        validate(host.controller(), &revision)?;
        save && host.controller().project_needs_destination()
    };
    let destination = if needs_file {
        let Some(path) = pick_project_file(&window, true).await? else {
            return Ok(false);
        };
        Some(path)
    } else {
        None
    };
    {
        let mut host = host.0.lock().map_err(error)?;
        validate(host.controller(), &revision)?;
        if save {
            host.controller_mut()
                .save_for_close(destination.as_deref())?;
            if let Some(path) = destination {
                crate::project_catalogue::remember(&app, &path);
            }
        } else {
            *app.state::<DiscardApproval>().0.lock().map_err(error)? = Some(revision);
        }
    }
    app.exit(0);
    Ok(true)
}
