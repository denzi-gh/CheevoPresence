use std::env;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::panic;
use std::path::PathBuf;
use std::sync::Mutex;

use cheevo_core::config::LogLevel;
use cheevo_core::log::tracing::{Event, Level, Subscriber, subscriber};
use cheevo_core::log::{Area, TARGET};
use cheevo_core::log_event;
use cheevo_core::storage::AppPaths;
use time::OffsetDateTime;
use time::format_description::BorrowedFormatItem;
use time::macros::format_description;
use tracing_subscriber::filter::Targets;
use tracing_subscriber::fmt::format::Writer;
use tracing_subscriber::fmt::{FmtContext, FormatEvent, FormatFields};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::registry::LookupSpan;
use tracing_subscriber::{Layer, Registry, reload};

const MAX_BYTES: u64 = 2 * 1024 * 1024;
const OLD_FILES: u32 = 5;
const LEVEL_ENV: &str = "CHEEVO_LOG_LEVEL";
const TIMESTAMP: &[BorrowedFormatItem] =
    format_description!("[year]-[month]-[day] [hour]:[minute]:[second],[subsecond digits:3]");

pub struct Logging {
    filter: reload::Handle<Targets, Registry>,
}

impl Logging {
    pub fn start(paths: &AppPaths) -> Self {
        let file = LogFile::new(paths.log_file(), MAX_BYTES);
        let (logging, subscriber) = Self::build(file);
        let _ = subscriber::set_global_default(subscriber);
        log_panics();
        logging.set_level(LogLevel::default());
        log_event!(
            Level::INFO,
            Area::Startup,
            "app_started",
            version = env!("CARGO_PKG_VERSION"),
            system = env::consts::OS,
            machine = env::consts::ARCH,
            desktop = env::var("XDG_CURRENT_DESKTOP").ok(),
            session_type = env::var("XDG_SESSION_TYPE").ok(),
        );
        log_event!(
            Level::INFO,
            Area::Paths,
            "resolved",
            config_dir = paths.config_dir.as_path(),
            log_dir = paths.log_dir.as_path(),
        );
        logging
    }

    pub fn set_level(&self, level: LogLevel) {
        let requested = env::var(LEVEL_ENV).ok();
        let level = requested.as_deref().and_then(parse_level).unwrap_or(level);
        let _ = self.filter.reload(targets(level));
    }

    fn build(file: LogFile) -> (Self, impl Subscriber + Send + Sync) {
        let (filter, handle) = reload::Layer::new(targets(LogLevel::default()));
        let layer = tracing_subscriber::fmt::layer()
            .with_ansi(false)
            .event_format(Line)
            .with_writer(Mutex::new(file))
            .with_filter(filter);
        (Self { filter: handle }, Registry::default().with(layer))
    }
}

fn targets(level: LogLevel) -> Targets {
    Targets::new().with_target(TARGET, Level::from(level))
}

fn parse_level(name: &str) -> Option<LogLevel> {
    match name.trim().to_ascii_uppercase().as_str() {
        "ERROR" => Some(LogLevel::Error),
        "WARNING" => Some(LogLevel::Warning),
        "INFO" => Some(LogLevel::Info),
        "DEBUG" => Some(LogLevel::Debug),
        _ => None,
    }
}

fn log_panics() {
    let default = panic::take_hook();
    panic::set_hook(Box::new(move |panic| {
        log_event!(
            Level::ERROR,
            Area::Error,
            "panic",
            location = panic.location().map(ToString::to_string),
            detail = panic.payload_as_str(),
        );
        default(panic);
    }));
}

struct Line;

impl<S, N> FormatEvent<S, N> for Line
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(
        &self,
        context: &FmtContext<'_, S, N>,
        mut writer: Writer<'_>,
        event: &Event<'_>,
    ) -> fmt::Result {
        let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
        let metadata = event.metadata();
        let level = match *metadata.level() {
            Level::WARN => "WARNING",
            ref level => level.as_str(),
        };
        let time = now.format(TIMESTAMP).map_err(|_| fmt::Error)?;
        let source = metadata.module_path().unwrap_or(TARGET);
        write!(writer, "{time} {level} {source}: ")?;
        context.format_fields(writer.by_ref(), event)?;
        writeln!(writer)
    }
}

struct LogFile {
    path: PathBuf,
    max_bytes: u64,
    open: Option<(File, u64)>,
}

impl LogFile {
    fn new(path: PathBuf, max_bytes: u64) -> Self {
        Self {
            path,
            max_bytes,
            open: None,
        }
    }

    fn open(&self) -> io::Result<(File, u64)> {
        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)?;
        }
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        let size = file.metadata()?.len();
        Ok((file, size))
    }

    fn rotate(&self) {
        let old = |number: u32| {
            let mut path = self.path.clone().into_os_string();
            path.push(format!(".{number}"));
            PathBuf::from(path)
        };
        for number in (1..OLD_FILES).rev() {
            let _ = fs::rename(old(number), old(number + 1));
        }
        let _ = fs::rename(&self.path, old(1));
    }
}

impl Write for LogFile {
    fn write(&mut self, line: &[u8]) -> io::Result<usize> {
        let mut open = match self.open.take() {
            Some(open) => open,
            None => self.open()?,
        };
        let length = line.len() as u64;
        if open.1 > 0 && open.1 + length > self.max_bytes {
            drop(open);
            self.rotate();
            open = self.open()?;
        }
        open.0.write_all(line)?;
        open.1 += length;
        self.open = Some(open);
        Ok(line.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use cheevo_core::log::tracing;
    use cheevo_core::secrets::ApiKey;
    use regex::Regex;

    use super::*;

    fn logged(action: impl FnOnce(&Logging)) -> String {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("logs/cheevo.log");
        let (logging, subscriber) = Logging::build(LogFile::new(path.clone(), MAX_BYTES));
        subscriber::with_default(subscriber, || action(&logging));
        fs::read_to_string(path).unwrap_or_default()
    }

    #[test]
    fn a_line_looks_like_in_1_5() {
        let text = logged(|_| {
            log_event!(Level::WARN, Area::Ra, "request_failed", wait_sec = 60_u32);
        });
        let line = Regex::new(concat!(
            r"^\d{4}-\d\d-\d\d \d\d:\d\d:\d\d,\d{3} WARNING ",
            r"cheevopresence::logging::tests: \[RA\] request_failed wait_sec=60\n$",
        ));
        assert!(line.unwrap().is_match(&text), "{text}");
    }

    #[test]
    fn the_level_can_change_while_running() {
        let text = logged(|logging| {
            for level in [LogLevel::Info, LogLevel::Debug, LogLevel::Error] {
                logging.set_level(level);
                log_event!(
                    Level::DEBUG,
                    Area::Worker,
                    "debug",
                    at = format!("{level:?}")
                );
                log_event!(Level::INFO, Area::Worker, "info", at = format!("{level:?}"));
            }
        });
        let events: Vec<&str> = text
            .lines()
            .map(|line| line.split_once("[WORKER] ").unwrap().1)
            .collect();
        assert_eq!(["info at=Info", "debug at=Debug", "info at=Debug"], *events);
    }

    #[test]
    fn other_crates_and_secrets_stay_out() {
        let key = ApiKey::new("AbC123xyz789").unwrap();
        let text = logged(|_| {
            tracing::error!(target: "hyper", "a request");
            log_event!(Level::ERROR, Area::Error, "panic", detail = key.expose());
        });
        assert_eq!(1, text.lines().count());
        assert!(!text.contains(key.expose()), "{text}");
    }

    #[test]
    fn full_files_rotate_and_the_last_five_stay() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("cheevo.log");
        for number in 0..16 {
            let mut file = LogFile::new(path.clone(), 20);
            writeln!(file, "line {number:04}").unwrap();
        }
        let read = |name: &str| fs::read_to_string(folder.path().join(name)).unwrap();
        assert_eq!("line 0014\nline 0015\n", read("cheevo.log"));
        assert_eq!("line 0012\nline 0013\n", read("cheevo.log.1"));
        assert_eq!("line 0004\nline 0005\n", read("cheevo.log.5"));
        assert_eq!(6, fs::read_dir(folder.path()).unwrap().count());
    }

    #[test]
    fn the_environment_accepts_the_level_names_of_1_5() {
        assert_eq!(Some(LogLevel::Debug), parse_level(" debug "));
        assert_eq!(Some(LogLevel::Warning), parse_level("WARNING"));
        assert_eq!(None, parse_level("verbose"));
    }
}
