//! User-selected project folders and recently opened files, outside project history.
use crate::{Host, configuration_dir, error, library_window};
use ecad_bridge::{BridgeError, WindowReply};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

#[derive(Default, Deserialize, Serialize)]
struct Locations {
    recent: Vec<PathBuf>,
    folders: Vec<PathBuf>,
}

impl Locations {
    fn read(app: &AppHandle) -> Result<Self, BridgeError> {
        let path = configuration_dir(app).map_err(error)?.join("projects.json");
        match std::fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(error),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(error(e)),
        }
    }

    fn write(&self, app: &AppHandle) -> Result<(), BridgeError> {
        let dir = configuration_dir(app).map_err(error)?;
        std::fs::create_dir_all(&dir).map_err(error)?;
        let mut temporary = tempfile::NamedTempFile::new_in(&dir).map_err(error)?;
        serde_json::to_writer(&mut temporary, self).map_err(error)?;
        temporary
            .persist(dir.join("projects.json"))
            .map_err(error)?;
        Ok(())
    }

    fn files(&self) -> Vec<PathBuf> {
        let mut found = std::collections::BTreeSet::new();
        for folder in &self.folders {
            if let Ok(entries) = folder.canonicalize().and_then(std::fs::read_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("ecad"))
                        && entry.file_type().is_ok_and(|kind| kind.is_file())
                    {
                        found.insert(path);
                    }
                }
            }
        }
        for path in &self.recent {
            found.remove(path);
        }
        self.recent.iter().cloned().chain(found).collect()
    }
}

// Called under the host lock only after a successful project open or save.
pub(super) fn remember(app: &AppHandle, path: &Path) {
    let update = || -> Result<(), BridgeError> {
        let mut locations = Locations::read(app)?;
        let path = path.canonicalize().map_err(error)?;
        locations.recent.retain(|p| p != &path);
        locations.recent.insert(0, path);
        locations.recent.truncate(100);
        locations.write(app)
    };
    if let Err(e) = update() {
        eprintln!("Could not update recent projects: {}", e.message);
    }
}

#[derive(Serialize)]
pub(super) struct Catalogue {
    files: Vec<PathBuf>,
    revision: String,
}

#[tauri::command]
pub(super) async fn project_catalogue(
    window: WebviewWindow,
    add_folder: bool,
) -> Result<Catalogue, BridgeError> {
    library_window::main_only(&window)?;
    let app = window.app_handle();
    let folder = if add_folder {
        let picker = app
            .dialog()
            .file()
            .set_parent(&window)
            .set_title("Add project folder");
        tauri::async_runtime::spawn_blocking(move || picker.blocking_pick_folder())
            .await
            .map_err(error)?
            .map(|p| p.into_path().map_err(error))
            .transpose()?
    } else {
        None
    };
    let state = app.state::<Host>();
    let guard = state.0.lock().map_err(error)?;
    let mut locations = Locations::read(app)?;
    if let Some(folder) = folder {
        let folder = folder.canonicalize().map_err(error)?;
        if !locations.folders.contains(&folder) {
            locations.folders.push(folder);
            locations.write(app)?;
        }
    }
    let revision = guard.controller().revision_key();
    drop(guard);
    Ok(Catalogue {
        files: locations.files(),
        revision,
    })
}

#[tauri::command]
pub(super) async fn open_catalogue_project(
    window: WebviewWindow,
    path: PathBuf,
    revision: String,
) -> Result<WindowReply, BridgeError> {
    library_window::main_only(&window)?;
    let app = window.app_handle();
    let state = app.state::<Host>();
    let mut host = state.0.lock().map_err(error)?;
    if host.controller().revision_key() != revision {
        return Err(error(
            "The workspace changed. Reopen the project explorer and try again.",
        ));
    }
    let locations = Locations::read(app)?;
    if !locations.files().contains(&path) {
        return Err(error(
            "This project is no longer listed. Browse for its current location.",
        ));
    }
    let response = host.controller_mut().open(&path)?;
    remember(app, &path);
    let reply = host.lifecycle_reply(response)?;
    drop(host);
    library_window::refresh(app, &reply.sequence);
    Ok(reply)
}
