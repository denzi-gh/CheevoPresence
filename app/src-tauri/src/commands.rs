use cheevo_core::config::Config;
use cheevo_core::emulator::Emulator;
use cheevo_core::presence::Activity;
use cheevo_core::storage::{AppPaths, System};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

use crate::autostart;
use crate::links::{self, Link};
use crate::log_view::{self, LogLine};
use crate::popups::{EmulatorView, Popups, Sample, SetupError};
use crate::runtime::{Account, ConnectError, SignOutError, Snapshot};
use crate::updates::UpdateView;
use crate::{AppRuntime, AppUpdates};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AppInfo {
    version: String,
    system: System,
}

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
pub async fn account(app: AppHandle) -> Account {
    app.state::<AppRuntime>().account().await
}

#[tauri::command]
pub fn saved_key(runtime: State<'_, AppRuntime>) -> Option<String> {
    runtime.saved_key().map(|key| key.expose().to_owned())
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
pub async fn sign_out(app: AppHandle) -> Result<(), SignOutError> {
    app.state::<AppRuntime>().sign_out().await
}

#[tauri::command]
pub fn try_now(runtime: State<'_, AppRuntime>) {
    runtime.try_now();
}

#[tauri::command]
pub async fn settings(app: AppHandle) -> Config {
    let settings = app.state::<AppRuntime>().settings().await;
    Config {
        start_on_boot: autostart::is_enabled(&app).unwrap_or(settings.start_on_boot),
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
    autostart::set(&app, start_on_boot).map_err(|_| SettingsError::AutostartFailed)
}

#[tauri::command]
pub fn preview(
    runtime: State<'_, AppRuntime>,
    settings: Config,
    developing: bool,
) -> Option<Activity> {
    runtime.preview(&settings, developing)
}

#[tauri::command]
pub async fn log_lines(app: AppHandle) -> Vec<LogLine> {
    log_view::read(&app.state::<AppPaths>().log_file()).unwrap_or_default()
}

#[tauri::command]
pub fn open_logs(app: AppHandle, paths: State<'_, AppPaths>) -> bool {
    let folder = paths.log_dir.to_string_lossy();
    app.opener().open_path(folder, None::<&str>).is_ok()
}

#[tauri::command]
pub async fn open_link(app: AppHandle, link: Link) {
    let username = app.state::<AppRuntime>().account().await.username;
    links::open(&app, link, &username);
}

#[tauri::command]
pub fn app_info(app: AppHandle) -> AppInfo {
    AppInfo {
        version: app.package_info().version.to_string(),
        system: System::CURRENT,
    }
}

#[tauri::command]
pub fn updates(updates: State<'_, AppUpdates>) -> UpdateView {
    updates.view()
}

#[tauri::command]
pub async fn check_for_updates(app: AppHandle) {
    app.state::<AppUpdates>().check().await;
}

#[tauri::command]
pub async fn install_update(app: AppHandle) {
    app.state::<AppUpdates>().install().await;
}

#[tauri::command]
pub fn test_popup(app: AppHandle, popups: State<'_, Popups>, sample: Sample) -> bool {
    popups.test(&app, sample)
}

#[tauri::command]
pub async fn emulators(app: AppHandle) -> Vec<EmulatorView> {
    app.state::<Popups>().emulators(&app)
}

#[tauri::command]
pub async fn set_up_emulator(app: AppHandle, emulator: Emulator) -> Result<(), SetupError> {
    app.state::<Popups>().set_up(&app, emulator)
}

#[tauri::command]
pub async fn revert_emulator(app: AppHandle, emulator: Emulator) -> Result<(), SetupError> {
    app.state::<Popups>().revert(&app, emulator)
}

#[tauri::command]
pub fn overlay_ready(app: AppHandle, popups: State<'_, Popups>) {
    popups.ready(&app);
}

#[tauri::command]
pub fn overlay_finished(popups: State<'_, Popups>, shown: u32) {
    popups.finished(shown);
}
