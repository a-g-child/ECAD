//! Opt-in real-webview smoke test. All files go to a supplied temporary directory.
use crate::{Host, error};
use ecad_bridge::BridgeError;
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use tauri::Manager;
static STAGE: AtomicUsize = AtomicUsize::new(0);
static FINISHED: AtomicBool = AtomicBool::new(false);
static FILE_CHOICE: AtomicUsize = AtomicUsize::new(0);
static FILE_CALLS: AtomicUsize = AtomicUsize::new(0);
fn dialog_mode() -> bool {
    std::env::var("ECAD_NATIVE_SMOKE_MODE").as_deref() == Ok("dialogs")
}
// Only the opt-in temporary-directory smoke can script OS chooser outcomes.
// Normal/debug application sessions always use the actual parented native panel.
pub fn file_choice() -> Option<Result<Option<std::path::PathBuf>, BridgeError>> {
    let path = directory()?;
    if !dialog_mode() {
        return None;
    }
    FILE_CALLS.fetch_add(1, Ordering::SeqCst);
    Some(match FILE_CHOICE.load(Ordering::SeqCst) {
        0 => Ok(None),
        1 => Err(error("Native chooser failure for smoke")),
        2 => Ok(Some(path.join("project.ecad"))),
        _ => Err(error("Invalid smoke chooser outcome")),
    })
}
pub fn directory() -> Option<std::path::PathBuf> {
    let path = std::path::PathBuf::from(std::env::var_os("ECAD_NATIVE_SMOKE_DIR")?);
    let path = path.canonicalize().ok()?;
    let temp = std::env::temp_dir().canonicalize().ok()?;
    path.starts_with(temp).then_some(path)
}
pub fn finished() -> bool {
    directory().is_some() && FINISHED.load(Ordering::SeqCst)
}
pub fn page(webview: &tauri::Webview, payload: &tauri::webview::PageLoadPayload<'_>) {
    if directory().is_none() || payload.event() != tauri::webview::PageLoadEvent::Finished {
        return;
    }
    let script = if std::env::var("ECAD_NATIVE_SMOKE_MODE").as_deref() == Ok("projects") {
        include_str!("../tests/project-browser-smoke.js")
    } else if std::env::var("ECAD_NATIVE_SMOKE_MODE").as_deref() == Ok("mapping") {
        include_str!("../tests/symbol-part-mapping-smoke.js")
    } else if std::env::var("ECAD_NATIVE_SMOKE_MODE").as_deref() == Ok("manufacturers") {
        include_str!("../tests/manufacturer-window-smoke.js")
    } else if std::env::var("ECAD_NATIVE_SMOKE_MODE").as_deref() == Ok("templates") {
        include_str!("../tests/template-window-smoke.js")
    } else if std::env::var("ECAD_NATIVE_SMOKE_MODE").as_deref() == Ok("cables") {
        include_str!("../tests/cable-window-smoke.js")
    } else if std::env::var("ECAD_NATIVE_SMOKE_MODE").as_deref() == Ok("placement") {
        if webview.label() == "main" {
            include_str!("../tests/placement-picker-smoke.js")
        } else {
            include_str!("../tests/library-place-smoke.js")
        }
    } else if matches!(
        std::env::var("ECAD_NATIVE_SMOKE_MODE").as_deref(),
        Ok("close-save" | "close-discard")
    ) {
        include_str!("../tests/project-close-smoke.js")
    } else if dialog_mode() && webview.label() == "main" {
        include_str!("../tests/dialog-main-smoke.js")
    } else if webview.label() == "main" {
        include_str!("../tests/library-main-smoke.js")
    } else {
        include_str!("../tests/library-window-smoke.js")
    };
    let script = format!(
        "window.addEventListener('unhandledrejection',e=>window.__TAURI_INTERNALS__.invoke('native_smoke',{{operation:'trace',message:String(e.reason)}})); window.addEventListener('error',e=>window.__TAURI_INTERNALS__.invoke('native_smoke',{{operation:'trace',message:e.message}})); {script}"
    );
    if let Err(e) = webview.eval(&script) {
        eprintln!("Native smoke injection failed: {e}");
    }
}
#[tauri::command]
pub async fn native_smoke(
    window: tauri::WebviewWindow,
    operation: String,
    message: Option<String>,
) -> Result<Value, BridgeError> {
    let path = directory().ok_or_else(|| error("Native smoke mode is disabled"))?;
    let app = window.app_handle();
    match operation.as_str() {
        "trace" => {
            use std::io::Write;
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path.join("trace.txt"))
                .map_err(error)?;
            writeln!(file, "{}: {}", window.label(), message.unwrap_or_default()).map_err(error)?;
            Ok(Value::Null)
        }
        "probe" => {
            let host = app.state::<Host>();
            let host = host.0.lock().map_err(error)?;
            Ok(
                json!({"stage":STAGE.load(Ordering::SeqCst),"picker_calls":FILE_CALLS.load(Ordering::SeqCst),"manufacturer_opening":host.manufacturer_window_state().opening,"manufacturer_pending":host.manufacturer_pending(),"mapping_pending":host.mapping_pending(),"cable_pending":host.cable_pending(),"pending":host.library_pending(),"dirty":host.controller().is_dirty(),"state":host.library_state(),"windows":app.webview_windows().keys().collect::<Vec<_>>(),"library_on_screen":library_on_screen(app)}),
            )
        }
        "picker-cancel" | "picker-error" | "picker-open" if dialog_mode() => {
            FILE_CHOICE.store(
                match operation.as_str() {
                    "picker-error" => 1,
                    "picker-open" => 2,
                    _ => 0,
                },
                Ordering::SeqCst,
            );
            Ok(Value::Null)
        }
        "library-tested" => {
            STAGE.store(1, Ordering::SeqCst);
            Ok(Value::Null)
        }
        "reopened" => {
            STAGE.store(2, Ordering::SeqCst);
            Ok(Value::Null)
        }
        "place" => {
            app.get_webview_window("symbol-library")
                .ok_or_else(|| error("Library is closed"))?
                .eval(include_str!("../tests/library-place-smoke.js"))
                .map_err(error)?;
            Ok(Value::Null)
        }
        "close-choice" => Ok(json!(std::env::var("ECAD_NATIVE_SMOKE_MODE").ok())),
        "attempt-close" => {
            window.close().map_err(error)?;
            Ok(Value::Null)
        }
        "attempt-exit" => {
            #[cfg(target_os = "macos")]
            {
                let menus = app
                    .menu()
                    .ok_or_else(|| error("Missing macOS menu"))?
                    .items()
                    .map_err(error)?;
                let entries = menus
                    .first()
                    .and_then(|menu| menu.as_submenu())
                    .ok_or_else(|| error("Missing application submenu"))?
                    .items()
                    .map_err(error)?;
                let titles = entries
                    .iter()
                    .filter_map(|entry| entry.as_predefined_menuitem())
                    .map(|item| item.text())
                    .collect::<tauri::Result<Vec<_>>>()
                    .map_err(error)?;
                for expected in ["Hide ŒCAD", "Quit ŒCAD"] {
                    if !titles.iter().any(|title| title == expected) {
                        return Err(error(format!("Missing {expected} in {titles:?}")));
                    }
                }
            }
            app.exit(0);
            Ok(Value::Null)
        }
        "finish" | "fail" => {
            std::fs::write(
                path.join("result.txt"),
                if operation == "finish" {
                    "passed".into()
                } else {
                    format!("failed: {}", message.unwrap_or_default())
                },
            )
            .map_err(error)?;
            FINISHED.store(true, Ordering::SeqCst);
            if operation == "finish" {
                window.close().map_err(error)?;
            } else {
                app.exit(2);
            }
            Ok(Value::Null)
        }
        _ => Err(error("Unknown smoke operation")),
    }
}

fn library_on_screen(app: &tauri::AppHandle) -> bool {
    let label = match std::env::var("ECAD_NATIVE_SMOKE_MODE").as_deref() {
        Ok("manufacturers") => "manufacturer-library",
        Ok("templates") => "template-library",
        Ok("cables") => "cable-library",
        _ => "symbol-library",
    };
    let Some(window) = app.get_webview_window(label) else {
        return false;
    };
    let (Ok(p), Ok(s), Ok(monitors)) = (
        window.outer_position(),
        window.outer_size(),
        app.available_monitors(),
    ) else {
        return false;
    };
    monitors.iter().any(|m| {
        let a = m.work_area();
        i64::from(p.x) >= i64::from(a.position.x)
            && i64::from(p.y) >= i64::from(a.position.y)
            && i64::from(p.x) + i64::from(s.width)
                <= i64::from(a.position.x) + i64::from(a.size.width)
            && i64::from(p.y) + i64::from(s.height)
                <= i64::from(a.position.y) + i64::from(a.size.height)
    })
}
