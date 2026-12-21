use std::fs;
use std::time::Duration;

use cheevo_core::config::{ClearAfter, Config};
use cheevo_core::ra::RaError;
use cheevo_core::roles::Role;
use cheevo_core::settings::KeyState;
use tokio::time::{Instant, sleep};

use super::fakes::{App, activity, with_roles};
use crate::runtime::{ConnectError, Status, lock};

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
    assert_eq!(Some(Role::Artist), snapshot.role);
}
