#[cfg(target_os = "macos")]
mod mac_dot;

use cheevo_core::log::Area;
use cheevo_core::log::tracing::Level;
use cheevo_core::log_event;
use tauri::{
    AppHandle, Manager, Runtime,
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    tray::{TrayIcon, TrayIconBuilder},
};
use tauri_plugin_opener::OpenerExt;

use crate::runtime::{Light, Snapshot, Status};
use crate::{AppRuntime, window};

pub const TRAY_ID: &str = "main";

const RA_SETTINGS_URL: &str = "https://retroachievements.org/settings";
const HELP_URL: &str = "https://github.com/denzi-gh/CheevoPresence#readme";

const MAX_STATUS_CHARS: usize = 72;

const VERSION: &str = "version";
const STATUS: &str = "status";
const TOGGLE: &str = "toggle";
const SETTINGS: &str = "settings";
const RA_SETTINGS: &str = "ra-settings";
const HELP: &str = "help";
const QUIT: &str = "quit";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Os {
    Windows,
    Mac,
    Linux,
}

impl Os {
    const CURRENT: Self = if cfg!(target_os = "macos") {
        Self::Mac
    } else if cfg!(windows) {
        Self::Windows
    } else {
        Self::Linux
    };
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Entry {
    Item {
        id: &'static str,
        label: String,
        accelerator: Option<&'static str>,
        enabled: bool,
    },
    Separator,
}

impl Entry {
    fn info(id: &'static str, label: String) -> Self {
        Self::Item {
            id,
            label,
            accelerator: None,
            enabled: false,
        }
    }

    fn action(id: &'static str, label: &str) -> Self {
        Self::Item {
            id,
            label: label.to_owned(),
            accelerator: None,
            enabled: true,
        }
    }

    fn mac_action(id: &'static str, label: &str, accelerator: &'static str) -> Self {
        Self::Item {
            id,
            label: label.to_owned(),
            accelerator: Some(accelerator),
            enabled: true,
        }
    }
}

fn entries(os: Os, version: &str, snapshot: &Snapshot) -> Vec<Entry> {
    let mut entries = vec![
        Entry::info(VERSION, format!("CheevoPresence {version}")),
        Entry::info(STATUS, status_label(snapshot)),
        Entry::Separator,
        Entry::action(TOGGLE, toggle_label(snapshot.status)),
    ];
    if os == Os::Mac {
        entries.extend([
            Entry::mac_action(SETTINGS, "Settings…", "Cmd+,"),
            Entry::action(RA_SETTINGS, "Open RA settings in browser"),
            Entry::Separator,
            Entry::action(HELP, "Help"),
            Entry::Separator,
            Entry::mac_action(QUIT, "Quit CheevoPresence", "Cmd+Q"),
        ]);
    } else {
        entries.extend([
            Entry::action(SETTINGS, "Settings"),
            Entry::action(RA_SETTINGS, "Open RA settings in browser"),
            Entry::Separator,
            Entry::action(QUIT, "Quit"),
        ]);
    }
    entries
}

fn status_text(snapshot: &Snapshot) -> String {
    let text = snapshot.headline();
    if text.chars().count() <= MAX_STATUS_CHARS {
        return text;
    }
    let mut short: String = text.chars().take(MAX_STATUS_CHARS - 1).collect();
    short.truncate(short.trim_end().len());
    short.push('…');
    short
}

fn status_label(snapshot: &Snapshot) -> String {
    // A single "&" would underline the next letter.
    status_text(snapshot).replace('&', "&&")
}

fn toggle_label(status: Status) -> &'static str {
    if status.is_running() {
        "Disconnect"
    } else {
        "Connect"
    }
}

fn build_menu<R: Runtime>(app: &AppHandle<R>, entries: &[Entry]) -> tauri::Result<Menu<R>> {
    let menu = Menu::new(app)?;
    for entry in entries {
        match entry {
            Entry::Item {
                id,
                label,
                accelerator,
                enabled,
            } => {
                menu.append(&MenuItem::with_id(app, *id, label, *enabled, *accelerator)?)?;
            }
            Entry::Separator => menu.append(&PredefinedMenuItem::separator(app)?)?,
        }
    }
    Ok(menu)
}

struct Tray<R: Runtime> {
    icon: TrayIcon<R>,
    menu: Menu<R>,
}

pub fn create<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let version = app.package_info().version.to_string();
    let snapshot = app.state::<AppRuntime>().snapshot();
    let menu = build_menu(app, &entries(Os::CURRENT, &version, &snapshot))?;

    let builder = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .on_menu_event(on_menu_event);
    let icon = platform_icon(builder).build(app)?;
    app.manage(Tray { icon, menu });
    update(app, &snapshot)
}

pub fn update<R: Runtime>(app: &AppHandle<R>, snapshot: &Snapshot) -> tauri::Result<()> {
    let tray = app.state::<Tray<R>>();
    set_label(&tray.menu, STATUS, &status_label(snapshot))?;
    set_label(&tray.menu, TOGGLE, toggle_label(snapshot.status))?;
    let tooltip = format!("CheevoPresence - {}", status_text(snapshot));
    tray.icon.set_tooltip(Some(tooltip))?;
    show_light(&tray.icon, snapshot.status.light())
}

fn set_label<R: Runtime>(menu: &Menu<R>, id: &str, label: &str) -> tauri::Result<()> {
    match menu.get(id).as_ref().and_then(|item| item.as_menuitem()) {
        Some(item) => item.set_text(label),
        None => Ok(()),
    }
}

#[cfg(target_os = "macos")]
fn platform_icon<R: Runtime>(builder: TrayIconBuilder<R>) -> TrayIconBuilder<R> {
    builder.icon_templated(tauri::include_image!("icons/tray/template.png"))
}

#[cfg(target_os = "macos")]
fn show_light<R: Runtime>(icon: &TrayIcon<R>, light: Light) -> tauri::Result<()> {
    icon.with_inner_tray_icon(move |tray| {
        if let Some(item) = tray.ns_status_item() {
            mac_dot::show(&item, light);
        }
    })
}

#[cfg(not(target_os = "macos"))]
fn platform_icon<R: Runtime>(builder: TrayIconBuilder<R>) -> TrayIconBuilder<R> {
    use tauri::tray::{MouseButton, TrayIconEvent};

    builder
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } = event
            {
                window::show(tray.app_handle());
            }
        })
}

#[cfg(not(target_os = "macos"))]
fn show_light<R: Runtime>(icon: &TrayIcon<R>, light: Light) -> tauri::Result<()> {
    icon.set_icon(Some(match light {
        Light::Off => tauri::include_image!("icons/tray/inactive.png"),
        Light::Starting => tauri::include_image!("icons/tray/default.png"),
        Light::On => tauri::include_image!("icons/tray/active.png"),
        Light::Error => tauri::include_image!("icons/tray/error.png"),
    }))
}

fn on_menu_event<R: Runtime>(app: &AppHandle<R>, event: MenuEvent) {
    match event.id().as_ref() {
        TOGGLE => toggle_connection(app.clone()),
        SETTINGS => window::show(app),
        RA_SETTINGS => open_in_browser(app, RA_SETTINGS_URL),
        HELP => open_in_browser(app, HELP_URL),
        QUIT => app.exit(0),
        _ => {}
    }
}

fn toggle_connection<R: Runtime>(app: AppHandle<R>) {
    tauri::async_runtime::spawn(async move {
        let runtime = app.state::<AppRuntime>();
        if runtime.snapshot().status.is_running() {
            runtime.disconnect().await;
        } else if runtime.connect_saved().await.is_err() {
            window::show(&app);
        }
    });
}

fn open_in_browser<R: Runtime>(app: &AppHandle<R>, url: &str) {
    if let Err(error) = app.opener().open_url(url, None::<&str>) {
        log_event!(
            Level::WARN,
            Area::Error,
            "browser_not_opened",
            url = url,
            detail = error.to_string(),
        );
    }
}

#[cfg(test)]
mod tests {
    use cheevo_core::presence::{Activity, Presence};

    use super::*;

    fn snapshot(status: Status) -> Snapshot {
        Snapshot {
            status,
            ..Snapshot::default()
        }
    }

    fn playing(title: &str) -> Snapshot {
        let activity = Activity {
            name: title.to_owned(),
            details: None,
            state: "Playing".to_owned(),
            started_at: None,
            large_image: None,
            large_text: String::new(),
            small_image: None,
            small_text: String::new(),
            party: None,
            buttons: Vec::new(),
        };
        Snapshot {
            presence: Some(Presence {
                activity,
                game_title: title.to_owned(),
                earned: 31,
                developing: false,
            }),
            ..snapshot(Status::Shown)
        }
    }

    fn labels(os: Os, snapshot: &Snapshot) -> Vec<String> {
        entries(os, "2.0.0", snapshot)
            .into_iter()
            .map(|entry| match entry {
                Entry::Item {
                    label,
                    accelerator,
                    enabled,
                    ..
                } => match (enabled, accelerator) {
                    (false, _) => format!("({label})"),
                    (true, Some(keys)) => format!("{label} [{keys}]"),
                    (true, None) => label,
                },
                Entry::Separator => "-".into(),
            })
            .collect()
    }

    #[test]
    fn windows_and_linux_follow_the_board() {
        let expected = [
            "(CheevoPresence 2.0.0)",
            "(Playing Metroid Fusion)",
            "-",
            "Disconnect",
            "Settings",
            "Open RA settings in browser",
            "-",
            "Quit",
        ];
        let playing = playing("Metroid Fusion");
        assert_eq!(labels(Os::Windows, &playing), expected);
        assert_eq!(labels(Os::Linux, &playing), expected);
    }

    #[test]
    fn macos_follows_the_board() {
        assert_eq!(
            labels(Os::Mac, &snapshot(Status::Stopped)),
            [
                "(CheevoPresence 2.0.0)",
                "(Stopped)",
                "-",
                "Connect",
                "Settings… [Cmd+,]",
                "Open RA settings in browser",
                "-",
                "Help",
                "-",
                "Quit CheevoPresence [Cmd+Q]",
            ]
        );
    }

    #[test]
    fn connect_is_offered_only_while_nothing_runs() {
        for (status, label) in [
            (Status::Stopped, "Connect"),
            (Status::MissingCredentials, "Connect"),
            (Status::Starting, "Disconnect"),
            (Status::NotPlaying, "Disconnect"),
            (Status::DiscordNotOpen, "Disconnect"),
        ] {
            assert_eq!(toggle_label(status), label, "{status:?}");
        }
    }

    #[test]
    fn an_ampersand_in_a_title_stays_visible() {
        let playing = playing("Banjo & Kazooie");
        assert_eq!(status_label(&playing), "Playing Banjo && Kazooie");
        assert_eq!(status_text(&playing), "Playing Banjo & Kazooie");
    }

    #[test]
    fn long_titles_are_shortened() {
        let text = status_text(&playing(&"é".repeat(100)));
        assert_eq!(text.chars().count(), MAX_STATUS_CHARS);
        assert!(text.ends_with("é…"), "{text}");
    }
}
