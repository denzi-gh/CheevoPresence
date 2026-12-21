use std::io::Write;
use std::sync::{Arc, Mutex};

use cheevo_core::log::tracing::{self, Level};
use cheevo_core::log::{Area, REDACTED, Value, format_event, redact, register_secret};
use cheevo_core::log_event;

fn field(value: impl Into<Value>) -> String {
    format_event(Area::Error, "e", &[("v", value.into())])
        .strip_prefix("[ERROR] e v=")
        .expect("a rendered field")
        .to_owned()
}

#[derive(Clone, Default)]
struct Output(Arc<Mutex<Vec<u8>>>);

impl Output {
    fn text(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }
}

impl Write for Output {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn capture(level: Level, action: impl FnOnce()) -> String {
    let output = Output::default();
    let writer = output.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(level)
        .without_time()
        .with_target(false)
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    tracing::subscriber::with_default(subscriber, action);
    output.text()
}

#[test]
fn basic_event() {
    assert_eq!(
        "[TRAY] backend_selected backend=appindicator",
        format_event(
            Area::Tray,
            "backend_selected",
            &[("backend", "appindicator".into())]
        )
    );
}

#[test]
fn booleans_none_and_numbers() {
    assert_eq!(
        "[TRAY] modules_loaded gtk=True appindicator=False pipe=none count=2",
        format_event(
            Area::Tray,
            "modules_loaded",
            &[
                ("gtk", true.into()),
                ("appindicator", false.into()),
                ("pipe", None::<u32>.into()),
                ("count", 2_u32.into()),
            ]
        )
    );
}

#[test]
fn values_with_spaces_are_quoted() {
    assert_eq!("\"Ubuntu 24.04 LTS\"", field("Ubuntu 24.04 LTS"));
    assert_eq!("\"\"", field(""));
    assert_eq!(r#""say \"hi\"""#, field("say \"hi\""));
}

#[test]
fn sensitive_keys_are_redacted_in_any_case() {
    for key in [
        "apikey",
        "APIKey",
        "apikey_protected",
        "x-api-key",
        "token",
        "auth_token",
        "authorization",
        "password",
        "client_secret",
    ] {
        let line = format_event(Area::Ra, "poll", &[(key, "SUPERSECRET".into())]);
        assert_eq!(format!("[RA] poll {key}={REDACTED}"), line);
    }
    assert_eq!(
        "[CONFIG] load apikey_present=True",
        format_event(Area::Config, "load", &[("apikey_present", true.into())])
    );
}

#[test]
fn url_queries_are_stripped() {
    assert_eq!(
        "https://retroachievements.org/API/API_GetUserSummary.php",
        field("https://retroachievements.org/API/API_GetUserSummary.php?z=user&y=SECRETKEY")
    );
    assert_eq!(
        "request failed for https://retroachievements.org/API/a",
        redact("request failed for https://retroachievements.org/API/a?y=SECRETKEY")
    );
}

#[test]
fn sensitive_assignments_in_text_are_redacted() {
    for text in [
        "failure context={'apikey': 'PLAIN_SECRET'}",
        r#"{"context":{"access_token":"PLAIN_SECRET"},"attempt":2}"#,
        "Authorization: Bearer PLAIN_SECRET",
        "X-API-Key: PLAIN_SECRET",
        "api_key=PLAIN_SECRET",
    ] {
        let redacted = redact(text);
        assert!(!redacted.contains("PLAIN_SECRET"), "{redacted}");
        assert!(redacted.contains(REDACTED), "{redacted}");
    }
}

#[test]
fn registered_secrets_are_redacted_anywhere() {
    register_secret(" REGISTERED_SECRET_VALUE ");
    register_secret("abc");
    assert_eq!(
        format!("failure {REDACTED} in abc callback"),
        redact("failure REGISTERED_SECRET_VALUE in abc callback")
    );
}

#[test]
fn control_characters_are_escaped() {
    assert_eq!(
        r"first\nsecond\tthird\x00",
        field("first\nsecond\tthird\u{0}")
    );
}

#[test]
fn long_values_are_truncated() {
    let value = field("ü".repeat(5000));
    assert_eq!(4096 + "...<truncated>".len(), value.chars().count());
}

#[test]
fn log_event_emits_one_formatted_line() {
    let output = capture(Level::INFO, || {
        log_event!(
            Level::INFO,
            Area::Config,
            "save",
            success = true,
            apikey = "SECRET",
        );
    });
    assert_eq!(
        " INFO [CONFIG] save success=True apikey=<redacted>\n",
        output
    );
}

#[test]
fn log_event_respects_the_level() {
    let output = capture(Level::WARN, || {
        log_event!(Level::INFO, Area::Worker, "started");
        log_event!(
            Level::WARN,
            Area::Ra,
            "request_failed",
            error_type = "Timeout"
        );
    });
    assert_eq!(" WARN [RA] request_failed error_type=Timeout\n", output);
}
