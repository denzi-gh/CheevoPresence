use std::{
    process::{Command, exit},
    sync::{OnceLock, mpsc},
    thread,
    time::{Duration, Instant},
};

use cheevo_core::secrets::{KeyFile, KeyStore};
use cheevo_core::storage::AppPaths;
use tauri::{AppHandle, Emitter, Manager, Runtime, WebviewWindow};

use crate::args::{Smoke, TRAY_FLAG};
use crate::runtime::{Snapshot, Status};
use crate::updates::UpdateStatus;
use crate::{AppUpdates, SNAPSHOT_EVENT, tray, window};

const STEP_TIMEOUT: Duration = Duration::from_secs(20);
const TOTAL_TIMEOUT: Duration = Duration::from_secs(90);
const POLL: Duration = Duration::from_millis(100);

const UI_READY: &str = r#"
    document.querySelectorAll(".mosaic .cell").length === 56 &&
    document.getElementById("status-title").textContent === "Not connected" &&
    document.documentElement.dataset.theme === "graphite" &&
    !document.querySelector("[inert]") &&
    !document.getElementById("panel-account").hidden &&
    document.getElementById("update-title").textContent.startsWith("CheevoPresence ") &&
    [...document.fonts].some((font) => font.status === "loaded")
"#;

const UI_UPDATED: &str = r#"document.getElementById("status-title").textContent === "Not playing""#;

const TABS: [&str; 4] = ["presence", "account", "app", "logs"];
const LOG_SHOWN: &str = r##"document.querySelectorAll("#log .log-line").length > 0"##;
const SETTING: &str = "show_total_playtime";

type Step = Result<(), String>;

static RESULT: OnceLock<Step> = OnceLock::new();

pub fn paths() -> AppPaths {
    let folder = std::env::temp_dir().join(format!("cheevopresence-smoke-{}", std::process::id()));
    AppPaths {
        log_dir: folder.join("logs"),
        config_dir: folder,
    }
}

pub fn key_store(paths: &AppPaths) -> Box<dyn KeyStore> {
    Box::new(KeyFile::new(paths.key_file()))
}

pub fn start(app: AppHandle, kind: Smoke) {
    thread::spawn(|| {
        thread::sleep(TOTAL_TIMEOUT);
        eprintln!("smoke_failed reason=timeout");
        exit(2);
    });
    thread::spawn(move || {
        let result = match kind {
            Smoke::Interface => run(&app),
            Smoke::Update => update(&app),
        };
        let _ = RESULT.set(result);
        app.exit(0);
    });
}

pub fn finish(kind: Smoke) {
    match RESULT.get() {
        Some(Ok(())) => {
            println!("smoke_passed");
            exit(0);
        }
        None if kind == Smoke::Update => {}
        result => {
            eprintln!("smoke_failed {result:?}");
            exit(1);
        }
    }
}

fn update(app: &AppHandle) -> Step {
    let updates = app.state::<AppUpdates>();
    wait_until("look for an update", || {
        Ok(updates.view().status != UpdateStatus::Checking)
    })?;
    match updates.view().status {
        UpdateStatus::UpToDate => return Ok(()),
        UpdateStatus::Available { .. } => {}
        status => return Err(format!("{status:?}")),
    }
    tauri::async_runtime::block_on(updates.install());
    match updates.view().status {
        UpdateStatus::Failed { reason, .. } => Err(format!("{reason:?}")),
        _ => wait_until("restart", || Ok(false)),
    }
}

fn run<R: Runtime>(app: &AppHandle<R>) -> Step {
    let main = app
        .get_webview_window(window::MAIN)
        .ok_or("the main window is missing")?;
    check(app.tray_by_id(tray::TRAY_ID).is_some(), "no tray icon")?;
    check(!visible(&main)?, "the window opened on its own")?;

    window::show(app);
    wait_until("show the window", || visible(&main))?;
    wait_until("load the interface", || holds(&main, UI_READY))?;
    use_interface(app, &main)?;
    let update = Snapshot {
        status: Status::NotPlaying,
        ..Snapshot::default()
    };
    app.emit(SNAPSHOT_EVENT, update)
        .map_err(|error| error.to_string())?;
    wait_until("update the interface", || holds(&main, UI_UPDATED))?;

    close(&main)?;

    start_again(&[TRAY_FLAG])?;
    thread::sleep(Duration::from_secs(1));
    check(
        !visible(&main)?,
        "a second start with --tray opened the window",
    )?;

    start_again(&[])?;
    wait_until("show the window after a second start", || visible(&main))?;

    close(&main)
}

fn use_interface<R: Runtime>(app: &AppHandle<R>, main: &WebviewWindow<R>) -> Step {
    for tab in TABS {
        click(main, &format!("#tab-{tab}"))?;
        let opened = format!(r#"!document.getElementById("panel-{tab}").hidden"#);
        wait_until(&format!("open the {tab} tab"), || holds(main, &opened))?;
    }
    wait_until("show the log", || holds(main, LOG_SHOWN))?;

    let config = app.state::<AppPaths>().config_file();
    click(main, &format!("[data-setting={SETTING}]"))?;
    let turned_off = format!("\"{SETTING}\": false");
    wait_until("save a setting", || {
        Ok(std::fs::read_to_string(&config).is_ok_and(|text| text.contains(&turned_off)))
    })
}

fn click<R: Runtime>(main: &WebviewWindow<R>, selector: &str) -> Step {
    main.eval(format!(r#"document.querySelector("{selector}").click()"#))
        .map_err(|error| error.to_string())
}

fn close<R: Runtime>(main: &WebviewWindow<R>) -> Step {
    main.close().map_err(|error| error.to_string())?;
    wait_until("hide the window on close", || visible(main).map(|v| !v))
}

fn start_again(args: &[&str]) -> Step {
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let mut second = Command::new(exe)
        .args(args)
        .spawn()
        .map_err(|error| error.to_string())?;
    let started = Instant::now();
    while started.elapsed() < STEP_TIMEOUT {
        if let Some(status) = second.try_wait().map_err(|error| error.to_string())? {
            return check(status.success(), "the second start failed");
        }
        thread::sleep(POLL);
    }
    let _ = second.kill();
    Err("the second start kept running".into())
}

fn holds<R: Runtime>(main: &WebviewWindow<R>, condition: &str) -> Result<bool, String> {
    let (sender, receiver) = mpsc::channel();
    main.eval_with_callback(condition, move |result| {
        let _ = sender.send(result == "true");
    })
    .map_err(|error| error.to_string())?;
    Ok(receiver.recv_timeout(STEP_TIMEOUT).unwrap_or(false))
}

fn visible<R: Runtime>(main: &WebviewWindow<R>) -> Result<bool, String> {
    main.is_visible().map_err(|error| error.to_string())
}

fn check(ok: bool, reason: &str) -> Step {
    if ok { Ok(()) } else { Err(reason.into()) }
}

fn wait_until(what: &str, mut done: impl FnMut() -> Result<bool, String>) -> Step {
    let started = Instant::now();
    while started.elapsed() < STEP_TIMEOUT {
        if done()? {
            return Ok(());
        }
        thread::sleep(POLL);
    }
    Err(format!("timed out: {what}"))
}
