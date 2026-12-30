use std::fs::File;
use std::io::{self, ErrorKind, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

const MARK_BYTES: usize = 64;
const MAX_LINE_BYTES: usize = 64 * 1024;

#[derive(Debug)]
pub struct Tail {
    path: PathBuf,
    offset: u64,
    mark: Vec<u8>,
    pending: Vec<u8>,
}

impl Tail {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            offset: 0,
            mark: Vec::new(),
            pending: Vec::new(),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn read_lines(&mut self) -> io::Result<Vec<String>> {
        let mut file = match File::open(&self.path) {
            Err(error) if error.kind() == ErrorKind::NotFound => {
                self.restart();
                return Ok(Vec::new());
            }
            file => file?,
        };
        if !self.continues(&mut file)? {
            self.restart();
        }
        file.seek(SeekFrom::Start(self.offset))?;
        let mut fresh = Vec::new();
        file.read_to_end(&mut fresh)?;
        self.offset += fresh.len() as u64;
        self.mark.extend_from_slice(&fresh);
        self.mark
            .drain(..self.mark.len().saturating_sub(MARK_BYTES));
        self.pending.extend_from_slice(&fresh);
        Ok(self.complete_lines())
    }

    fn restart(&mut self) {
        self.offset = 0;
        self.mark.clear();
        self.pending.clear();
    }

    fn continues(&self, file: &mut File) -> io::Result<bool> {
        if file.metadata()?.len() < self.offset {
            return Ok(false);
        }
        let mut before = vec![0; self.mark.len()];
        file.seek(SeekFrom::Start(self.offset - self.mark.len() as u64))?;
        match file.read_exact(&mut before) {
            Err(error) if error.kind() == ErrorKind::UnexpectedEof => Ok(false),
            result => result.map(|()| before == self.mark),
        }
    }

    fn complete_lines(&mut self) -> Vec<String> {
        let Some(end) = self.pending.iter().rposition(|byte| *byte == b'\n') else {
            if self.pending.len() > MAX_LINE_BYTES {
                self.pending.clear();
            }
            return Vec::new();
        };
        let rest = self.pending.split_off(end + 1);
        let complete = std::mem::replace(&mut self.pending, rest);
        String::from_utf8_lossy(&complete)
            .lines()
            .map(str::to_owned)
            .collect()
    }
}
