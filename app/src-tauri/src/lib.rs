mod args;
mod commands;
mod links;
mod log_view;
mod logging;
mod runtime;
mod smoke;
mod tray;
mod window;

use std::time::Duration;

use args::StartupArgs;
use cheevo_core::ra::RaClient;
use cheevo_core::secrets::{KEY_SERVICE, SystemLegacyKeys, system_key_store};
use cheevo_core::storage::{APP_NAME, AppPaths};
use cheevo_discord::IpcSink;
use logging::Logging;
use runtime::Runtime;
use tauri::{AppHandle, Emitter, Manager, RunEvent};
use time::OffsetDateTime;

pub type AppRuntime = Runtime<RaClient, IpcSink>;

const SNAPSHOT_EVENT: &str = "snapshot";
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
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .arg(args::TRAY_FLAG)
                .build(),
        )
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
        ])
        .on_window_event(window::hide_on_close)
        .setup(move |app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let app = app.handle();
            let (paths, old_paths, keys) = if args.smoke {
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
            app.manage(AppRuntime::new(
                paths,
                keys,
                RaClient::new()?,
                IpcSink::default,
                OffsetDateTime::now_utc,
            ));
            tray::create(app)?;
            tauri::async_runtime::spawn(connect_at_start(app.clone(), old_paths));
            tauri::async_runtime::spawn(follow_snapshots(app.clone()));
            tauri::async_runtime::spawn(follow_log_level(app.clone()));

            if args.smoke {
                smoke::start(app.clone());
            } else if !args.tray {
                window::show(app);
            }
            Ok(())
        });

    builder
        .build(tauri::generate_context!())
        .expect("CheevoPresence failed to start")
        .run(move |app, event| match event {
            RunEvent::Exit => {
                clear_presence(app);
                if args.smoke {
                    smoke::finish();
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

fn clear_presence(app: &AppHandle) {
    let runtime = app.state::<AppRuntime>();
    let _ = tauri::async_runtime::block_on(async {
        tokio::time::timeout(EXIT_TIMEOUT, runtime.disconnect()).await
    });
}
