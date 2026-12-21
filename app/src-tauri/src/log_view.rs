use std::fs::File;
use std::io::{self, ErrorKind, Read, Seek, SeekFrom};
use std::path::Path;

use serde::Serialize;

const TAIL_BYTES: u64 = 256 * 1024;
const MAX_LINES: usize = 1000;
const TIME_LENGTH: usize = "2026-12-21 22:42:12,364".len();

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LogLine {
    time: String,
    level: String,
    area: String,
    event: String,
    fields: String,
}

pub fn read(path: &Path) -> io::Result<Vec<LogLine>> {
    let mut file = match File::open(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        file => file?,
    };
    let start = file.metadata()?.len().saturating_sub(TAIL_BYTES);
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    let text = String::from_utf8_lossy(&bytes);
    let mut lines = parse_all(&text);
    let extra = lines.len().saturating_sub(MAX_LINES);
    lines.drain(..extra);
    Ok(lines)
}

fn parse_all(text: &str) -> Vec<LogLine> {
    let mut lines: Vec<LogLine> = Vec::new();
    for raw in text.lines() {
        if let Some(line) = parse(raw) {
            lines.push(line);
        } else if let Some(last) = lines.last_mut() {
            last.fields.push('\n');
            last.fields.push_str(raw);
        }
    }
    lines
}

fn parse(raw: &str) -> Option<LogLine> {
    let (time, rest) = raw.split_at_checked(TIME_LENGTH)?;
    let is_time = time
        .bytes()
        .all(|byte| byte.is_ascii_digit() || b"-:, ".contains(&byte));
    let (level, rest) = rest.strip_prefix(' ')?.split_once(' ')?;
    let (_, rest) = rest.split_once(": [")?;
    let (area, rest) = rest.split_once("] ")?;
    let (event, fields) = rest.split_once(' ').unwrap_or((rest, ""));
    is_time.then(|| LogLine {
        time: time.to_owned(),
        level: level.to_owned(),
        area: area.to_owned(),
        event: event.to_owned(),
        fields: fields.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn line(event: &str, fields: &str) -> LogLine {
        LogLine {
            time: "2026-12-21 13:05:00,120".to_owned(),
            level: "WARNING".to_owned(),
            area: "RA".to_owned(),
            event: event.to_owned(),
            fields: fields.to_owned(),
        }
    }

    #[test]
    fn lines_of_both_apps_split_into_columns() {
        let text = concat!(
            "2026-12-21 13:05:00,120 WARNING cheevopresence::runtime::worker: [RA] request_failed ",
            "detail=\"API error: [500] oops\" retry_sec=60\n",
            "2026-12-21 13:05:00,120 WARNING desktop.runtime.worker: [RA] retrying\n",
        );
        let fields = "detail=\"API error: [500] oops\" retry_sec=60";
        assert_eq!(
            [line("request_failed", fields), line("retrying", "")],
            *parse_all(text)
        );
    }

    #[test]
    fn other_lines_belong_to_the_entry_before() {
        let text = concat!(
            "cut off [RA] line\n",
            "2026-12-21 13:05:00,120 WARNING app: [RA] crashed kind=x\n",
            "Traceback (most recent call last):\n",
            "  File \"worker.py\"\n",
        );
        let fields = "kind=x\nTraceback (most recent call last):\n  File \"worker.py\"";
        assert_eq!([line("crashed", fields)], *parse_all(text));
    }

    #[test]
    fn only_the_newest_lines_of_a_long_file_are_read() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("cheevo.log");
        assert_eq!(Vec::<LogLine>::new(), read(&path).unwrap());
        let text: String = (0..9000)
            .map(|number| format!("2026-12-21 13:05:00,120 WARNING app: [RA] event_{number}\n"))
            .collect();
        fs::write(&path, text).unwrap();
        let lines = read(&path).unwrap();
        assert_eq!(MAX_LINES, lines.len());
        assert_eq!(line("event_8000", ""), lines[0]);
        assert_eq!(line("event_8999", ""), lines[999]);
    }
}
