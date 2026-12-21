const COMMANDS: &[&str] = &[
    "snapshot",
    "connect",
    "disconnect",
    "try_now",
    "settings",
    "save_settings",
];

fn main() {
    let manifest = tauri_build::AppManifest::new().commands(COMMANDS);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("failed to run tauri-build");
}
