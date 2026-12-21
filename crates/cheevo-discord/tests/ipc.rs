mod fake_discord;

use std::time::Duration;

use cheevo_core::presence::{Activity, Button, Party};
use cheevo_discord::{APP_ID, IpcSink, PresenceSink, SinkError};
use fake_discord::{CLOSE, FRAME, FakeDiscord, HANDSHAKE, PING, PONG, isolated};
use serde_json::{Value, json};

const SHORT: Duration = Duration::from_millis(200);

fn activity(name: &str) -> Activity {
    Activity {
        name: name.to_owned(),
        details: Some("Exploring Sector 2 (TRO)".to_owned()),
        state: "🏆 Hardcore".to_owned(),
        started_at: Some(1_797_800_000),
        large_image: Some("https://media.retroachievements.org/Images/000123.png".to_owned()),
        large_text: "31/59 achievements".to_owned(),
        small_image: Some("https://example.com/gba.png".to_owned()),
        small_text: "Game Boy Advance".to_owned(),
        party: Some(Party {
            id: "ra_1588".to_owned(),
            size: 31,
            max: 59,
        }),
        buttons: vec![Button {
            label: "View on RetroAchievements".to_owned(),
            url: "https://retroachievements.org/game/1588".to_owned(),
        }],
    }
}

fn bare_activity() -> Activity {
    Activity {
        details: None,
        started_at: None,
        large_image: None,
        small_image: None,
        party: None,
        buttons: Vec::new(),
        ..activity("Metroid Fusion")
    }
}

macro_rules! scenarios {
    ($($name:ident $body:block)+) => {
        $(#[test]
        #[cfg_attr(windows, ignore = "needs a system without a running Discord")]
        fn $name() {
            isolated(stringify!($name), async $body);
        })+
    };
}

scenarios! {
    a_presence_arrives_with_all_fields {
        let mut discord = FakeDiscord::start();
        let mut sink = IpcSink::default();
        assert!(!sink.is_connected());
        let shown = activity("Metroid Fusion");
        let (answer, frame) = tokio::join!(sink.set(&shown), async {
            let mut client = discord.accept().await;
            let handshake = client.receive().await;
            assert_eq!((HANDSHAKE, json!({ "v": 1, "client_id": APP_ID })), handshake);
            client.send(FRAME, json!({ "cmd": "DISPATCH", "evt": "READY" })).await;
            client.accept_activity().await
        });
        assert_eq!(Ok(()), answer);
        assert!(sink.is_connected());
        assert_eq!("SET_ACTIVITY", frame["cmd"]);
        assert_eq!(std::process::id(), frame["args"]["pid"]);
        assert_eq!(
            json!({
                "type": 0,
                "status_display_type": 0,
                "name": "Metroid Fusion",
                "details": "Exploring Sector 2 (TRO)",
                "state": "🏆 Hardcore",
                "timestamps": { "start": 1_797_800_000_000_i64 },
                "assets": {
                    "large_image": "https://media.retroachievements.org/Images/000123.png",
                    "large_text": "31/59 achievements",
                    "small_image": "https://example.com/gba.png",
                    "small_text": "Game Boy Advance",
                },
                "party": { "id": "ra_1588", "size": [31, 59] },
                "buttons": [{
                    "label": "View on RetroAchievements",
                    "url": "https://retroachievements.org/game/1588",
                }],
            }),
            frame["args"]["activity"]
        );
    }

    missing_fields_are_left_out {
        let mut discord = FakeDiscord::start();
        let mut sink = IpcSink::default();
        let shown = bare_activity();
        let (answer, frame) = tokio::join!(sink.set(&shown), async {
            discord.accept().await.ready().await.accept_activity().await
        });
        assert_eq!(Ok(()), answer);
        assert_eq!(
            json!({
                "type": 0,
                "status_display_type": 0,
                "name": "Metroid Fusion",
                "state": "🏆 Hardcore",
                "assets": {
                    "large_text": "31/59 achievements",
                    "small_text": "Game Boy Advance",
                },
            }),
            frame["args"]["activity"]
        );
    }

    clearing_removes_the_activity_and_closes_the_connection {
        let mut discord = FakeDiscord::start();
        let mut sink = IpcSink::default();
        let shown = activity("Metroid Fusion");
        tokio::join!(
            async {
                sink.set(&shown).await.unwrap();
                sink.clear().await;
                assert!(!sink.is_connected());
            },
            async {
                let mut client = discord.accept().await.ready().await;
                client.accept_activity().await;
                assert_eq!(Value::Null, client.accept_activity().await["args"]["activity"]);
                assert_eq!(CLOSE, client.receive().await.0);
                client.wait_until_closed().await;
            }
        );
    }

    one_connection_carries_many_updates {
        let mut discord = FakeDiscord::start();
        let mut sink = IpcSink::default();
        let (first, second) = (activity("Metroid Fusion"), activity("Pokémon Emerald"));
        tokio::join!(
            async {
                sink.set(&first).await.unwrap();
                sink.set(&second).await.unwrap();
            },
            async {
                let mut client = discord.accept().await.ready().await;
                for name in ["Metroid Fusion", "Pokémon Emerald"] {
                    assert_eq!(name, client.accept_activity().await["args"]["activity"]["name"]);
                }
            }
        );
    }

    a_refused_handshake_names_the_reason {
        let mut discord = FakeDiscord::start();
        let mut sink = IpcSink::default();
        let shown = activity("Metroid Fusion");
        let (answer, ()) = tokio::join!(sink.set(&shown), async {
            let mut client = discord.accept().await;
            client.receive().await;
            client.send(CLOSE, json!({ "code": 4000, "message": "Invalid Client ID" })).await;
        });
        assert_eq!(Err(SinkError::Refused("Invalid Client ID".to_owned())), answer);
        assert!(!sink.is_connected());
    }

    a_refused_activity_names_the_reason {
        let mut discord = FakeDiscord::start();
        let mut sink = IpcSink::default();
        let shown = activity("Metroid Fusion");
        let (answer, ()) = tokio::join!(sink.set(&shown), async {
            let mut client = discord.accept().await.ready().await;
            let (_, frame) = client.receive().await;
            let error = json!({
                "cmd": "SET_ACTIVITY",
                "evt": "ERROR",
                "nonce": frame["nonce"],
                "data": { "code": 4000, "message": "label is too long" },
            });
            client.send(FRAME, error).await;
        });
        assert_eq!(Err(SinkError::Refused("label is too long".to_owned())), answer);
    }

    pings_and_other_events_are_not_answers {
        let mut discord = FakeDiscord::start();
        let mut sink = IpcSink::default();
        let shown = activity("Metroid Fusion");
        let (answer, ()) = tokio::join!(sink.set(&shown), async {
            let mut client = discord.accept().await.ready().await;
            let (_, frame) = client.receive().await;
            client.send(PING, json!({ "beat": 7 })).await;
            assert_eq!((PONG, json!({ "beat": 7 })), client.receive().await);
            client.send(FRAME, json!({ "cmd": "DISPATCH", "evt": "OTHER", "nonce": null })).await;
            client.send(FRAME, json!({ "cmd": "SET_ACTIVITY", "nonce": frame["nonce"] })).await;
        });
        assert_eq!(Ok(()), answer);
    }

    discord_can_start_later {
        let mut sink = IpcSink::default();
        let shown = activity("Metroid Fusion");
        assert_eq!(Err(SinkError::NotOpen), sink.set(&shown).await);
        let mut discord = FakeDiscord::start();
        let (answer, _) = tokio::join!(sink.set(&shown), async {
            discord.accept().await.ready().await.accept_activity().await
        });
        assert_eq!(Ok(()), answer);
    }

    a_restarted_discord_gets_the_presence_in_the_same_update {
        let mut sink = IpcSink::default();
        let shown = activity("Metroid Fusion");
        for _ in 0..2 {
            let mut discord = FakeDiscord::start();
            let (answer, _) = tokio::join!(sink.set(&shown), async {
                discord.accept().await.ready().await.accept_activity().await
            });
            assert_eq!(Ok(()), answer);
        }
        assert_eq!(Err(SinkError::NotOpen), sink.set(&shown).await);
        assert!(!sink.is_connected());
    }

    a_silent_discord_does_not_block_and_shows_nothing_late {
        let mut discord = FakeDiscord::start();
        let mut sink = IpcSink::with_answer_timeout(SHORT);
        let shown = activity("Metroid Fusion");
        let (_, mut client) = tokio::join!(
            async {
                assert_eq!(Err(SinkError::NoAnswer), sink.set(&shown).await);
                assert_eq!(Err(SinkError::NoAnswer), sink.set(&shown).await);
                sink.clear().await;
            },
            async { discord.accept().await }
        );
        client.receive().await;
        client.send(FRAME, json!({ "cmd": "DISPATCH", "evt": "READY" })).await;
        client.accept_activity().await;
        client.wait_until_closed().await;

        let (answer, _) = tokio::join!(sink.set(&shown), async {
            discord.accept().await.ready().await.accept_activity().await
        });
        assert_eq!(Ok(()), answer);
    }
}
