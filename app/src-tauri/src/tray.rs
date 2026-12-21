use tauri::{
    AppHandle, Runtime,
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
};
use tauri_plugin_opener::OpenerExt;

use crate::window;

pub const TRAY_ID: &str = "main";

const RA_SETTINGS_URL: &str = "https://retroachievements.org/settings";
const HELP_URL: &str = "https://github.com/denzi-gh/CheevoPresence#readme";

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
    Info(String),
    Action {
        id: &'static str,
        label: &'static str,
        accelerator: Option<&'static str>,
        enabled: bool,
    },
    Separator,
}

impl Entry {
    fn action(id: &'static str, label: &'static str) -> Self {
        Self::Action {
            id,
            label,
            accelerator: None,
            enabled: true,
        }
    }

    fn mac_action(id: &'static str, label: &'static str, accelerator: &'static str) -> Self {
        Self::Action {
            id,
            label,
            accelerator: Some(accelerator),
            enabled: true,
        }
    }
}

fn entries(os: Os, version: &str) -> Vec<Entry> {
    let mut entries = vec![
        Entry::Info(format!("CheevoPresence {version}")),
        Entry::Info("Stopped".into()),
        Entry::Separator,
        Entry::Action {
            id: TOGGLE,
            label: "Connect",
            accelerator: None,
            enabled: false,
        },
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

fn build_menu<R: Runtime>(app: &AppHandle<R>, entries: &[Entry]) -> tauri::Result<Menu<R>> {
    let menu = Menu::new(app)?;
    for entry in entries {
        match entry {
            Entry::Info(text) => {
                menu.append(&MenuItem::new(app, text, false, None::<&str>)?)?;
            }
            Entry::Action {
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

pub fn create<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let version = app.package_info().version.to_string();
    let menu = build_menu(app, &entries(Os::CURRENT, &version))?;

    let builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("CheevoPresence")
        .menu(&menu)
        .on_menu_event(on_menu_event);
    let builder = platform_icon(builder);
    builder.build(app)?;
    Ok(())
}

#[cfg(target_os = "macos")]
fn platform_icon<R: Runtime>(builder: TrayIconBuilder<R>) -> TrayIconBuilder<R> {
    builder.icon_templated(tauri::include_image!("icons/tray/template.png"))
}

#[cfg(not(target_os = "macos"))]
fn platform_icon<R: Runtime>(builder: TrayIconBuilder<R>) -> TrayIconBuilder<R> {
    use tauri::tray::{MouseButton, TrayIconEvent};

    builder
        .icon(tauri::include_image!("icons/tray/inactive.png"))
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

fn on_menu_event<R: Runtime>(app: &AppHandle<R>, event: MenuEvent) {
    match event.id().as_ref() {
        SETTINGS => window::show(app),
        RA_SETTINGS => open_in_browser(app, RA_SETTINGS_URL),
        HELP => open_in_browser(app, HELP_URL),
        QUIT => app.exit(0),
        _ => {}
    }
}

fn open_in_browser<R: Runtime>(app: &AppHandle<R>, url: &str) {
    if let Err(error) = app.opener().open_url(url, None::<&str>) {
        eprintln!("could not open {url}: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(os: Os) -> Vec<String> {
        entries(os, "2.0.0")
            .into_iter()
            .map(|entry| match entry {
                Entry::Info(text) => format!("({text})"),
                Entry::Action {
                    label, accelerator, ..
                } => match accelerator {
                    Some(keys) => format!("{label} [{keys}]"),
                    None => label.to_string(),
                },
                Entry::Separator => "-".into(),
            })
            .collect()
    }

    #[test]
    fn windows_and_linux_follow_the_board() {
        let expected = [
            "(CheevoPresence 2.0.0)",
            "(Stopped)",
            "-",
            "Connect",
            "Settings",
            "Open RA settings in browser",
            "-",
            "Quit",
        ];
        assert_eq!(labels(Os::Windows), expected);
        assert_eq!(labels(Os::Linux), expected);
    }

    #[test]
    fn macos_follows_the_board() {
        assert_eq!(
            labels(Os::Mac),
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
    fn connect_stays_disabled_until_it_does_something() {
        for os in [Os::Windows, Os::Mac, Os::Linux] {
            let disabled: Vec<_> = entries(os, "2.0.0")
                .into_iter()
                .filter_map(|entry| match entry {
                    Entry::Action {
                        id, enabled: false, ..
                    } => Some(id),
                    _ => None,
                })
                .collect();
            assert_eq!(disabled, [TOGGLE]);
        }
    }
}
