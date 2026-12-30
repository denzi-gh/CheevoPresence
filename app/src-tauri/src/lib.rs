mod args;
mod autostart;
mod commands;
mod links;
mod log_view;
mod logging;
mod notice;
mod popups;
mod runtime;
mod smoke;
mod tray;
mod updater;
mod updates;
mod window;

use std::time::Duration;

use args::{Smoke, StartupArgs};
use cheevo_core::ra::RaClient;
use cheevo_core::secrets::{KEY_SERVICE, SystemLegacyKeys, system_key_store};
use cheevo_core::storage::{APP_NAME, AppPaths};
use cheevo_discord::IpcSink;
use logging::Logging;
use popups::Popups;
use runtime::Runtime;
use tauri::{AppHandle, Emitter, Manager, RunEvent};
use time::OffsetDateTime;
use updater::TauriUpdater;
use updates::{UpdateStatus, Updates};

pub type AppRuntime = Runtime<RaClient, IpcSink>;
pub type AppUpdates = Updates<TauriUpdater>;

const SNAPSHOT_EVENT: &str = "snapshot";
const UPDATES_EVENT: &str = "updates";
const EXIT_TIMEOUT: Duration = Duration::from_secs(3);

pub fn run() {
    let args = StartupArgs::parse(std::env::args().skip(1));

    let builder = tauri::Builder::default()
        // Has to stay the first plugin, otherwise a second start sets up the app before it exits.
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            if !StartupArgs::parse(argv.into_iter().skip(1)).tray {
                window::show(app);
            }
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::snapshot,
            commands::account,
            commands::saved_key,
            commands::connect,
            commands::disconnect,
            commands::sign_out,
            commands::try_now,
            commands::settings,
            commands::save_settings,
            commands::preview,
            commands::log_lines,
            commands::open_logs,
            commands::open_link,
            commands::app_info,
            commands::updates,
            commands::check_for_updates,
            commands::install_update,
            commands::test_popup,
            commands::emulators,
            commands::set_up_emulator,
            commands::revert_emulator,
            commands::overlay_ready,
            commands::overlay_finished,
        ])
        .on_window_event(window::hide_on_close)
        .setup(move |app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let app = app.handle();
            let (paths, old_paths, keys) = if args.smoke.is_some() {
                let paths = smoke::paths();
                let keys = smoke::key_store(&paths);
                (paths.clone(), paths, keys)
            } else {
                let name = app.config().product_name.as_deref().unwrap_or(APP_NAME);
                let paths = AppPaths::for_app(name).ok_or("the settings folder is unknown")?;
                let old_paths =
                    AppPaths::for_app(APP_NAME).ok_or("the settings folder is unknown")?;
                let keys = system_key_store(&paths, &app.config().identifier);
                (paths, old_paths, keys)
            };

            app.manage(Logging::start(&paths));
            app.manage(paths.clone());
            let api = RaClient::new()?;
            app.manage(Popups::new(api.clone()));
            app.manage(AppRuntime::new(
                paths,
                keys,
                api,
                IpcSink::default,
                OffsetDateTime::now_utc,
            ));
            let source = if args.smoke == Some(Smoke::Interface) {
                None
            } else {
                TauriUpdater::new(app)
            };
            let last_check = app.state::<AppRuntime>().last_update_check();
            app.manage(AppUpdates::new(source, last_check));
            notice::open_updates_on_click(app);
            tray::create(app)?;
            tauri::async_runtime::spawn(connect_at_start(app.clone(), old_paths));
            tauri::async_runtime::spawn(follow_snapshots(app.clone()));
            tauri::async_runtime::spawn(follow_log_level(app.clone()));
            tauri::async_runtime::spawn(follow_updates(app.clone()));
            tauri::async_runtime::spawn(look_for_updates(app.clone()));

            popups::start(app.clone());

            if let Some(kind) = args.smoke {
                smoke::start(app.clone(), kind);
            } else {
                autostart::point_to_this_app(app);
                if !args.tray {
                    window::show(app);
                }
            }
            Ok(())
        });

    builder
        .build(tauri::generate_context!())
        .expect("CheevoPresence failed to start")
        .run(move |app, event| match event {
            RunEvent::Exit => {
                clear_presence(app);
                if let Some(kind) = args.smoke {
                    smoke::finish(kind);
                }
            }
            #[cfg(target_os = "macos")]
            RunEvent::Reopen { .. } => window::show(app),
            _ => {}
        });
}

async fn connect_at_start(app: AppHandle, old_paths: AppPaths) {
    let runtime = app.state::<AppRuntime>();
    runtime
        .load(old_paths, SystemLegacyKeys::new(KEY_SERVICE))
        .await;
    let _ = runtime.connect_saved().await;
}

async fn follow_snapshots(app: AppHandle) {
    let mut snapshots = app.state::<AppRuntime>().snapshots();
    loop {
        let snapshot = snapshots.borrow_and_update().clone();
        let _ = app.emit(SNAPSHOT_EVENT, &snapshot);
        let main_app = app.clone();
        let _ = app.run_on_main_thread(move || {
            let _ = tray::update(&main_app, &snapshot);
        });
        if snapshots.changed().await.is_err() {
            return;
        }
    }
}

async fn follow_log_level(app: AppHandle) {
    let mut configs = app.state::<AppRuntime>().configs();
    loop {
        let level = configs.borrow_and_update().log_level;
        app.state::<Logging>().set_level(level);
        if configs.changed().await.is_err() {
            return;
        }
    }
}

async fn follow_updates(app: AppHandle) {
    let mut views = app.state::<AppUpdates>().views();
    loop {
        let view = views.borrow_and_update().clone();
        let _ = app.emit(UPDATES_EVENT, &view);
        let runtime = app.state::<AppRuntime>();
        if let Some(checked_at) = view.last_check {
            runtime.keep_update_check(checked_at);
        }
        if let UpdateStatus::Available { version } = &view.status
            && runtime.announce_once(version)
        {
            notice::announce(&app, version);
        }
        let main_app = app.clone();
        let _ = app.run_on_main_thread(move || {
            let _ = tray::show_update(&main_app, view.status.version());
        });
        if views.changed().await.is_err() {
            return;
        }
    }
}

async fn look_for_updates(app: AppHandle) {
    app.state::<AppUpdates>().run().await;
}

fn clear_presence(app: &AppHandle) {
    let runtime = app.state::<AppRuntime>();
    let _ = tauri::async_runtime::block_on(async {
        tokio::time::timeout(EXIT_TIMEOUT, runtime.disconnect()).await
    });
}
