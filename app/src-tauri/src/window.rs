use tauri::{AppHandle, Emitter, Manager, Runtime, Window, WindowEvent};

pub const MAIN: &str = "main";

const SHOW_UPDATES_EVENT: &str = "show-updates";

pub fn show<R: Runtime>(app: &AppHandle<R>) {
    let Some(window) = app.get_webview_window(MAIN) else {
        return;
    };
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();
}

pub fn show_updates<R: Runtime>(app: &AppHandle<R>) {
    show(app);
    let _ = app.emit(SHOW_UPDATES_EVENT, ());
}

pub fn hide_on_close<R: Runtime>(window: &Window<R>, event: &WindowEvent) {
    if let WindowEvent::CloseRequested { api, .. } = event {
        api.prevent_close();
        let _ = window.hide();
    }
}
