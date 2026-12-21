use std::time::Duration;

use cheevo_core::achievements::{PlayMode, Progress};
use cheevo_core::config::{ClearAfter, Config};
use cheevo_core::presence::Activity;
use cheevo_core::ra::{GameInfo, RaError, UserActivity};
use cheevo_core::roles::Role;
use cheevo_discord::SinkError;

use super::fakes::{
    App, GAME, NOW, activity, game_info, metadata, pinged, playing, progress, tiles, unlocked,
    with_roles,
};
use crate::runtime::{Snapshot, Status};

const LOAD: [&str; 3] = ["info", "recent", "player_game"];
const ERRORS: [RaError; 8] = [
    RaError::Timeout,
    RaError::Network,
    RaError::UnexpectedResponse,
    RaError::InvalidKey,
    RaError::Status(403),
    RaError::Status(429),
    RaError::Status(500),
    RaError::Status(503),
];

async fn app(activities: impl IntoIterator<Item = UserActivity>) -> App {
    configured(activities, Config::default()).await
}

async fn configured(activities: impl IntoIterator<Item = UserActivity>, config: Config) -> App {
    App::new(activities.into_iter().map(Ok), config).await
}

fn statuses(snapshots: &[Snapshot]) -> Vec<Status> {
    snapshots.iter().map(|snapshot| snapshot.status).collect()
}

fn earned(snapshots: &[Snapshot]) -> Vec<Option<u32>> {
    snapshots
        .iter()
        .map(|snapshot| snapshot.presence.as_ref().map(|presence| presence.earned))
        .collect()
}

fn names(updates: &[Activity]) -> Vec<&str> {
    updates.iter().map(|update| update.name.as_str()).collect()
}

const fn failed(error: RaError) -> Status {
    Status::RaFailed { error }
}

mod change_detection {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn an_unchanged_session_only_asks_for_the_activity() {
        let app = app(vec![activity(); 4]).await;
        let snapshots = app.finish().await;
        assert_eq!(
            [vec!["info", "recent"], vec![], vec![], vec![],],
            *app.requests()
        );
        assert_eq!([45; 3], *app.waits());
        assert_eq!(4, app.updates().len());
        assert_eq!([Status::Shown], *statuses(&snapshots));
        assert_eq!(Some(45), snapshots[0].wait_seconds);
        assert_eq!(
            Some("https://media.retroachievements.org/Images/000123.png"),
            app.updates()[0].large_image.as_deref()
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_new_game_loads_once_even_with_the_same_timestamp() {
        let app = app([activity(), playing(456), playing(456)]).await;
        app.finish().await;
        assert_eq!(
            [vec!["info", "recent"], LOAD.to_vec(), vec![]],
            *app.requests()
        );
        let parties: Vec<String> = app
            .updates()
            .into_iter()
            .map(|update| update.buttons[0].url.clone())
            .collect();
        assert!(parties[0].ends_with("/game/123"));
        assert!(parties[1].ends_with("/game/456") && parties[2].ends_with("/game/456"));
    }

    #[tokio::test(start_paused = true)]
    async fn new_activity_without_an_unlock_only_refreshes_the_counts() {
        let app = app([activity(), pinged(45), pinged(45)]).await;
        app.finish().await;
        assert_eq!(
            [vec!["info", "recent"], vec!["progress", "recent"], vec![]],
            *app.requests()
        );
    }

    #[tokio::test(start_paused = true)]
    async fn an_unlock_also_reloads_the_tiles() {
        let app = app([activity(), pinged(45), pinged(45)]).await;
        {
            let mut api = app.api.lock();
            api.progress.always(Ok(progress(5)));
            let unlocked = GameInfo {
                achievements: tiles(5),
                ..game_info()
            };
            api.info.first([Ok(game_info()), Ok(unlocked)]);
        }
        let snapshots = app.finish().await;
        assert_eq!(vec!["progress", "info", "recent"], app.requests()[1]);
        assert!(app.requests()[2].is_empty());
        assert_eq!([Some(4), Some(5)], *earned(&snapshots));
        let shown: Vec<_> = snapshots
            .into_iter()
            .map(|snapshot| snapshot.last_game.unwrap().achievements)
            .collect();
        assert_eq!([tiles(4), tiles(5)], *shown);
    }

    #[tokio::test(start_paused = true)]
    async fn a_new_text_without_new_activity_needs_no_details() {
        let next = UserActivity {
            rich_presence: "Playing Level 2".to_owned(),
            ..activity()
        };
        let app = app([activity(), next]).await;
        app.finish().await;
        assert!(app.requests()[1].is_empty());
        assert_eq!(Some("Playing Level 2"), app.updates()[1].details.as_deref());
    }

    #[tokio::test(start_paused = true)]
    async fn a_new_title_updates_the_presence() {
        let titled = |title: &str| UserActivity {
            game: Some((GAME, title.to_owned())),
            ..activity()
        };
        let config = Config {
            show_console_name_in_title: true,
            show_achievement_progress: false,
            ..Config::default()
        };
        let app = configured(
            [titled("~Hack~ Old Game"), titled("~Homebrew~ New Game")],
            config,
        );
        let app = app.await;
        app.finish().await;
        assert!(app.requests()[1].is_empty());
        assert_eq!(["Old Game (NES)", "New Game (NES)"], *names(&app.updates()));
        assert_eq!("New Game", app.updates()[1].large_text);
    }

    #[tokio::test(start_paused = true)]
    async fn settings_apply_in_the_next_check_without_new_requests() {
        let developing = UserActivity {
            rich_presence: "Developing Achievements".to_owned(),
            ..activity()
        };
        let app = app([activity(), developing.clone(), developing]).await;
        let snapshots = tokio::join!(app.finish(), async {
            tokio::time::sleep(Duration::from_secs(50)).await;
            let settings = Config {
                use_retroachievements_developer_titles: false,
                interval: 90,
                ..app.runtime.settings().await
            };
            app.runtime.save_settings(settings).await.unwrap();
        })
        .0;
        let updates = app.updates();
        assert_eq!("Developing RetroAchievements", updates[1].name);
        assert_eq!(Some("Mega Game"), updates[1].details.as_deref());
        assert!(updates[1].buttons[1].url.ends_with("/developer/sets"));
        assert_eq!(
            Some("Developing Achievements"),
            updates[2].details.as_deref()
        );
        assert!(snapshots[1].presence.as_ref().unwrap().developing);
        assert!(app.requests()[1..].iter().all(Vec::is_empty));
        assert_eq!(Some(90), snapshots[2].wait_seconds);
    }

    #[tokio::test(start_paused = true)]
    async fn the_hidden_counter_still_updates_the_state() {
        let config = Config {
            show_achievement_progress: false,
            ..Config::default()
        };
        let app = configured([activity(), pinged(45)], config).await;
        app.api.lock().progress.always(Ok(progress(6)));
        app.finish().await;
        assert_eq!("🏆 6/10", app.updates()[1].state);
        assert_eq!(None, app.updates()[1].party);
    }
}

mod inactivity {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn the_presence_goes_after_the_set_time_without_activity() {
        let app = app(vec![activity(); 7]).await;
        let snapshots = app.finish().await;
        assert_eq!([Status::Shown, Status::NotActive], *statuses(&snapshots));
        assert_eq!(5, app.updates().len());
        assert_eq!(None, app.discord.lock().shown);
        assert_eq!(None, snapshots[1].presence);
        assert!(app.requests()[1..].iter().all(Vec::is_empty));
    }

    #[tokio::test(start_paused = true)]
    async fn the_last_game_stays_after_the_presence_is_gone() {
        let app = app(vec![activity(); 6]).await;
        let snapshots = app.finish().await;
        let last_game = snapshots.last().unwrap().last_game.clone().unwrap();
        assert_eq!((GAME, NOW), (last_game.id, last_game.seen_at));
        assert_eq!("Mega Game", last_game.title);
        assert_eq!(tiles(4), last_game.achievements);
        assert_eq!(Some(900), last_game.playtime_seconds);
        assert_eq!(Some(last_game), app.state().last_game);
    }

    #[tokio::test(start_paused = true)]
    async fn no_game_clears_the_presence_and_a_returning_game_loads_again() {
        let idle = UserActivity {
            game: None,
            ..activity()
        };
        let app = app([activity(), idle, activity()]).await;
        let snapshots = app.finish().await;
        assert_eq!(
            [Status::Shown, Status::NotPlaying, Status::Shown],
            *statuses(&snapshots)
        );
        assert_eq!(None, snapshots[1].presence);
        assert_eq!(
            [vec!["info", "recent"], vec![], vec!["info", "recent"]],
            *app.requests()
        );
    }

    #[tokio::test(start_paused = true)]
    async fn never_keeps_old_activity_but_needs_a_timestamp() {
        let config = Config {
            clear_after: ClearAfter::Never,
            ..Config::default()
        };
        let missing = UserActivity {
            updated_at: None,
            ..activity()
        };
        let app = configured([pinged(-86_400), missing], config).await;
        let snapshots = app.finish().await;
        assert_eq!([Status::Shown, Status::NotActive], *statuses(&snapshots));
    }
}

mod details {
    use super::*;

    async fn requests_with(info: GameInfo) -> (App, Vec<&'static str>) {
        let app = app([activity(), activity()]).await;
        app.api.lock().info.always(Ok(info));
        app.finish().await;
        let requests = app.requests();
        assert!(requests[1].is_empty());
        (app, requests[0].clone())
    }

    #[tokio::test(start_paused = true)]
    async fn missing_metadata_asks_only_for_the_game() {
        let info = GameInfo {
            metadata: None,
            ..game_info()
        };
        let (app, requests) = requests_with(info).await;
        assert_eq!(["info", "game", "recent"], *requests);
        assert_eq!("🏆 4/10", app.updates()[0].state);
    }

    #[tokio::test(start_paused = true)]
    async fn missing_counts_ask_only_for_the_progress() {
        let info = GameInfo {
            progress: None,
            ..game_info()
        };
        let (app, requests) = requests_with(info).await;
        assert_eq!(["info", "progress", "recent"], *requests);
        assert_eq!("🏆 4/10", app.updates()[0].state);
    }

    #[tokio::test(start_paused = true)]
    async fn an_empty_answer_is_filled_up_once() {
        let (app, requests) = requests_with(GameInfo::default()).await;
        assert_eq!(["info", "game", "progress", "recent"], *requests);
        assert_eq!(Some(NOW.unix_timestamp()), app.updates()[1].started_at);
    }

    #[tokio::test(start_paused = true)]
    async fn a_game_without_achievements_is_complete() {
        let info = GameInfo {
            progress: Some(Progress::default()),
            achievements: Vec::new(),
            ..game_info()
        };
        let (app, requests) = requests_with(info).await;
        assert_eq!(["info", "recent"], *requests);
        assert_eq!("No achievements available", app.updates()[0].state);
    }
}

mod playtime {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn the_timer_starts_at_the_total_playtime_and_keeps_running() {
        let app = app([activity(), pinged(45)]).await;
        let info = GameInfo {
            playtime_seconds: Some(130_592),
            ..game_info()
        };
        app.api.lock().info.always(Ok(info));
        let snapshots = app.finish().await;
        let started: Vec<_> = app.updates().iter().map(|u| u.started_at).collect();
        assert_eq!([Some(NOW.unix_timestamp() - 130_592); 2], *started);
        let played = snapshots.last().unwrap().last_game.as_ref().unwrap();
        assert_eq!(Some(130_592 + 45), played.playtime_seconds);
    }

    #[tokio::test(start_paused = true)]
    async fn without_a_playtime_the_timer_starts_with_the_session() {
        let app = app([activity(), activity()]).await;
        let info = GameInfo {
            playtime_seconds: None,
            ..game_info()
        };
        app.api.lock().info.always(Ok(info));
        app.finish().await;
        let started: Vec<_> = app.updates().iter().map(|u| u.started_at).collect();
        assert_eq!([Some(NOW.unix_timestamp()); 2], *started);
    }

    #[tokio::test(start_paused = true)]
    async fn the_switch_only_changes_the_timer() {
        let app = app(vec![activity(); 3]).await;
        tokio::join!(app.finish(), async {
            for show_total_playtime in [false, true] {
                tokio::time::sleep(Duration::from_secs(40)).await;
                let settings = Config {
                    show_total_playtime,
                    ..app.runtime.settings().await
                };
                app.runtime.save_settings(settings).await.unwrap();
            }
        });
        let now = NOW.unix_timestamp();
        let started: Vec<_> = app.updates().iter().map(|u| u.started_at).collect();
        assert_eq!([Some(now - 900), Some(now), Some(now - 900)], *started);
        assert!(app.requests()[1..].iter().all(Vec::is_empty));
    }
}

mod play_mode {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn the_last_unlock_decides_the_mode_and_the_counter() {
        let app = app([activity()]).await;
        let games = vec![unlocked(GAME, None, None), unlocked(456, None, Some(NOW))];
        app.api.lock().recent.always(Ok(games));
        let snapshots = app.finish().await;
        assert_eq!("🏆 Hardcore", app.updates()[0].state);
        assert_eq!(3, app.updates()[0].party.as_ref().unwrap().size);
        let last_game = snapshots[0].last_game.as_ref().unwrap();
        assert_eq!(Some(PlayMode::Hardcore), last_game.mode);
    }

    #[tokio::test(start_paused = true)]
    async fn a_new_unlock_can_change_the_mode() {
        let app = app([activity(), pinged(45)]).await;
        app.api.lock().recent.first([
            Ok(vec![unlocked(GAME, None, Some(NOW))]),
            Ok(vec![unlocked(
                GAME,
                Some(NOW + Duration::from_secs(1)),
                Some(NOW),
            )]),
        ]);
        app.finish().await;
        let states: Vec<_> = app.updates().into_iter().map(|u| u.state).collect();
        assert_eq!(["🏆 Hardcore", "🏆 Softcore"], *states);
    }

    #[tokio::test(start_paused = true)]
    async fn a_game_outside_the_recent_ones_counts_as_well() {
        let app = app([activity()]).await;
        {
            let mut api = app.api.lock();
            api.recent.always(Ok(vec![unlocked(456, None, Some(NOW))]));
            let newer = NOW + Duration::from_secs(1);
            api.player_game
                .always(Ok(vec![unlocked(GAME, Some(newer), None)]));
        }
        app.finish().await;
        assert_eq!([LOAD.to_vec()], *app.requests());
        assert_eq!("🏆 Softcore", app.updates()[0].state);
    }
}

mod failures {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn a_failed_detail_request_ends_the_check() {
        for error in ERRORS {
            let app = app([activity(), activity()]).await;
            app.api.lock().info.always(Err(error));
            let snapshots = app.finish().await;
            assert_eq!([vec!["info"], vec!["info"]], *app.requests());
            assert_eq!([60], *app.waits());
            assert!(app.updates().is_empty());
            assert_eq!([failed(error)], *statuses(&snapshots));
            assert_eq!(Some(60), snapshots[0].wait_seconds);
        }
    }

    #[tokio::test(start_paused = true)]
    async fn every_retry_waits_sixty_seconds() {
        let failures = vec![Err(RaError::Network); 6];
        let answers = failures.into_iter().chain([Ok(activity()), Ok(activity())]);
        let app = App::new(answers, Config::default()).await;
        app.finish().await;
        assert_eq!([60, 60, 60, 60, 60, 60, 45], *app.waits());
    }

    #[tokio::test(start_paused = true)]
    async fn an_outage_clears_the_presence_and_keeps_the_details() {
        for error in ERRORS {
            let answers = [Ok(activity()), Err(error), Ok(activity())];
            let app = App::new(answers, Config::default()).await;
            let snapshots = app.finish().await;
            assert_eq!([45, 60], *app.waits());
            assert_eq!(
                [Status::Shown, failed(error), Status::Shown],
                *statuses(&snapshots)
            );
            assert_eq!(None, snapshots[1].presence);
            assert!(snapshots[1].last_game.is_some());
            assert!(app.requests()[1..].iter().all(Vec::is_empty));
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_failed_refresh_is_repeated_until_it_works() {
        let app = app([activity(), pinged(45), pinged(45), pinged(45)]).await;
        app.api
            .lock()
            .progress
            .first([Err(RaError::Timeout), Ok(progress(7))]);
        let snapshots = app.finish().await;
        assert_eq!(
            [
                vec!["info", "recent"],
                vec!["progress"],
                vec!["progress", "info", "recent"],
                vec![],
            ],
            *app.requests()
        );
        assert_eq!([Some(4), None, Some(7)], *earned(&snapshots));
    }

    #[tokio::test(start_paused = true)]
    async fn a_game_that_fails_to_load_never_shows_the_old_one() {
        let app = app([activity(), playing(456), playing(456)]).await;
        app.api
            .lock()
            .info
            .first([Ok(game_info()), Err(RaError::Timeout)]);
        let snapshots = app.finish().await;
        assert_eq!(None, snapshots[1].presence);
        assert_eq!(2, app.updates().len());
        assert_eq!(LOAD.to_vec(), app.requests()[2]);
    }

    #[tokio::test(start_paused = true)]
    async fn an_unknown_mode_is_asked_again_before_anything_is_shown() {
        let app = app([activity(), activity()]).await;
        {
            let mut api = app.api.lock();
            api.recent.always(Ok(Vec::new()));
            let hardcore = vec![unlocked(GAME, None, Some(NOW))];
            api.player_game
                .first([Err(RaError::Status(503)), Ok(hardcore)]);
        }
        app.finish().await;
        assert_eq!([60], *app.waits());
        assert_eq!([LOAD.to_vec(), LOAD.to_vec()], *app.requests());
        assert_eq!(1, app.updates().len());
        assert_eq!("🏆 Hardcore", app.updates()[0].state);
    }

    #[tokio::test(start_paused = true)]
    async fn a_closed_discord_needs_no_new_details_and_keeps_the_interval() {
        for (error, status) in [
            (SinkError::NotOpen, Status::DiscordNotOpen),
            (SinkError::NoAnswer, Status::DiscordNotOpen),
            (SinkError::Refused("no".to_owned()), Status::DiscordRefused),
        ] {
            let app = app([activity(), activity()]).await;
            app.discord.lock().errors.push_back(error);
            let snapshots = app.finish().await;
            assert_eq!([status, Status::Shown], *statuses(&snapshots));
            assert_eq!(None, snapshots[0].presence);
            assert!(snapshots[0].last_game.is_some());
            assert_eq!([45], *app.waits());
            assert!(app.requests()[1].is_empty());
        }
    }

    #[tokio::test(start_paused = true)]
    async fn broken_metadata_is_an_error() {
        let app = app([activity(), activity()]).await;
        {
            let mut api = app.api.lock();
            api.info.always(Ok(GameInfo::default()));
            api.game
                .first([Err(RaError::UnexpectedResponse), Ok(metadata())]);
        }
        app.finish().await;
        assert_eq!([60], *app.waits());
        assert_eq!(1, app.updates().len());
    }
}

mod roles {
    use super::*;

    fn roles(snapshots: &[Snapshot]) -> Vec<(Option<Role>, bool)> {
        snapshots.iter().map(|s| (s.role, s.dev_mode)).collect()
    }

    #[tokio::test(start_paused = true)]
    async fn every_check_updates_the_role() {
        let app = app([
            activity(),
            with_roles(Some("writer"), Some(&["writer", "developer"])),
            with_roles(Some("code-reviewer"), Some(&["code-reviewer"])),
            activity(),
        ])
        .await;
        let snapshots = app.finish().await;
        assert_eq!(
            [
                (Some(Role::Artist), false),
                (Some(Role::Writer), true),
                (Some(Role::CodeReviewer), true),
                (Some(Role::Artist), false),
            ],
            *roles(&snapshots)
        );
        assert!(app.requests()[1..].iter().all(Vec::is_empty));
        assert_eq!(Some(Role::Artist), app.state().role);
    }

    #[tokio::test(start_paused = true)]
    async fn an_unknown_role_asks_for_the_permissions_once() {
        let unknown = with_roles(Some("new-role"), None);
        let answers = [
            Ok(unknown.clone()),
            Err(RaError::Timeout),
            Ok(unknown.clone()),
            Ok(unknown),
        ];
        let app = App::new(answers, Config::default()).await;
        app.api.lock().permissions.always(Ok(Some(3)));
        let snapshots = app.finish().await;
        assert_eq!([(Some(Role::Developer), true); 3], *roles(&snapshots));
        assert_eq!(vec!["permissions", "info", "recent"], app.requests()[0]);
        assert!(app.requests()[1..].iter().all(Vec::is_empty));
    }

    #[tokio::test(start_paused = true)]
    async fn an_empty_role_list_wins_over_old_permissions() {
        let app = app([with_roles(None, Some(&[]))]).await;
        app.api.lock().permissions.always(Ok(Some(5)));
        assert_eq!([(Some(Role::Admin), false)], *roles(&app.finish().await));
    }

    #[tokio::test(start_paused = true)]
    async fn failed_permissions_are_asked_again_before_the_game() {
        let unknown = with_roles(None, None);
        let app = app(vec![unknown; 3]).await;
        app.api
            .lock()
            .permissions
            .first([Err(RaError::Timeout), Ok(Some(3))]);
        app.finish().await;
        assert_eq!(
            [
                vec!["permissions"],
                vec!["permissions", "info", "recent"],
                vec![],
            ],
            *app.requests()
        );
        assert_eq!([60, 45], *app.waits());
    }

    #[tokio::test(start_paused = true)]
    async fn only_a_rejected_key_hides_the_role() {
        let developer = with_roles(Some("developer"), Some(&["developer"]));
        let answers = [
            Ok(developer),
            Err(RaError::Network),
            Err(RaError::InvalidKey),
        ];
        let app = App::new(answers, Config::default()).await;
        assert_eq!(
            [
                (Some(Role::Developer), true),
                (Some(Role::Developer), true),
                (None, false),
            ],
            *roles(&app.finish().await)
        );
    }
}
