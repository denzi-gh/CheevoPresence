use cheevo_core::config::Config;
use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_autostart::ManagerExt;

use crate::AppRuntime;
use crate::runtime::{ConnectError, Snapshot};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SettingsError {
    NotSaved,
    AutostartFailed,
}

#[tauri::command]
pub fn snapshot(runtime: State<'_, AppRuntime>) -> Snapshot {
    runtime.snapshot()
}

#[tauri::command]
pub async fn connect(
    app: AppHandle,
    username: String,
    key: Option<String>,
) -> Result<(), ConnectError> {
    let runtime = app.state::<AppRuntime>();
    runtime.connect(&username, key.as_deref()).await
}

#[tauri::command]
pub async fn disconnect(app: AppHandle) {
    app.state::<AppRuntime>().disconnect().await;
}

#[tauri::command]
pub fn try_now(runtime: State<'_, AppRuntime>) {
    runtime.try_now();
}

#[tauri::command]
pub async fn settings(app: AppHandle) -> Config {
    let settings = app.state::<AppRuntime>().settings().await;
    Config {
        start_on_boot: app
            .autolaunch()
            .is_enabled()
            .unwrap_or(settings.start_on_boot),
        ..settings
    }
}

#[tauri::command]
pub async fn save_settings(app: AppHandle, settings: Config) -> Result<(), SettingsError> {
    let start_on_boot = settings.start_on_boot;
    app.state::<AppRuntime>()
        .save_settings(settings)
        .await
        .map_err(|_| SettingsError::NotSaved)?;
    let autostart = app.autolaunch();
    if autostart
        .is_enabled()
        .is_ok_and(|enabled| enabled == start_on_boot)
    {
        return Ok(());
    }
    let changed = if start_on_boot {
        autostart.enable()
    } else {
        autostart.disable()
    };
    changed.map_err(|_| SettingsError::AutostartFailed)
}
