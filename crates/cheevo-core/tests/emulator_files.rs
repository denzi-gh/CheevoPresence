use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use cheevo_core::emulator::{Emulator, UserFolders};
use tempfile::TempDir;

struct Pc(TempDir);

impl Pc {
    fn new() -> Self {
        Self(TempDir::new().unwrap())
    }

    fn write(&self, path: &str, content: &str, age: u64) -> PathBuf {
        let path = self.0.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, content).unwrap();
        let changed = SystemTime::now() - Duration::from_secs(age);
        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(changed).unwrap();
        path
    }

    fn find(&self, emulator: Emulator) -> Option<PathBuf> {
        let folder = |name: &str| Some(self.0.path().join(name));
        let folders = UserFolders {
            documents: folder("documents"),
            roaming: folder("roaming"),
        };
        emulator.log_file(&self.0.path().join("emulator/program.exe"), &folders)
    }
}

#[test]
fn programs_are_recognised_by_name() {
    for (name, expected) in [
        ("retroarch.exe", Some(Emulator::RetroArch)),
        ("RetroArch_debug.exe", Some(Emulator::RetroArch)),
        ("Dolphin.exe", Some(Emulator::Dolphin)),
        ("RALibretro.exe", Some(Emulator::RALibretro)),
        ("explorer.exe", None),
    ] {
        assert_eq!(Emulator::from_program(name), expected, "{name}");
    }
}

#[test]
fn retroarch_uses_the_newest_log_in_its_folder() {
    let pc = Pc::new();
    assert_eq!(pc.find(Emulator::RetroArch), None);
    pc.write("emulator/logs/retroarch.log", "", 60);
    pc.write("emulator/logs/other.log", "", 0);
    let newest = pc.write("emulator/logs/retroarch__2026_12_22__12_00_00.log", "", 5);
    assert_eq!(pc.find(Emulator::RetroArch), Some(newest));
}

#[test]
fn retroarch_follows_its_configured_folder() {
    let pc = Pc::new();
    pc.write("emulator/logs/retroarch.log", "", 0);
    let inside = pc.write("emulator/mine/retroarch.log", "", 9);
    pc.write("emulator/retroarch.cfg", "log_dir = \":/mine\"\n", 0);
    assert_eq!(pc.find(Emulator::RetroArch), Some(inside));

    let outside = pc.write("elsewhere/retroarch.log", "", 9);
    let folder = outside.parent().map(Path::display).unwrap().to_string();
    pc.write(
        "emulator/retroarch.cfg",
        &format!("log_dir = \"{folder}\"\n"),
        0,
    );
    assert_eq!(pc.find(Emulator::RetroArch), Some(outside));

    pc.write("emulator/retroarch.cfg", "log_dir = \"default\"\n", 0);
    assert!(
        pc.find(Emulator::RetroArch)
            .unwrap()
            .ends_with("logs/retroarch.log")
    );
}

#[test]
fn ralibretro_logs_next_to_itself() {
    let pc = Pc::new();
    let log = pc.0.path().join("emulator/RACache/RALog.txt");
    assert_eq!(pc.find(Emulator::RALibretro), Some(log));
}

#[test]
fn dolphin_uses_its_newest_user_folder_unless_it_is_portable() {
    let pc = Pc::new();
    let old = pc.write("documents/Dolphin Emulator/Logs/dolphin.log", "", 60);
    assert_eq!(pc.find(Emulator::Dolphin), Some(old));
    let new = pc.write("roaming/Dolphin Emulator/Logs/dolphin.log", "", 5);
    assert_eq!(pc.find(Emulator::Dolphin), Some(new));

    pc.write("emulator/portable.txt", "", 0);
    assert_eq!(pc.find(Emulator::Dolphin), None);
    let portable = pc.write("emulator/User/Logs/dolphin.log", "", 90);
    assert_eq!(pc.find(Emulator::Dolphin), Some(portable));
}
