use cheevo_core::config::Config;
use cheevo_core::presence::{Presence, Session};
use cheevo_core::ra::RaError;
use serde_json::json;

use super::fakes::{metadata, progress};
use crate::runtime::{Light, Snapshot, Status};

fn snapshot(status: Status, rich_presence: &str) -> Snapshot {
    let session = Session {
        username: "user",
        game_id: 123,
        game: &metadata(),
        rich_presence,
        progress: progress(4),
        mode: None,
        started_at: None,
    };
    Snapshot {
        status,
        presence: Some(Presence::build(&Config::default(), &session)),
        ..Snapshot::default()
    }
}

#[test]
fn the_tray_line_and_light_follow_the_status() {
    let failed = |error| Status::RaFailed { error };
    for (status, headline, light) in [
        (Status::Stopped, "Stopped", Light::Off),
        (
            Status::MissingCredentials,
            "Username or API Key missing",
            Light::Error,
        ),
        (Status::Starting, "Starting…", Light::Starting),
        (Status::Shown, "Playing Mega Game", Light::On),
        (Status::NotPlaying, "Not playing", Light::Off),
        (Status::NotActive, "Not actively playing", Light::Off),
        (Status::DiscordNotOpen, "Discord is not open", Light::Error),
        (
            Status::DiscordRefused,
            "Discord connection failed",
            Light::Error,
        ),
        (
            failed(RaError::Network),
            "API error: network unavailable",
            Light::Error,
        ),
        (
            failed(RaError::InvalidKey),
            "Invalid Web API Key",
            Light::Error,
        ),
    ] {
        assert_eq!(headline, snapshot(status, "Playing Level 1").headline());
        assert_eq!(light, status.light());
    }
    let developing = snapshot(Status::Shown, "Developing Achievements");
    assert_eq!("Developing Mega Game", developing.headline());
}

#[test]
fn the_window_gets_a_kind_and_the_cause() {
    let failed = |error| Status::RaFailed { error };
    for (status, expected) in [
        (
            Status::DiscordNotOpen,
            json!({ "kind": "discord_not_open" }),
        ),
        (
            failed(RaError::InvalidKey),
            json!({ "kind": "ra_failed", "error": { "kind": "invalid_key" } }),
        ),
        (
            failed(RaError::Status(503)),
            json!({ "kind": "ra_failed", "error": { "kind": "status", "code": 503 } }),
        ),
    ] {
        assert_eq!(expected, serde_json::to_value(status).unwrap());
    }
}
