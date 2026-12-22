use cheevo_core::log::Area;
use cheevo_core::log::tracing::Level;
use cheevo_core::log_event;
use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

use crate::window;

pub fn open_updates_on_click(app: &AppHandle) {
    let handle = app.clone();
    let _ = app
        .notification()
        .on_action(move |_| window::show_updates(&handle));
}

pub fn announce(app: &AppHandle, version: &str) {
    let current = &app.package_info().version;
    let shown = app
        .notification()
        .builder()
        .title(format!("CheevoPresence {version} is available"))
        .body(format!("You have {current}. Click to update."))
        .show();
    if let Err(error) = shown {
        log_event!(
            Level::WARN,
            Area::Update,
            "notification_not_shown",
            detail = error.to_string(),
        );
    }
}
