use std::fs;
use std::time::Duration;

use cheevo_core::config::{ClearAfter, Config};
use cheevo_core::ra::{RaError, UserActivity};
use cheevo_core::roles::Role;
use cheevo_core::secrets::KeyLocation;
use cheevo_core::settings::KeyState;
use cheevo_discord::SinkError;
use tokio::time::{Instant, sleep};

use super::fakes::{App, NOW, activity, with_roles};
use crate::runtime::{Account, ConnectError, SavedKey, SignOutError, Status, lock};

async fn app(checks: usize) -> App {
    App::new(vec![Ok(activity()); checks], Config::default()).await
}

#[tokio::test(start_paused = true)]
async fn try_now_ends_the_wait() {
    let answers = [Err(RaError::Network), Ok(activity()), Ok(activity())];
    let app = App::new(answers, Config::default()).await;
    tokio::join!(app.finish(), async {
        sleep(Duration::from_secs(5)).await;
        app.runtime.try_now();
    });
    assert_eq!([5, 45], *app.waits());
}

#[tokio::test(start_paused = true)]
async fn try_now_during_a_check_does_not_add_another_one() {
    let app = app(2).await;
    app.runtime.try_now();
    app.finish().await;
    assert_eq!([45], *app.waits());
}

#[tokio::test(start_paused = true)]
async fn disconnect_clears_the_presence_and_can_start_again() {
    let config = Config {
        clear_after: ClearAfter::Never,
        ..Config::default()
    };
    let app = App::new(vec![Ok(activity()); 3], config).await;
    app.runtime.connect_saved().await.unwrap();
    sleep(Duration::from_secs(50)).await;
    assert_eq!(Status::Shown, app.runtime.snapshot().status);
    assert!(app.discord.lock().shown.is_some());

    app.runtime.disconnect().await;
    let stopped = app.runtime.snapshot();
    assert_eq!(Status::Stopped, stopped.status);
    assert_eq!((None, None), (stopped.wait_seconds, stopped.presence));
    assert!(stopped.last_game.is_some());
    assert_eq!(None, app.discord.lock().shown);
    sleep(Duration::from_secs(600)).await;
    assert_eq!(2, app.requests().len());

    app.runtime.connect_saved().await.unwrap();
    sleep(Duration::from_secs(1)).await;
    assert_eq!(3, app.requests().len());
    assert_eq!(vec!["info", "recent"], app.requests()[2]);
}

#[tokio::test(start_paused = true)]
async fn disconnect_does_not_wait_for_a_running_request() {
    let app = app(1).await;
    app.api.lock().stuck_on = Some("info");
    app.runtime.connect_saved().await.unwrap();
    sleep(Duration::from_secs(1)).await;
    let before = Instant::now();
    app.runtime.disconnect().await;
    assert_eq!(before, Instant::now());
    assert_eq!([vec!["info"]], *app.requests());
    assert_eq!(Status::Stopped, app.runtime.snapshot().status);
}

#[tokio::test(start_paused = true)]
async fn connecting_twice_keeps_one_session() {
    let app = app(3).await;
    app.runtime.connect_saved().await.unwrap();
    app.runtime.connect_saved().await.unwrap();
    sleep(Duration::from_secs(50)).await;
    assert_eq!([45], *app.waits());
}

#[tokio::test(start_paused = true)]
async fn missing_credentials_are_a_status() {
    let app = App::unconfigured([]);
    assert_eq!(Status::Starting, app.runtime.snapshot().status);
    app.load().await;
    let missing = Err(ConnectError::MissingCredentials);
    assert_eq!(missing, app.runtime.connect_saved().await);
    assert_eq!(Status::MissingCredentials, app.runtime.snapshot().status);
    assert_eq!(missing, app.runtime.connect("user", None).await);
    assert_eq!(missing, app.runtime.connect("user", Some("  ")).await);
}

#[tokio::test(start_paused = true)]
async fn new_credentials_are_kept_and_start_a_new_session() {
    let developer = with_roles(Some("developer"), Some(&["developer"]));
    let app = App::new([Ok(developer), Ok(activity())], Config::default()).await;
    app.runtime.connect_saved().await.unwrap();
    sleep(Duration::from_secs(1)).await;
    assert_eq!(Some(Role::Developer), app.state().role);

    app.runtime
        .connect(" another ", Some("another-key"))
        .await
        .unwrap();
    assert_eq!(None, app.state().role);
    assert_eq!(None, app.state().last_game);
    sleep(Duration::from_secs(1)).await;
    let users: Vec<_> = app
        .api
        .lock()
        .users
        .iter()
        .map(|user| (user.username.clone(), user.key.expose().to_owned()))
        .collect();
    assert_eq!(
        [
            ("user".to_owned(), "test-api-key".to_owned()),
            ("another".to_owned(), "another-key".to_owned()),
        ],
        *users
    );
    assert_eq!(
        [vec!["info", "recent"], vec!["info", "recent"]],
        *app.requests()
    );
    assert_eq!("another", app.runtime.settings().await.username);
    let config = fs::read_to_string(app.paths.config_file()).unwrap();
    assert!(config.contains("another") && !config.contains("another-key"));
    let kept = app.keys.0.lock().unwrap().key.clone().unwrap();
    assert_eq!("another-key", kept.expose());
}

#[tokio::test(start_paused = true)]
async fn a_new_name_keeps_the_saved_key() {
    let app = app(1).await;
    app.runtime.connect("another", None).await.unwrap();
    sleep(Duration::from_secs(1)).await;
    let users = app.api.lock().users.clone();
    assert_eq!("another", users[0].username);
    assert_eq!("test-api-key", users[0].key.expose());
}

#[tokio::test(start_paused = true)]
async fn a_key_that_cannot_be_kept_still_works_until_the_app_ends() {
    let app = App::unconfigured([Ok(activity())]);
    app.keys.0.lock().unwrap().broken = true;
    app.load().await;
    app.runtime.connect("user", Some("new-key")).await.unwrap();
    sleep(Duration::from_secs(1)).await;
    assert_eq!(Status::Shown, app.runtime.snapshot().status);
    assert!(matches!(*lock(&app.runtime.key), KeyState::NotKept(_)));
}

#[tokio::test(start_paused = true)]
async fn settings_are_saved_without_changing_the_account() {
    let app = app(0).await;
    let settings = Config {
        username: "someone-else".to_owned(),
        interval: 90,
        ..Config::default()
    };
    app.runtime.save_settings(settings).await.unwrap();
    let saved = app.runtime.settings().await;
    assert_eq!(("user", 90), (saved.username.as_str(), saved.interval));
    let file = fs::read_to_string(app.paths.config_file()).unwrap();
    assert_eq!(saved, serde_json::from_str(&file).unwrap());
}

#[tokio::test(start_paused = true)]
async fn settings_wait_until_the_file_is_loaded() {
    let app = App::unconfigured([]);
    fs::create_dir_all(&app.paths.config_dir).unwrap();
    fs::write(
        app.paths.config_file(),
        r#"{"schema_version": 3, "username": "bob"}"#,
    )
    .unwrap();
    let (settings, ()) = tokio::join!(app.runtime.settings(), async {
        sleep(Duration::from_secs(1)).await;
        app.load().await;
    });
    assert_eq!("bob", settings.username);
}

#[tokio::test(start_paused = true)]
async fn the_last_game_is_there_right_after_a_restart() {
    let first = app(1).await;
    first.runtime.connect_saved().await.unwrap();
    sleep(Duration::from_secs(1)).await;
    let restarted =
        crate::runtime::Shared::new(first.paths.clone(), Box::new(|| super::fakes::NOW));
    let snapshot = restarted.snapshot.borrow().clone();
    assert_eq!(Status::Starting, snapshot.status);
    assert_eq!("Mega Game", snapshot.last_game.unwrap().title);
    assert_eq!(10, snapshot.badges.len());
    assert_eq!(None, snapshot.badges[0]);
    assert_eq!(
        Some("https://media.retroachievements.org/Badge/00001"),
        snapshot.badges[1].as_deref()
    );
    assert_eq!(Some(Role::Artist), snapshot.role);
}

fn account(username: &str, key: SavedKey) -> Account {
    Account {
        username: username.to_owned(),
        key,
        key_location: KeyLocation::Keyring,
    }
}

#[tokio::test(start_paused = true)]
async fn signing_out_forgets_the_account_but_keeps_the_settings() {
    let config = Config {
        interval: 90,
        ..Config::default()
    };
    let app = App::new([Ok(activity())], config).await;
    app.runtime.connect_saved().await.unwrap();
    sleep(Duration::from_secs(1)).await;
    assert_eq!(
        account("user", SavedKey::Saved),
        app.runtime.account().await
    );

    app.runtime.sign_out().await.unwrap();
    assert_eq!(account("", SavedKey::Missing), app.runtime.account().await);
    assert_eq!(None, app.runtime.saved_key());
    assert_eq!(None, app.keys.0.lock().unwrap().key);
    assert_eq!(90, app.runtime.settings().await.interval);
    assert_eq!((None, None), (app.state().last_game, app.state().role));
    assert_eq!(None, app.discord.lock().shown);
    let snapshot = app.runtime.snapshot();
    assert_eq!(Status::MissingCredentials, snapshot.status);
    assert_eq!((None, None), (snapshot.last_game, snapshot.game_image));
    let missing = Err(ConnectError::MissingCredentials);
    assert_eq!(missing, app.runtime.connect_saved().await);
}

#[tokio::test(start_paused = true)]
async fn a_key_that_cannot_be_removed_keeps_the_account() {
    let app = app(0).await;
    app.keys.0.lock().unwrap().broken = true;
    let failed = Err(SignOutError::KeyNotRemoved);
    assert_eq!(failed, app.runtime.sign_out().await);
    assert_eq!(
        account("user", SavedKey::Saved),
        app.runtime.account().await
    );
}

#[tokio::test(start_paused = true)]
async fn the_preview_follows_the_settings_without_saving_them() {
    let app = app(1).await;
    let settings = Config::default();
    assert_eq!(None, app.runtime.preview(&settings, false));
    app.runtime.connect_saved().await.unwrap();
    sleep(Duration::from_secs(1)).await;
    assert_eq!(
        app.discord.lock().shown,
        app.runtime.preview(&settings, false)
    );

    let changed = Config {
        show_console_name_in_title: true,
        show_profile_button: false,
        ..Config::default()
    };
    let preview = app.runtime.preview(&changed, false).unwrap();
    assert_eq!("Mega Game (NES)", preview.name);
    assert_eq!(1, preview.buttons.len());
    assert_eq!(1, app.updates().len());

    let developing = app.runtime.preview(&settings, true).unwrap();
    assert_eq!("Developing RetroAchievements", developing.name);
    assert_eq!(Some("Mega Game"), developing.details.as_deref());

    app.runtime.disconnect().await;
    assert_eq!(None, app.runtime.preview(&settings, false));
}

#[tokio::test(start_paused = true)]
async fn a_developer_can_preview_playing() {
    let developing = UserActivity {
        rich_presence: "Fixing Achievements".to_owned(),
        ..activity()
    };
    let app = App::new([Ok(developing)], Config::default()).await;
    app.runtime.connect_saved().await.unwrap();
    sleep(Duration::from_secs(1)).await;
    let preview = |developing| {
        let preview = app.runtime.preview(&Config::default(), developing);
        preview.unwrap()
    };
    assert_eq!("Fixing RetroAchievements", preview(true).name);
    let playing = preview(false);
    assert_eq!(("Mega Game", None), (&*playing.name, playing.details));
}

#[tokio::test(start_paused = true)]
async fn the_rich_presence_line_stays_while_discord_is_closed() {
    let answers = [Ok(activity()), Ok(activity()), Err(RaError::Network)];
    let app = App::new(answers, Config::default()).await;
    app.discord.lock().errors.push_back(SinkError::NotOpen);
    let lines: Vec<_> = app
        .finish()
        .await
        .into_iter()
        .map(|snapshot| (snapshot.status, snapshot.rich_presence))
        .collect();
    let playing = Some("Playing Level 1".to_owned());
    let failed = Status::RaFailed {
        error: RaError::Network,
    };
    assert_eq!(
        [
            (Status::DiscordNotOpen, playing.clone()),
            (Status::Shown, playing),
            (failed, None),
        ],
        *lines
    );
}

#[tokio::test(start_paused = true)]
async fn a_version_is_announced_once_even_after_a_restart() {
    let app = app(0).await;
    assert!(app.runtime.announce_once("2.1.0"));
    assert!(!app.runtime.announce_once("2.1.0"));
    assert_eq!(Some("2.1.0"), app.state().notified_version.as_deref());
    assert!(app.runtime.announce_once("2.2.0"));
}

#[tokio::test(start_paused = true)]
async fn the_last_update_check_is_kept() {
    let app = app(0).await;
    assert_eq!(None, app.runtime.last_update_check());
    app.runtime.keep_update_check(NOW);
    assert_eq!(Some(NOW), app.runtime.last_update_check());
    assert_eq!(Some(NOW), app.state().last_update_check);
}
