use cheevo_core::achievements::{PlayMode, Progress};
use cheevo_core::config::Config;
use cheevo_core::consoles::icon_url;
use cheevo_core::presence::{Activity, Button, Party, Presence, Session};
use cheevo_core::ra::GameMetadata;

const PROGRESS: Progress = Progress {
    total: 10,
    earned: 4,
    earned_hardcore: 3,
};

fn game() -> GameMetadata {
    titled("Mega Game", "NES")
}

fn titled(title: &str, console_name: &str) -> GameMetadata {
    GameMetadata {
        title: title.to_owned(),
        console_id: 7,
        console_name: console_name.to_owned(),
        image_icon: Some("/Images/000123.png".to_owned()),
    }
}

fn session<'a>(game: &'a GameMetadata, rich_presence: &'a str) -> Session<'a> {
    Session {
        username: "user",
        game_id: 123,
        game,
        rich_presence,
        progress: PROGRESS,
        mode: None,
        started_at: Some(1),
    }
}

fn build(config: &Config, rich_presence: &str) -> Presence {
    Presence::build(config, &session(&game(), rich_presence))
}

fn button(label: &str, url: &str) -> Button {
    Button {
        label: label.to_owned(),
        url: url.to_owned(),
    }
}

#[test]
fn the_default_presence_has_all_fields() {
    let game = game();
    let presence = Presence::build(
        &Config::default(),
        &Session {
            username: "some user",
            started_at: Some(99),
            ..session(&game, "Playing Level 1")
        },
    );
    assert_eq!(
        Activity {
            name: "Mega Game".to_owned(),
            details: Some("Playing Level 1".to_owned()),
            state: "🏆 4/10".to_owned(),
            started_at: Some(99),
            large_image: Some("https://media.retroachievements.org/Images/000123.png".to_owned()),
            large_text: "4/10 achievements".to_owned(),
            small_image: icon_url(7).map(str::to_owned),
            small_text: "NES".to_owned(),
            party: None,
            buttons: vec![
                button(
                    "View on RetroAchievements",
                    "https://retroachievements.org/game/123"
                ),
                button(
                    "some user's RA Page",
                    "https://retroachievements.org/user/some%20user"
                ),
            ],
        },
        presence.activity
    );
    assert_eq!("Mega Game", presence.game_title);
    assert_eq!(4, presence.earned);
    assert!(!presence.developing);
}

#[test]
fn the_mode_decides_the_word_and_the_counter() {
    for (mode, state, earned) in [
        (PlayMode::Hardcore, "🏆 Hardcore", 3),
        (PlayMode::Softcore, "🏆 Softcore", 4),
    ] {
        let game = game();
        let presence = Presence::build(
            &Config::default(),
            &Session {
                mode: Some(mode),
                ..session(&game, "Playing")
            },
        );
        assert_eq!(state, presence.activity.state);
        assert_eq!(
            Some(Party {
                id: "ra_123".to_owned(),
                size: earned,
                max: 10,
            }),
            presence.activity.party
        );
        assert_eq!(earned, presence.earned);
    }
}

#[test]
fn games_without_unlocks_or_achievements_say_so() {
    for (total, state, text, party) in [
        (0, "No achievements available", "Mega Game", None),
        (
            10,
            "No achievements yet",
            "0/10 achievements",
            Some((0, 10)),
        ),
    ] {
        let game = game();
        let presence = Presence::build(
            &Config::default(),
            &Session {
                progress: Progress {
                    total,
                    ..Progress::default()
                },
                ..session(&game, "Playing")
            },
        );
        assert_eq!(state, presence.activity.state);
        assert_eq!(text, presence.activity.large_text);
        assert_eq!(
            party,
            presence.activity.party.map(|party| (party.size, party.max))
        );
    }
}

#[test]
fn buttons_and_the_counter_can_be_hidden() {
    let config = Config {
        show_profile_button: false,
        show_gamepage_button: false,
        show_achievement_progress: false,
        ..Config::default()
    };
    let activity = build(&config, "").activity;
    assert!(activity.buttons.is_empty());
    assert_eq!("Mega Game", activity.large_text);
    assert_eq!(None, activity.party);
    assert_eq!(None, activity.details);
}

#[test]
fn developer_activity_uses_its_own_title() {
    for (rich_presence, title) in [
        ("developing achievements", "Developing RetroAchievements"),
        (" Fixing Achievements ", "Fixing RetroAchievements"),
        (
            "INSPECTING MEMORY",
            "Inspecting Memory for RetroAchievements",
        ),
    ] {
        let presence = build(&Config::default(), rich_presence);
        assert!(presence.developing);
        assert_eq!(title, presence.activity.name);
        assert_eq!(Some("Mega Game"), presence.activity.details.as_deref());
        assert_eq!(
            button(
                "View user's Created Sets",
                "https://retroachievements.org/user/user/developer/sets"
            ),
            presence.activity.buttons[1]
        );
    }
}

#[test]
fn developer_activity_can_decorate_the_game_title_instead() {
    let config = Config {
        use_retroachievements_developer_titles: false,
        ..Config::default()
    };
    let presence = build(&config, "Fixing Achievements");
    assert!(presence.developing);
    assert_eq!(
        "\u{1F6E0}\u{FE0F} Mega Game \u{1F6E0}\u{FE0F}",
        presence.activity.name
    );
    assert_eq!(
        Some("Fixing Achievements"),
        presence.activity.details.as_deref()
    );
}

#[test]
fn developer_activity_can_keep_or_hide_the_profile_button() {
    let keep = Config {
        show_developer_sets_button: false,
        ..Config::default()
    };
    assert_eq!(
        button("user's RA Page", "https://retroachievements.org/user/user"),
        build(&keep, "Developing Achievements").activity.buttons[1]
    );
    let hide = Config {
        show_profile_button: false,
        ..Config::default()
    };
    assert_eq!(
        vec![button(
            "View on RetroAchievements",
            "https://retroachievements.org/game/123"
        )],
        build(&hide, "Developing Achievements").activity.buttons
    );
}

#[test]
fn button_labels_stay_within_the_limit_of_discord() {
    for (username, label) in [
        ("TwelveLetter", "View TwelveLetter's Created Sets"),
        ("ThirteenChars", "ThirteenChars's Sets"),
        ("ABCDEFGHIJKLMNOPQRST", "ABCDEFGHIJKLMNOPQRST's Sets"),
    ] {
        let game = game();
        let presence = Presence::build(
            &Config::default(),
            &Session {
                username,
                ..session(&game, "Inspecting Memory")
            },
        );
        let button = &presence.activity.buttons[1];
        assert_eq!(label, button.label);
        assert!(button.label.len() <= 32);
        assert_eq!(
            format!("https://retroachievements.org/user/{username}/developer/sets"),
            button.url
        );
    }
}

#[test]
fn the_title_can_name_the_console() {
    let config = Config {
        show_console_name_in_title: true,
        ..Config::default()
    };
    let game = titled("Mario Kart Wii", "Wii");
    let presence = Presence::build(&config, &session(&game, "Playing"));
    assert_eq!("Mario Kart Wii (Wii)", presence.activity.name);
    assert_eq!("Mario Kart Wii", presence.game_title);

    let game = titled("~Hack~ Newer: Falling Leaf", "Wii");
    let presence = Presence::build(&config, &session(&game, "Developing Achievements"));
    assert_eq!("Developing RetroAchievements", presence.activity.name);
    assert_eq!(
        Some("Newer: Falling Leaf (Wii)"),
        presence.activity.details.as_deref()
    );
    assert_eq!("Newer: Falling Leaf", presence.game_title);
}

#[test]
fn game_types_are_removed_from_the_title_unless_disabled() {
    let keep = Config {
        strip_game_type_from_title: false,
        ..Config::default()
    };
    for (title, stripped) in [
        ("~Hack~ Newer: Falling Leaf", "Newer: Falling Leaf"),
        ("~Homebrew~ My Game", "My Game"),
        ("~Prototype~ ~Demo~ Test Game", "Test Game"),
        ("Half ~Life~", "Half ~Life~"),
        ("~Demo~", "~Demo~"),
    ] {
        let game = titled(title, "NES");
        let presence = Presence::build(&Config::default(), &session(&game, "Playing"));
        assert_eq!(stripped, presence.activity.name);
        assert_eq!(stripped, presence.game_title);
        let presence = Presence::build(&keep, &session(&game, "Playing"));
        assert_eq!(title, presence.activity.name);
    }
}

#[test]
fn long_texts_are_cut_to_128_utf16_units() {
    let fits = "é".repeat(128);
    let activity = build(&Config::default(), &fits).activity;
    assert_eq!(Some(fits), activity.details);

    let activity = build(&Config::default(), &"🏆".repeat(65)).activity;
    assert_eq!(Some("🏆".repeat(62) + "..."), activity.details);

    let game = titled(&"x".repeat(200), "NES");
    let config = Config {
        show_achievement_progress: false,
        ..Config::default()
    };
    let activity = Presence::build(&config, &session(&game, "Playing")).activity;
    assert_eq!("x".repeat(125) + "...", activity.name);
    assert_eq!("x".repeat(125) + "...", activity.large_text);
}

#[test]
fn every_console_icon_is_a_secure_link() {
    assert!(icon_url(1).unwrap().ends_with("/md.png"));
    assert_eq!(None, icon_url(0));
    let icons = (1..200).filter_map(icon_url).collect::<Vec<_>>();
    assert!(icons.len() > 50);
    assert!(icons.iter().all(|url| url.starts_with("https://")));
}
