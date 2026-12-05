//! Thin native host for the revisioned Rust desktop bridge.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use ecad_bridge::{BridgeError, DesktopBridge, WindowBridge, WindowReply, WindowRole};
mod close_project;
mod library_window;
mod project_catalogue;
mod project_files;
mod report_export;
#[cfg(debug_assertions)]
mod smoke;
mod window_bounds;
fn configuration_dir(app: &tauri::AppHandle) -> tauri::Result<std::path::PathBuf> {
    #[cfg(debug_assertions)]
    if let Some(path) = smoke::directory() {
        return Ok(path);
    }
    app.path().app_config_dir()
}
use std::sync::Mutex;
use tauri::{Emitter, Manager};
use tauri_plugin_dialog::DialogExt;
struct Host(Mutex<WindowBridge>);
#[tauri::command]
async fn bridge(
    window: tauri::WebviewWindow,
    request: serde_json::Value,
    client: String,
    state: tauri::State<'_, Host>,
) -> Result<WindowReply, BridgeError> {
    let role = library_window::role(&window)?;
    let focus_editor =
        role != WindowRole::TemplateLibrary || request["action"] != "template.library.delete";
    let response = state
        .0
        .lock()
        .map_err(error)?
        .dispatch(role, &client, request)?;
    if (matches!(
        role,
        WindowRole::SymbolLibrary | WindowRole::ManufacturerLibrary | WindowRole::TemplateLibrary
    ) && response.updates_workspace())
        || (role == WindowRole::CableLibrary && response.destination.is_some())
    {
        let _ = window
            .app_handle()
            .emit_to("main", "ecad:workspace-reply", &response);
        if focus_editor && let Some(main) = window.app_handle().get_webview_window("main") {
            let _ = main.set_focus();
        }
    }
    if response.changes_projection() {
        library_window::refresh(window.app_handle(), &response.sequence);
    }
    Ok(response)
}

#[tauri::command]
async fn connect_window(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, Host>,
) -> Result<String, BridgeError> {
    state
        .0
        .lock()
        .map_err(error)?
        .connect(library_window::role(&window)?)
}
fn error(message: impl ToString) -> BridgeError {
    BridgeError {
        code: "host".into(),
        message: message.to_string(),
    }
}
#[tauri::command]
async fn choose_file(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    save: bool,
) -> Result<Option<WindowReply>, BridgeError> {
    library_window::main_only(&window)?;
    if !save
        && app
            .state::<Host>()
            .0
            .lock()
            .map_err(error)?
            .controller()
            .is_dirty()
    {
        return Err(error("Save your changes before opening another project"));
    }
    let observed = app
        .state::<Host>()
        .0
        .lock()
        .map_err(error)?
        .controller()
        .revision_key();
    let path = pick_project_file(&window, save).await?;
    let Some(path) = path else { return Ok(None) };
    let state = app.state::<Host>();
    let mut bridge = state.0.lock().map_err(error)?;
    if bridge.controller().revision_key() != observed {
        return Err(error(
            "The document changed while choosing a file. Try again",
        ));
    }
    let reply = if save {
        bridge.controller_mut().save_as(&path)?
    } else {
        bridge.controller_mut().open(&path)?
    };
    project_catalogue::remember(&app, &path);
    let reply = bridge.lifecycle_reply(reply)?;
    library_window::refresh(&app, &reply.sequence);
    Ok(Some(reply))
}
async fn pick_project_file(
    window: &tauri::WebviewWindow,
    save: bool,
) -> Result<Option<std::path::PathBuf>, BridgeError> {
    let picker = window.app_handle().clone();
    let parent = window.clone();
    tauri::async_runtime::spawn_blocking(move || {
        #[cfg(debug_assertions)]
        if let Some(result) = smoke::file_choice() {
            return result;
        }
        let dialog = picker.dialog().file().set_parent(&parent);
        let path = if save {
            dialog
                .add_filter("ŒCAD project", &["ecad"])
                .set_title("Save ŒCAD project")
                .set_file_name("project.ecad")
                .blocking_save_file()
        } else {
            dialog
                .add_filter("ŒCAD projects", &["ecad", "json"])
                .set_title("Open ŒCAD project")
                .blocking_pick_file()
        };
        path.map(|p| p.into_path().map_err(error)).transpose()
    })
    .await
    .map_err(error)?
}
fn main() {
    let controller = DesktopBridge::demo().unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1)
    });
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Host(Mutex::new(WindowBridge::new(controller))))
        .manage(close_project::DiscardApproval::default())
        .setup(|app| {
            #[cfg(debug_assertions)]
            if let Some(directory) = smoke::directory()
                && std::env::var("ECAD_NATIVE_SMOKE_MODE").as_deref() != Ok("projects")
            {
                eprintln!("Native smoke setup {directory:?}");
                // A real saved checkpoint lets the smoke verify exact clean-state undo.
                app.state::<Host>()
                    .0
                    .lock()
                    .map_err(|_| std::io::Error::other("The document controller is unavailable"))?
                    .controller_mut()
                    .save_as(&directory.join("project.ecad"))?;
            }
            let config = configuration_dir(app.handle())?;
            app.state::<Host>()
                .0
                .lock()
                .map_err(|_| std::io::Error::other("The document controller is unavailable"))?
                .controller_mut()
                .configure_user_defaults(config.join("object-defaults.json"));
            let path = config.join("company-profiles.json");
            app.state::<Host>()
                .0
                .lock()
                .map_err(|_| std::io::Error::other("The document controller is unavailable"))?
                .controller_mut()
                .configure_profile_store(path);
            app.state::<Host>()
                .0
                .lock()
                .map_err(|_| std::io::Error::other("The document controller is unavailable"))?
                .controller_mut()
                .configure_template_store(
                    configuration_dir(app.handle())?.join("drawing-templates.json"),
                )?;
            app.state::<Host>()
                .0
                .lock()
                .map_err(|_| std::io::Error::other("The document controller is unavailable"))?
                .controller_mut()
                .configure_symbol_store(configuration_dir(app.handle())?.join("symbols.json"))?;
            app.state::<Host>()
                .0
                .lock()
                .map_err(|_| std::io::Error::other("The document controller is unavailable"))?
                .controller_mut()
                .configure_manufacturer_store(
                    configuration_dir(app.handle())?.join("manufacturer-parts.json"),
                )?;
            app.state::<Host>()
                .0
                .lock()
                .map_err(|_| std::io::Error::other("The document controller is unavailable"))?
                .controller_mut()
                .configure_cable_store(configuration_dir(app.handle())?.join("cables.json"))?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if matches!(
                window.label(),
                library_window::LABEL
                    | library_window::TEMPLATE
                    | library_window::CABLE
                    | library_window::MANUFACTURER
                    | library_window::MAPPING
            ) {
                library_window::event(window, event);
                return;
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                window.app_handle().exit(0);
            }
        });
    #[cfg(debug_assertions)]
    let builder = builder
        .on_page_load(smoke::page)
        .invoke_handler(tauri::generate_handler![
            close_project::confirm_project_close,
            report_export::choose_wire_list,
            bridge,
            connect_window,
            choose_file,
            project_catalogue::project_catalogue,
            project_catalogue::open_catalogue_project,
            library_window::library_context,
            library_window::library_state,
            library_window::open_symbol_library,
            library_window::open_template_library,
            library_window::template_library_preview,
            library_window::open_cable_library,
            library_window::open_manufacturer_library,
            library_window::open_symbol_part_mapping,
            library_window::close_library_window,
            smoke::native_smoke
        ]);
    #[cfg(not(debug_assertions))]
    let builder = builder.invoke_handler(tauri::generate_handler![
        close_project::confirm_project_close,
        report_export::choose_wire_list,
        bridge,
        connect_window,
        choose_file,
        project_catalogue::project_catalogue,
        project_catalogue::open_catalogue_project,
        library_window::library_context,
        library_window::library_state,
        library_window::open_symbol_library,
        library_window::open_template_library,
        library_window::template_library_preview,
        library_window::open_cable_library,
        library_window::open_manufacturer_library,
        library_window::open_symbol_part_mapping,
        library_window::close_library_window
    ]);
    // Keep native text accelerators from bypassing the shared web/core document router.
    #[cfg(target_os = "macos")]
    let builder = builder.menu(|app| {
        use tauri::menu::{Menu, PredefinedMenuItem, Submenu};
        let name = &app.package_info().name;
        Menu::with_items(
            app,
            &[&Submenu::with_items(
                app,
                name,
                true,
                &[
                    &PredefinedMenuItem::hide(app, Some(&format!("Hide {name}")))?,
                    &PredefinedMenuItem::quit(app, Some(&format!("Quit {name}")))?,
                ],
            )?],
        )
    });
    let app = builder.build(desktop_context()).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1)
    });
    app.run(|app, event| {
        #[cfg(debug_assertions)]
        if smoke::finished() {
            return;
        }
        project_files::handle_open(app, &event);
        if let tauri::RunEvent::ExitRequested { api, .. } = event
            && close_project::needs_prompt(app)
        {
            api.prevent_exit();
            close_project::prompt(app);
        }
    });
}

// Keep one generated context: macOS embeds its Info.plist symbol at this expansion.
fn desktop_context() -> tauri::Context<tauri::Wry> {
    tauri::generate_context!()
}

#[cfg(test)]
mod tests {
    #[test]
    fn editor_window_disables_native_drop_interception() {
        // Read the configuration embedded in the real native host. A browser harness cannot
        // detect native file-drop interception, which consumes internal HTML drops as well.
        let context = super::desktop_context();
        let window = context
            .config()
            .app
            .windows
            .iter()
            .find(|window| window.label == "main")
            .expect("main editor window");
        assert!(
            !window.drag_drop_enabled,
            "Native drop interception must be disabled for sheet/tab HTML drag-and-drop"
        );
    }
}
