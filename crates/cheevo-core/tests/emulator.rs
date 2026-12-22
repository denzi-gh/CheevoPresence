use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use cheevo_core::emulator::{Emulator, Event, Tail, Watcher};
use tempfile::TempDir;

const DOLPHIN_START: &str = "37:19:114 Core\\AchievementManager.cpp:87 I[Achievements]: Game 3417 loaded, hardcore enabled\n";
const DOLPHIN_UNLOCK: &str = "41:07:532 Core\\AchievementManager.cpp:87 I[Achievements]: Awarding achievement 397616: Progress Is Progress!\n";

fn log(folder: &TempDir) -> PathBuf {
    folder.path().join("emulator.log")
}

fn append(path: &Path, text: &str) {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    file.write_all(text.as_bytes()).unwrap();
}

fn unlocked(id: u32, title: &str) -> Event {
    Event::Unlocked {
        id,
        title: title.to_owned(),
    }
}

fn retroarch(message: &str) -> Option<Event> {
    Event::parse(Emulator::RetroArch, &format!("[INFO] [RCHEEVOS] {message}"))
}

#[test]
fn both_emulators_report_an_unlock() {
    let expected = Some(unlocked(397616, "Progress Is Progress!"));
    assert_eq!(Event::parse(Emulator::Dolphin, DOLPHIN_UNLOCK), expected);
    for prefix in ["[INFO] [RCHEEVOS]", "[INFO] [RCHEEVOS]:", "[RCHEEVOS]"] {
        let line = format!("{prefix} Awarding achievement 397616: Progress Is Progress!\r");
        assert_eq!(Event::parse(Emulator::RetroArch, &line), expected);
    }
}

#[test]
fn game_and_score_messages_are_read() {
    assert_eq!(
        retroarch("Game 1 loaded, hardcore disabled, spectating"),
        Some(Event::GameLoaded {
            id: 1,
            hardcore: false,
            spectating: true
        })
    );
    assert_eq!(retroarch("Unloading game 1"), Some(Event::GameClosed));
    assert_eq!(
        retroarch("Hardcore enabled, waiting for reset"),
        Some(Event::HardcoreChanged(true))
    );
    for text in ["awarded", "awarded after 3 attempts"] {
        assert_eq!(
            retroarch(&format!("Achievement 9 {text}, new score: 12505")),
            Some(Event::Scored {
                achievement: 9,
                total: 12505
            })
        );
    }
}

#[test]
fn messages_that_are_no_unlock_are_ignored() {
    for message in [
        "Unlocked unofficial achievement 5: Test",
        "Spectated achievement 5: Test",
        "Achievement 5 unlock blocked by client",
        "Error awarding achievement 5: timeout, retrying immediately",
        "Awarding achievement 99999999999: Too large",
        "Subset 12 loaded",
    ] {
        assert_eq!(retroarch(message), None, "{message}");
    }
    let presence = "41:07:532 Core\\AchievementManager.cpp:493 I[Achievements]: Rich presence updated: Awarding achievement 5: Fake";
    assert_eq!(Event::parse(Emulator::Dolphin, presence), None);
    assert_eq!(
        Event::parse(Emulator::RetroArch, "[INFO] Awarding achievement 5: Fake"),
        None
    );
}

#[test]
fn old_lines_restore_the_session_without_reporting_unlocks() {
    let folder = TempDir::new().unwrap();
    append(&log(&folder), DOLPHIN_START);
    append(&log(&folder), DOLPHIN_UNLOCK);

    let mut watcher = Watcher::attach(Emulator::Dolphin, log(&folder)).unwrap();

    assert_eq!(watcher.session().game_id, Some(3417));
    assert!(watcher.session().hardcore);
    assert_eq!(watcher.poll().unwrap(), []);
}

#[test]
fn new_unlocks_are_reported_once() {
    let folder = TempDir::new().unwrap();
    append(&log(&folder), DOLPHIN_START);
    let mut watcher = Watcher::attach(Emulator::Dolphin, log(&folder)).unwrap();

    append(&log(&folder), DOLPHIN_UNLOCK);
    append(&log(&folder), DOLPHIN_UNLOCK);
    assert_eq!(
        watcher.poll().unwrap(),
        [unlocked(397616, "Progress Is Progress!")]
    );

    append(&log(&folder), DOLPHIN_START);
    append(&log(&folder), DOLPHIN_UNLOCK);
    assert_eq!(watcher.poll().unwrap().len(), 2);
}

#[test]
fn a_log_created_later_is_read_from_its_start() {
    let folder = TempDir::new().unwrap();
    let mut watcher = Watcher::attach(Emulator::Dolphin, log(&folder)).unwrap();
    append(&log(&folder), DOLPHIN_START);
    append(&log(&folder), DOLPHIN_UNLOCK);
    assert_eq!(watcher.poll().unwrap().len(), 2);
}

#[test]
fn half_written_lines_wait_for_their_end() {
    let folder = TempDir::new().unwrap();
    let mut tail = Tail::new(log(&folder));
    append(&log(&folder), "first\nPok");
    assert_eq!(tail.read_lines().unwrap(), ["first"]);
    append(&log(&folder), "émon\r\n");
    assert_eq!(tail.read_lines().unwrap(), ["Pokémon"]);
}

#[test]
fn a_restarted_log_is_read_again_even_when_it_is_longer() {
    let folder = TempDir::new().unwrap();
    let mut tail = Tail::new(log(&folder));
    append(&log(&folder), "old session\n");
    tail.read_lines().unwrap();

    fs::write(log(&folder), "new\n").unwrap();
    assert_eq!(tail.read_lines().unwrap(), ["new"]);

    fs::write(log(&folder), "a much longer third session\nline\n").unwrap();
    assert_eq!(
        tail.read_lines().unwrap(),
        ["a much longer third session", "line"]
    );
}
