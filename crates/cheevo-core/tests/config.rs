use cheevo_core::config::{
    ClearAfter, Config, Corner, LogLevel, PopupSound, SCHEMA_VERSION, Theme,
};
use serde_json::{Value, json};

fn config(raw: Value) -> Config {
    Config::from(raw)
}

const FLAGS: [(&str, bool); 18] = [
    ("show_profile_button", true),
    ("show_gamepage_button", true),
    ("show_achievement_progress", true),
    ("show_total_playtime", true),
    ("show_console_name_in_title", false),
    ("strip_game_type_from_title", true),
    ("use_retroachievements_developer_titles", true),
    ("show_developer_sets_button", true),
    ("start_on_boot", false),
    ("show_popups", false),
    ("show_popup_unlocked", true),
    ("show_popup_progress", false),
    ("show_popup_challenge", false),
    ("show_popup_challenge_failed", false),
    ("show_popup_leaderboard_started", true),
    ("show_popup_leaderboard_failed", true),
    ("show_popup_leaderboard_submitted", true),
    ("show_popup_tracker", false),
];

fn flag(raw: Value, key: &str) -> bool {
    serde_json::to_value(config(raw)).unwrap()[key]
        .as_bool()
        .unwrap()
}

#[test]
fn example_file_matches_the_schema_and_its_defaults() {
    let example: Value = serde_json::from_str(include_str!("../config.example.json")).unwrap();
    assert_eq!(serde_json::to_value(Config::default()).unwrap(), example);
    assert_eq!(Config::default(), config(example));
}

#[test]
fn non_objects_yield_the_defaults() {
    for raw in [json!(null), json!("nope"), json!([]), json!({})] {
        assert_eq!(Config::default(), config(raw));
    }
}

#[test]
fn round_trips_through_json() {
    let saved = Config {
        username: "bob".to_owned(),
        interval: 60,
        clear_after: ClearAfter::Never,
        theme: Theme::Ra,
        log_level: LogLevel::Debug,
        start_on_boot: true,
        ..Config::default()
    };
    let raw = serde_json::to_string(&saved).unwrap();
    assert_eq!(saved, serde_json::from_str(&raw).unwrap());
}

#[test]
fn username_is_trimmed() {
    assert_eq!("bob", config(json!({"username": "  bob  "})).username);
    assert_eq!("", config(json!({"username": 5})).username);
}

#[test]
fn flags_have_defaults_and_accept_booleans_and_strings() {
    for (key, default) in FLAGS {
        assert_eq!(default, flag(json!({}), key), "{key}");
        for (value, expected) in [
            (json!(true), true),
            (json!("on"), true),
            (json!(" YES "), true),
            (json!(false), false),
            (json!("off"), false),
            (json!("maybe"), default),
            (json!(null), default),
            (json!([]), default),
        ] {
            assert_eq!(
                expected,
                flag(json!({ key: value.clone() }), key),
                "{key} {value}"
            );
        }
    }
}

#[test]
fn interval_is_clamped_and_falls_back_to_the_default() {
    for (raw, expected) in [
        (json!(-1), 45),
        (json!(5), 45),
        (json!(44), 45),
        (json!("5"), 45),
        (json!(45), 45),
        (json!(46), 46),
        (json!("60"), 60),
        (json!(60.9), 60),
        (json!(120), 120),
        (json!(9999), 120),
        (json!(1e300), 120),
        (json!(null), 45),
        (json!(""), 45),
        (json!("not-a-number"), 45),
        (json!([]), 45),
        (json!({}), 45),
    ] {
        assert_eq!(
            expected,
            config(json!({"interval": raw.clone()})).interval,
            "{raw}"
        );
    }
    assert_eq!(
        45,
        config(json!({"schema_version": SCHEMA_VERSION, "interval": 5})).interval
    );
}

#[test]
fn clear_after_accepts_only_the_fixed_options() {
    for (raw, expected) in [
        (json!(3), ClearAfter::Minutes3),
        (json!("5"), ClearAfter::Minutes5),
        (json!(10), ClearAfter::Minutes10),
        (json!(30), ClearAfter::Minutes30),
        (json!(60), ClearAfter::Minutes60),
        (json!("never"), ClearAfter::Never),
        (json!(0), ClearAfter::Minutes3),
        (json!(7), ClearAfter::Minutes3),
        (json!("soon"), ClearAfter::Minutes3),
        (json!(null), ClearAfter::Minutes3),
    ] {
        assert_eq!(
            expected,
            config(json!({"clear_after": raw.clone()})).clear_after,
            "{raw}"
        );
    }
}

#[test]
fn old_timeouts_map_to_the_nearest_option_that_is_not_shorter() {
    for (seconds, expected) in [
        (-5, ClearAfter::Never),
        (0, ClearAfter::Never),
        (30, ClearAfter::Minutes3),
        (130, ClearAfter::Minutes3),
        (180, ClearAfter::Minutes3),
        (181, ClearAfter::Minutes5),
        (260, ClearAfter::Minutes5),
        (600, ClearAfter::Minutes10),
        (601, ClearAfter::Minutes30),
        (1801, ClearAfter::Minutes60),
        (3600, ClearAfter::Minutes60),
        (999_999, ClearAfter::Minutes60),
    ] {
        assert_eq!(
            expected,
            ClearAfter::from_timeout_seconds(seconds),
            "{seconds}"
        );
    }
}

#[test]
fn unknown_theme_and_log_level_use_the_defaults() {
    let parsed = config(json!({"theme": "neon", "log_level": "loud"}));
    assert_eq!(Theme::Graphite, parsed.theme);
    assert_eq!(LogLevel::Info, parsed.log_level);
    let parsed = config(json!({"theme": "system", "log_level": "warning"}));
    assert_eq!(Theme::System, parsed.theme);
    assert_eq!(LogLevel::Warning, parsed.log_level);
}

#[test]
fn the_popup_volume_stays_between_0_and_100() {
    for (raw, expected) in [
        (json!(0), 0),
        (json!("45"), 45),
        (json!(-5), 0),
        (json!(900), 100),
        (json!(null), 70),
    ] {
        assert_eq!(
            expected,
            config(json!({ "popup_volume": raw })).popup_volume
        );
    }
}

#[test]
fn an_unknown_popup_sound_becomes_the_steam_one() {
    for (raw, expected) in [
        (json!("ps5"), PopupSound::Ps5),
        (json!("xbox"), PopupSound::Xbox),
        (json!("steam"), PopupSound::Steam),
        (json!("flute"), PopupSound::Steam),
        (json!(null), PopupSound::Steam),
    ] {
        assert_eq!(expected, config(json!({ "popup_sound": raw })).popup_sound);
    }
}

#[test]
fn an_unknown_corner_becomes_the_lower_right_one() {
    for (raw, expected) in [
        (json!("top_left"), Corner::TopLeft),
        (json!("middle"), Corner::BottomRight),
        (json!(null), Corner::BottomRight),
    ] {
        assert_eq!(
            expected,
            config(json!({ "popup_corner": raw })).popup_corner
        );
    }
}
