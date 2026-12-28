use std::fs;
use std::path::PathBuf;

use cheevo_core::emulator::{Emulator, UserFolders};
use tempfile::TempDir;

struct Pc(TempDir);

impl Pc {
    fn new() -> Self {
        Self(TempDir::new().unwrap())
    }

    fn write(&self, path: &str, content: &str) -> PathBuf {
        let path = self.0.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, content).unwrap();
        path
    }

    fn program(&self) -> PathBuf {
        self.0.path().join("emulator/program.exe")
    }

    fn folders(&self) -> UserFolders {
        UserFolders {
            documents: Some(self.0.path().join("documents")),
            roaming: Some(self.0.path().join("roaming")),
        }
    }

    fn logs(&self, emulator: Emulator) -> bool {
        emulator.is_set_up(&self.program(), &self.folders())
    }

    fn turn_on(&self, emulator: Emulator) -> bool {
        emulator.set_up(&self.program(), &self.folders()).is_ok()
    }
}

#[test]
fn retroarch_keeps_its_other_settings_and_a_backup() {
    let pc = Pc::new();
    let old =
        "video_fullscreen = \"true\"\r\nlog_to_file = \"false\"\r\nfrontend_log_level = \"3\"\r\n";
    let file = pc.write("emulator/retroarch.cfg", old);
    assert!(!pc.logs(Emulator::RetroArch));
    assert!(pc.turn_on(Emulator::RetroArch));
    assert!(pc.logs(Emulator::RetroArch));
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "log_verbosity = \"true\"\r\nvideo_fullscreen = \"true\"\r\nlog_to_file = \"true\"\r\nfrontend_log_level = \"1\"\r\n"
    );
    let backup =
        pc.0.path()
            .join("emulator/retroarch.cfg.cheevopresence-backup");
    assert_eq!(fs::read_to_string(backup).unwrap(), old);
}

#[test]
fn retroarch_logs_infos_unless_told_otherwise() {
    let pc = Pc::new();
    pc.write(
        "emulator/retroarch.cfg",
        "log_verbosity = \"true\"\nlog_to_file = \"true\"\n",
    );
    assert!(pc.logs(Emulator::RetroArch));
}

#[test]
fn dolphin_changes_only_its_own_sections() {
    let pc = Pc::new();
    let file = pc.write(
        "roaming/Dolphin Emulator/Config/Logger.ini",
        "[Logs]\nCORE = True\n[Options]\nVerbosity = 1\n[Other]\nWriteToFile = False\n",
    );
    assert!(!pc.logs(Emulator::Dolphin));
    assert!(pc.turn_on(Emulator::Dolphin));
    assert!(pc.logs(Emulator::Dolphin));
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "[Logs]\nRetroAchievements = True\nCORE = True\n[Options]\nWriteToFile = True\nVerbosity = 4\n[Other]\nWriteToFile = False\n"
    );
}

#[test]
fn dolphin_is_asked_only_for_what_is_missing() {
    let pc = Pc::new();
    let config = "roaming/Dolphin Emulator/Config";
    pc.write(&format!("{config}/Logger.ini"), "[Logs]\n");
    assert!(pc.turn_on(Emulator::Dolphin));
    let graphics = pc.write(&format!("{config}/GFX.ini"), "[Settings]\nMSAA = 1\n");
    assert!(!pc.logs(Emulator::Dolphin));
    assert!(pc.turn_on(Emulator::Dolphin));
    assert!(pc.logs(Emulator::Dolphin));
    assert_eq!(
        fs::read_to_string(graphics).unwrap(),
        "[Settings]\nLogRenderTimeToFile = True\nMSAA = 1\n"
    );
    let backup =
        pc.0.path()
            .join(config)
            .join("Logger.ini.cheevopresence-backup");
    assert_eq!(fs::read_to_string(backup).unwrap(), "[Logs]\n");
}

#[test]
fn dolphin_gets_its_log_settings_when_it_has_none() {
    let pc = Pc::new();
    pc.write("roaming/Dolphin Emulator/Config/Dolphin.ini", "");
    assert!(!pc.logs(Emulator::Dolphin));
    assert!(pc.turn_on(Emulator::Dolphin));
    assert!(pc.logs(Emulator::Dolphin));
}

#[test]
fn ralibretro_is_ready_without_a_change() {
    let pc = Pc::new();
    assert!(pc.logs(Emulator::RALibretro));
    assert!(pc.turn_on(Emulator::RALibretro));
    assert_eq!(fs::read_dir(pc.0.path()).unwrap().count(), 0);
}

#[test]
fn an_emulator_without_settings_is_left_alone() {
    let pc = Pc::new();
    for emulator in [Emulator::RetroArch, Emulator::Dolphin] {
        assert!(!pc.logs(emulator));
        assert!(!pc.turn_on(emulator));
    }
    assert_eq!(fs::read_dir(pc.0.path()).unwrap().count(), 0);
}

#[test]
fn retroarch_waits_in_the_background_unless_told_not_to() {
    let pc = Pc::new();
    let waits = |emulator: Emulator| emulator.pauses_in_background(&pc.program(), &pc.folders());
    assert_eq!(
        [true, false, false],
        [Emulator::RetroArch, Emulator::Dolphin, Emulator::RALibretro].map(waits)
    );
    pc.write("emulator/retroarch.cfg", "pause_nonactive = \"false\"\n");
    assert!(!waits(Emulator::RetroArch));
}
