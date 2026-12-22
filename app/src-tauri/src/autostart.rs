use std::io;
use std::path::PathBuf;

use auto_launch::{AutoLaunch, AutoLaunchBuilder, Error, MacOSLaunchMode, WindowsEnableMode};
use cheevo_core::log::Area;
use cheevo_core::log::tracing::Level;
use cheevo_core::log_event;
use cheevo_core::storage::APP_NAME;
use tauri::{AppHandle, Config};

use crate::args::TRAY_FLAG;

pub fn is_enabled(app: &AppHandle) -> Result<bool, Error> {
    entry(app)?.is_enabled()
}

pub fn set(app: &AppHandle, enabled: bool) -> Result<(), Error> {
    let entry = entry(app)?;
    if entry.is_enabled()? == enabled {
        Ok(())
    } else if enabled {
        entry.enable()
    } else {
        entry.disable()
    }
}

pub fn point_to_this_app(app: &AppHandle) {
    let refreshed = entry(app).and_then(|entry| match entry.is_enabled()? {
        true => entry.enable(),
        false => Ok(()),
    });
    if let Err(error) = refreshed {
        log_event!(
            Level::WARN,
            Area::Autostart,
            "not_refreshed",
            detail = error.to_string(),
        );
    }
}

fn entry(app: &AppHandle) -> Result<AutoLaunch, Error> {
    AutoLaunchBuilder::new()
        .set_app_name(name(app.config()))
        .set_app_path(&app_path(app)?.to_string_lossy())
        .set_args(&[TRAY_FLAG])
        .set_macos_launch_mode(MacOSLaunchMode::LaunchAgent)
        .set_windows_enable_mode(WindowsEnableMode::CurrentUser)
        .build()
}

// The names 1.5 used, so its entry is replaced instead of kept next to a second one.
fn name(config: &Config) -> &str {
    if cfg!(target_os = "macos") {
        &config.identifier
    } else {
        config.product_name.as_deref().unwrap_or(APP_NAME)
    }
}

#[cfg_attr(not(target_os = "linux"), allow(unused_variables))]
fn app_path(app: &AppHandle) -> io::Result<PathBuf> {
    #[cfg(target_os = "linux")]
    if let Some(app_image) = tauri::Manager::env(app).appimage {
        return Ok(app_image.into());
    }
    std::env::current_exe()
}
