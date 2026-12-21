const COMMANDS: &[&str] = &[
    "snapshot",
    "account",
    "saved_key",
    "connect",
    "disconnect",
    "sign_out",
    "try_now",
    "settings",
    "save_settings",
    "preview",
    "log_lines",
    "open_logs",
    "open_link",
    "app_info",
];

fn main() {
    let manifest = tauri_build::AppManifest::new().commands(COMMANDS);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("failed to run tauri-build");
}
