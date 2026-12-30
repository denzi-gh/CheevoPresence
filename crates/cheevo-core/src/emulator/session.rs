use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};

use super::{Emulator, Event, Tail};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Session {
    pub game_id: Option<u32>,
    pub hardcore: bool,
    pub spectating: bool,
    unlocked: BTreeSet<u32>,
}

impl Session {
    fn accept(&mut self, event: &Event) -> bool {
        match event {
            Event::GameLoaded {
                id,
                hardcore,
                spectating,
            } => {
                *self = Self {
                    game_id: Some(*id),
                    hardcore: *hardcore,
                    spectating: *spectating,
                    unlocked: BTreeSet::new(),
                };
                true
            }
            Event::GameClosed => {
                let running = self.game_id.is_some();
                *self = Self::default();
                running
            }
            Event::HardcoreChanged(hardcore) => {
                let changed = self.hardcore != *hardcore;
                self.hardcore = *hardcore;
                changed
            }
            Event::Reset => {
                self.unlocked.clear();
                true
            }
            Event::Unlocked { id, .. } => self.unlocked.insert(*id),
            Event::Scored { .. }
            | Event::LeaderboardStarted { .. }
            | Event::LeaderboardFailed { .. }
            | Event::LeaderboardSubmitted { .. }
            | Event::LeaderboardNotSent { .. } => true,
        }
    }
}

#[derive(Debug)]
pub struct Watcher {
    emulator: Emulator,
    tail: Tail,
    session: Session,
}

impl Watcher {
    pub fn attach(emulator: Emulator, path: impl Into<PathBuf>) -> io::Result<Self> {
        let mut watcher = Self {
            emulator,
            tail: Tail::new(path),
            session: Session::default(),
        };
        watcher.poll()?;
        Ok(watcher)
    }

    pub fn emulator(&self) -> Emulator {
        self.emulator
    }

    pub fn path(&self) -> &Path {
        self.tail.path()
    }

    pub fn session(&self) -> &Session {
        &self.session
    }

    pub fn poll(&mut self) -> io::Result<Vec<Event>> {
        let lines = self.tail.read_lines()?;
        Ok(lines
            .iter()
            .filter_map(|line| Event::parse(self.emulator, line))
            .filter(|event| self.session.accept(event))
            .collect())
    }
}
