#![windows_subsystem = "windows"]

mod game;
mod hotkeys;

use std::fs::OpenOptions;
use std::io::Write;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use game::{Area, Game};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use time::OffsetDateTime;
use time::macros::format_description;

const CONTROL: &str = "control";
const OVERLAY: &str = "overlay";
const KINDS: [&str; 5] = ["Normal", "Selten", "Sehr selten", "Serie", "Set komplett"];
const AUTO_PAUSE: Duration = Duration::from_secs(12);

#[derive(Default)]
struct Test {
    game: Mutex<Option<Game>>,
    auto: AtomicBool,
}

#[derive(Clone, Serialize)]
struct Popup {
    kind: usize,
    scale: f64,
}

fn note(app: &AppHandle, text: &str) {
    let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
    let clock = now
        .format(format_description!("[hour]:[minute]:[second]"))
        .unwrap_or_default();
    let line = format!("{clock}  {text}");
    let _ = app.emit_to(CONTROL, "note", &line);
    let folder = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|folder| folder.to_path_buf()))
        .unwrap_or_default();
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(folder.join("overlay-test.txt"))
    {
        let _ = writeln!(file, "{line}");
    }
}

fn describe(game: Option<&Game>) -> String {
    match game {
        Some(Game {
            name, area, mode, ..
        }) => {
            format!("{name}, {mode}, {} × {}", area.width, area.height)
        }
        None => "Kein Emulator, Pop-up auf dem Desktop".into(),
    }
}

fn scale(area: Area) -> f64 {
    (f64::from(area.height) / 980.0).clamp(0.6, 3.0)
}

fn corner(area: Area) -> Area {
    let factor = scale(area);
    let width = area.width.min((800.0 * factor) as i32);
    let height = area.height.min((620.0 * factor) as i32);
    Area {
        x: area.x + area.width - width,
        y: area.y + area.height - height,
        width,
        height,
    }
}

fn launch(app: &AppHandle, kind: usize) {
    let Some(name) = KINDS.get(kind) else { return };
    let game = app.state::<Test>().game.lock().unwrap().clone();
    let area = game.as_ref().map_or_else(game::desktop, |game| game.area);
    let before = game::foreground();
    let _ = app.emit_to(
        OVERLAY,
        "popup",
        Popup {
            kind,
            scale: scale(area),
        },
    );
    let app = app.clone();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(1500));
        let focus = match (&game, game::foreground() == before) {
            (Some(game), true) if game.window == before => "Fokus blieb beim Spiel",
            (_, true) => "Fokus unverändert, das Spiel war nicht im Vordergrund",
            (_, false) => "FOKUS HAT GEWECHSELT",
        };
        note(
            &app,
            &format!("{name}: {}. {focus}.", describe(game.as_ref())),
        );
    });
}

fn follow(app: &AppHandle, overlay: isize) {
    let mut placed = None;
    let mut raised = Instant::now();
    let mut fired = Instant::now();
    let mut shown = None;
    loop {
        let game = game::find();
        let area = corner(game.as_ref().map_or_else(game::desktop, |game| game.area));
        if placed != Some(area) || raised.elapsed() > Duration::from_secs(1) {
            game::put_on_top(overlay, area);
            placed = Some(area);
            raised = Instant::now();
        }
        let text = describe(game.as_ref());
        if shown.as_ref() != Some(&text) {
            note(app, &format!("Erkannt: {text}"));
            shown = Some(text.clone());
        }
        let _ = app.emit_to(CONTROL, "state", text);
        let test = app.state::<Test>();
        *test.game.lock().unwrap() = game;
        if test.auto.load(Ordering::Relaxed) && fired.elapsed() > AUTO_PAUSE {
            fired = Instant::now();
            launch(app, 0);
        }
        thread::sleep(Duration::from_millis(100));
    }
}

#[tauri::command]
fn fire(app: AppHandle, kind: usize) {
    launch(&app, kind);
}

#[tauri::command]
fn auto(test: State<'_, Test>, on: bool) {
    test.auto.store(on, Ordering::Relaxed);
}

#[tauri::command]
fn report(app: AppHandle, text: String) {
    note(&app, &text);
}

fn main() {
    if std::env::args().any(|argument| argument == "--probe") {
        println!("{:?} {:?}", game::find(), game::desktop());
        return;
    }
    tauri::Builder::default()
        .manage(Test::default())
        .invoke_handler(tauri::generate_handler![fire, auto, report])
        .on_window_event(|window, event| {
            if window.label() == CONTROL && matches!(event, WindowEvent::CloseRequested { .. }) {
                window.app_handle().exit(0);
            }
        })
        .setup(|app| {
            let overlay =
                WebviewWindowBuilder::new(app, OVERLAY, WebviewUrl::App("overlay.html".into()))
                    .title("CheevoPresence Overlay")
                    .inner_size(400.0, 300.0)
                    .transparent(true)
                    .decorations(false)
                    .shadow(false)
                    .resizable(false)
                    .skip_taskbar(true)
                    .always_on_top(true)
                    .focused(false)
                    .focusable(false)
                    .build()?;
            overlay.set_ignore_cursor_events(true)?;
            WebviewWindowBuilder::new(app, CONTROL, WebviewUrl::App("control.html".into()))
                .title("CheevoPresence Overlay-Test")
                .inner_size(620.0, 640.0)
                .build()?;
            let window = overlay.hwnd()?.0 as isize;
            let follower = app.handle().clone();
            thread::spawn(move || follow(&follower, window));
            let keys = app.handle().clone();
            thread::spawn(move || {
                hotkeys::listen(
                    KINDS.len(),
                    |index| {
                        note(&keys, &format!("Strg+Alt+{} ist schon belegt.", index + 1));
                    },
                    |index| launch(&keys, index),
                );
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("overlay test failed to start");
}
