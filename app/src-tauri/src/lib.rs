mod args;
mod logging;
mod runtime;
mod smoke;
mod tray;
mod window;

use args::StartupArgs;
use cheevo_core::storage::{APP_NAME, AppPaths};
use logging::Logging;
use tauri::{Manager, RunEvent};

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
        .on_window_event(window::hide_on_close)
        .setup(move |app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let name = app.config().product_name.as_deref().unwrap_or(APP_NAME);
            let paths = if args.smoke {
                smoke::paths()
            } else {
                AppPaths::for_app(name).ok_or("the settings folder is unknown")?
            };
            app.manage(Logging::start(&paths));
            tray::create(app.handle())?;
            if args.smoke {
                smoke::start(app.handle().clone());
            } else if !args.tray {
                window::show(app.handle());
            }
            Ok(())
        });

    builder
        .build(tauri::generate_context!())
        .expect("CheevoPresence failed to start")
        .run(move |_app, event| match event {
            RunEvent::Exit if args.smoke => smoke::finish(),
            #[cfg(target_os = "macos")]
            RunEvent::Reopen { .. } => window::show(_app),
            _ => {}
        });
}
