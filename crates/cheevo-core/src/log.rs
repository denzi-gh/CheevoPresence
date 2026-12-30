use std::collections::BTreeSet;
use std::fmt::{self, Display};
use std::sync::{LazyLock, Mutex, PoisonError};

use regex::{Captures, Regex};

pub use tracing;

pub const TARGET: &str = "cheevo";
pub const REDACTED: &str = "<redacted>";

const MAX_VALUE_CHARS: usize = 4096;
const MIN_SECRET_CHARS: usize = 4;

static URL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)\bhttps?://[^\s<>"']+"#).expect("valid pattern"));

static ASSIGNMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r#"(?i)(?P<key>['"]?(?:x[_-]?api[_-]?key|apikey_protected|api[_-]?key|"#,
        r#"access[_-]?token|auth[_-]?token|token|authorization|password|secret)['"]?\s*[:=]\s*)"#,
        r#"(?:Bearer\s+[^\s,}\]]+|'[^']*'|"[^"]*"|[^\s,}\]]+)"#,
    ))
    .expect("valid pattern")
});

static SECRETS: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Area {
    Startup,
    Platform,
    Paths,
    Config,
    Tray,
    Settings,
    Ipc,
    Discord,
    Ra,
    Worker,
    Popup,
    Update,
    Autostart,
    Shutdown,
    Error,
}

impl Area {
    pub fn tag(self) -> &'static str {
        match self {
            Self::Startup => "STARTUP",
            Self::Platform => "PLATFORM",
            Self::Paths => "PATHS",
            Self::Config => "CONFIG",
            Self::Tray => "TRAY",
            Self::Settings => "SETTINGS",
            Self::Ipc => "IPC",
            Self::Discord => "DISCORD",
            Self::Ra => "RA",
            Self::Worker => "WORKER",
            Self::Popup => "POPUP",
            Self::Update => "UPDATE",
            Self::Autostart => "AUTOSTART",
            Self::Shutdown => "SHUTDOWN",
            Self::Error => "ERROR",
        }
    }
}

impl Display for Area {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.tag())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    None,
    Bool(bool),
    Text(String),
}

impl Value {
    fn render(&self) -> String {
        match self {
            Self::None => "none".to_owned(),
            Self::Bool(true) => "True".to_owned(),
            Self::Bool(false) => "False".to_owned(),
            Self::Text(text) => render_text(text),
        }
    }
}

impl From<bool> for Value {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl<T: Into<Value>> From<Option<T>> for Value {
    fn from(value: Option<T>) -> Self {
        value.map_or(Self::None, Into::into)
    }
}

macro_rules! text_values {
    ($($kind:ty),+) => {
        $(impl From<$kind> for Value {
            fn from(value: $kind) -> Self {
                Self::Text(value.to_string())
            }
        })+
    };
}

text_values!(&str, String, &String, u16, u32, u64, usize, i32, i64);

impl From<&std::path::Path> for Value {
    fn from(value: &std::path::Path) -> Self {
        Self::Text(value.display().to_string())
    }
}

#[macro_export]
macro_rules! log_event {
    ($level:expr, $area:expr, $event:expr $(, $key:ident = $value:expr)* $(,)?) => {
        $crate::log::tracing::event!(
            target: $crate::log::TARGET,
            $level,
            "{}",
            $crate::log::format_event(
                $area,
                $event,
                &[$((stringify!($key), $crate::log::Value::from($value))),*],
            )
        )
    };
}

pub fn format_event(area: Area, event: &str, fields: &[(&str, Value)]) -> String {
    let mut line = format!("[{area}] {event}");
    for (key, value) in fields {
        let value = if is_sensitive(key) {
            REDACTED.to_owned()
        } else {
            value.render()
        };
        line.push(' ');
        line.push_str(key);
        line.push('=');
        line.push_str(&value);
    }
    line
}

pub fn register_secret(value: &str) {
    let secret = value.trim();
    if secret.chars().count() >= MIN_SECRET_CHARS {
        SECRETS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(secret.to_owned());
    }
}

pub fn redact(text: &str) -> String {
    let text = URL.replace_all(text, |found: &Captures| {
        let url = &found[0];
        url[..url.find(['?', '#']).unwrap_or(url.len())].to_owned()
    });
    let mut text = ASSIGNMENT
        .replace_all(&text, |found: &Captures| {
            format!("{}{REDACTED}", &found["key"])
        })
        .into_owned();
    let secrets = SECRETS.lock().unwrap_or_else(PoisonError::into_inner);
    let mut secrets: Vec<&String> = secrets.iter().collect();
    secrets.sort_by_key(|secret| std::cmp::Reverse(secret.len()));
    for secret in secrets {
        text = text.replace(secret.as_str(), REDACTED);
    }
    text
}

fn is_sensitive(key: &str) -> bool {
    let key: String = key
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|character| character.to_ascii_lowercase())
        .collect();
    !key.ends_with("present")
        && (key.contains("apikey")
            || key == "authorization"
            || ["password", "secret", "token"]
                .iter()
                .any(|suffix| key.ends_with(suffix)))
}

fn render_text(text: &str) -> String {
    let mut text = escape_controls(&redact(text));
    if let Some((end, _)) = text.char_indices().nth(MAX_VALUE_CHARS) {
        text.truncate(end);
        text.push_str("...<truncated>");
    }
    let quoted = text.is_empty()
        || text.contains(|character: char| character.is_whitespace() || "=\"".contains(character));
    if quoted {
        format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        text
    }
}

fn escape_controls(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            _ if character.is_ascii_control() => {
                escaped.push_str(&format!("\\x{:02x}", character as u32));
            }
            _ => escaped.push(character),
        }
    }
    escaped
}
