use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use cheevo_core::emulator::{Emulator, Event, Frames, Tail, Watcher};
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
fn leaderboard_attempts_are_read() {
    let title = "Any% (Glitchless): Act 1".to_owned();
    assert_eq!(
        retroarch(&format!("Leaderboard 104370 started: {title}")),
        Some(Event::LeaderboardStarted {
            id: 104370,
            title: title.clone()
        })
    );
    assert_eq!(
        retroarch(&format!("Leaderboard 104370 canceled: {title}")),
        Some(Event::LeaderboardFailed {
            id: 104370,
            title: title.clone()
        })
    );
    for (score, value) in [("1:23.45", 8345), ("001234", 1234), ("-5", -5)] {
        assert_eq!(
            retroarch(&format!(
                "Submitting {score} ({value}) for leaderboard 104370: {title}"
            )),
            Some(Event::LeaderboardSubmitted {
                id: 104370,
                title: title.clone(),
                score: score.to_owned(),
                value
            })
        );
    }
    let line = "41:07:532 Core\\AchievementManager.cpp:78 I[RetroAchievements]: Leaderboard 7 started: Lap";
    assert_eq!(
        Event::parse(Emulator::Dolphin, line),
        Some(Event::LeaderboardStarted {
            id: 7,
            title: "Lap".to_owned()
        })
    );
}

#[test]
fn an_attempt_that_is_not_sent_is_over() {
    for message in [
        "Leaderboard 5 entry submission not allowed in softcore",
        "Leaderboard 5 entry submission not allowed in casual mode",
        "Leaderboard 5 entry submission blocked by client",
        "Spectated 1:23.45 (8345) for leaderboard 5: Lap",
    ] {
        assert_eq!(
            retroarch(message),
            Some(Event::LeaderboardNotSent { id: 5 }),
            "{message}"
        );
    }
}

#[test]
fn ralibretro_lines_are_read() {
    let ralibretro = |line: &str| Event::parse(Emulator::RALibretro, line);
    assert_eq!(
        ralibretro("111226.349|INFO| Game 9405 loaded, hardcore disabled\r"),
        Some(Event::GameLoaded {
            id: 9405,
            hardcore: false,
            spectating: false
        })
    );
    assert_eq!(
        ralibretro("111348.456|INFO| Leaderboard 165042 started: Huntsman Boss Stage Speedrun"),
        Some(Event::LeaderboardStarted {
            id: 165042,
            title: "Huntsman Boss Stage Speedrun".to_owned()
        })
    );
    assert_eq!(
        ralibretro("111226.349|INFO| Rich presence: Awarding achievement 5: Fake"),
        None
    );
    assert_eq!(ralibretro("Awarding achievement 5: Fake"), None);
}

#[test]
fn a_new_start_of_ralibretro_forgets_the_game_of_the_last_one() {
    let folder = TempDir::new().unwrap();
    append(
        &log(&folder),
        "111226.349|INFO| Game 9405 loaded, hardcore enabled\r\n\r\n182400.000|INFO| Log started at 09/24/26 18:24:00\r\n",
    );
    let watcher = Watcher::attach(Emulator::RALibretro, log(&folder)).unwrap();
    assert_eq!(watcher.session().game_id, None);
    assert!(!watcher.session().hardcore);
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
        "Leaderboard 5 submission 100 completed after 2 attempts",
        "Error submitting leaderboard entry 5: timeout, retrying immediately",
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

#[test]
fn dolphin_counts_the_time_in_the_game_by_its_frames() {
    for (took, frames, passed) in [
        ("16.68335000\n", 60, Duration::from_secs(1)),
        ("20.00000000\n", 50, Duration::from_secs(1)),
        ("20.00000000\n", 25, Duration::from_millis(500)),
    ] {
        let folder = TempDir::new().unwrap();
        let times = folder.path().join("vblank_times.txt");
        append(&times, &took.repeat(500));
        let mut counted = Frames::attach(Emulator::Dolphin, &log(&folder)).unwrap();
        assert_eq!(counted.passed(), None);
        append(&times, &"5.10000000\n".repeat(frames));
        assert_eq!(counted.passed(), Some(passed));
        assert_eq!(counted.passed(), Some(Duration::ZERO));
    }
}

#[test]
fn only_dolphin_writes_its_frames_down() {
    let folder = TempDir::new().unwrap();
    for emulator in [Emulator::RetroArch, Emulator::RALibretro] {
        assert!(Frames::attach(emulator, &log(&folder)).is_none());
    }
}
