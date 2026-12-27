use std::collections::BTreeMap;
use std::net::TcpListener;
use std::time::Duration;

use cheevo_core::achievements::{Achievement, AchievementDetails, PlayMode, Progress, Unlock};
use cheevo_core::leaderboards::{Leaderboard, Standing};
use cheevo_core::popup::Points;
use cheevo_core::ra::{
    Credentials, GameInfo, GameMetadata, PlayerGame, RaClient, RaError, UserActivity, latest_mode,
};
use cheevo_core::secrets::ApiKey;
use serde_json::{Value, json};
use time::OffsetDateTime;
use time::macros::datetime;
use wiremock::matchers::{any, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const TIMEOUT: Duration = Duration::from_millis(300);
// Windows takes about two seconds to refuse a connection.
const REFUSAL_TIMEOUT: Duration = Duration::from_secs(30);
const NOW: OffsetDateTime = datetime!(2026-09-24 10:30 UTC);

struct Api {
    server: MockServer,
    client: RaClient,
}

impl Api {
    async fn answering(response: ResponseTemplate) -> Self {
        let server = MockServer::start().await;
        Mock::given(any())
            .respond_with(response)
            .mount(&server)
            .await;
        let client = client(&server.uri(), TIMEOUT);
        Self { server, client }
    }

    async fn json(payload: &Value) -> Self {
        Self::answering(ResponseTemplate::new(200).set_body_json(payload)).await
    }

    async fn requests(&self) -> Vec<Request> {
        self.server.received_requests().await.unwrap()
    }

    async fn only_request(&self) -> (String, BTreeMap<String, String>, Request) {
        let requests = self.requests().await;
        let [request] = requests.as_slice() else {
            panic!("expected one request, got {}", requests.len());
        };
        let query = request.url.query_pairs().into_owned().collect();
        (request.url.path().to_owned(), query, request.clone())
    }
}

fn client(url: &str, timeout: Duration) -> RaClient {
    RaClient::with_urls(&format!("{url}/API/"), &format!("{url}/v2/"), timeout).unwrap()
}

fn user() -> Credentials {
    named("user")
}

fn named(username: &str) -> Credentials {
    Credentials {
        username: username.to_owned(),
        key: ApiKey::new("secret-key").unwrap(),
    }
}

fn query(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

fn header<'a>(request: &'a Request, name: &str) -> Option<&'a str> {
    request
        .headers
        .get(name)
        .map(|value| value.to_str().unwrap())
}

fn activity() -> Value {
    json!({
        "data": {
            "type": "users",
            "id": "01JUSEREXAMPLE",
            "attributes": {
                "richPresence": "Playing Level 1",
                "richPresenceUpdatedAt": "2026-09-24T10:30:00.123456Z",
                "visibleRole": "code-reviewer",
                "displayableRoles": ["developer", "code-reviewer"],
            },
            "relationships": {"lastGame": {"data": {"type": "games", "id": "123"}}},
        },
        "included": [
            {"type": "games", "id": "123", "attributes": {"title": "~Hack~ Mega Game"}},
        ],
    })
}

fn player_game(id: &str) -> Value {
    json!({
        "type": "player-games",
        "id": "9001",
        "attributes": {
            "lastUnlockAt": "2026-09-24T12:30:00+02:00",
            "lastUnlockHardcoreAt": "2026-09-24T10:00:00Z",
        },
        "relationships": {"game": {"data": {"type": "games", "id": id}}},
    })
}

async fn fetch_activity(payload: &Value) -> Result<UserActivity, RaError> {
    Api::json(payload).await.client.user_activity(&user()).await
}

async fn fetch_games(payload: &Value) -> Result<Vec<PlayerGame>, RaError> {
    Api::json(payload)
        .await
        .client
        .recent_games(&user(), 10)
        .await
}

async fn all_failures(client: &RaClient) -> [Option<RaError>; 10] {
    let user = user();
    [
        client.user_activity(&user).await.err(),
        client.recent_games(&user, 10).await.err(),
        client.player_game(&user, 123).await.err(),
        client.permissions(&user).await.err(),
        client.game(&user, 123).await.err(),
        client.user_progress(&user, 123).await.err(),
        client.game_info(&user, 123).await.err(),
        client.leaderboards(&user, 123).await.err(),
        client.standings(&user, 123).await.err(),
        client.leaderboard_entries(&user, 123).await.err(),
    ]
}

#[tokio::test]
async fn activity_request_names_its_fields_and_sends_the_key_as_a_header() {
    let api = Api::json(&activity()).await;

    let result = api
        .client
        .user_activity(&named(" Some User/Ü? "))
        .await
        .unwrap();

    let (path, parameters, request) = api.only_request().await;
    assert_eq!("/v2/users/Some%20User%2F%C3%9C%3F", path);
    assert_eq!(
        query(&[
            (
                "fields[users]",
                "richPresence,richPresenceUpdatedAt,visibleRole,displayableRoles,lastGame"
            ),
            ("include", "lastGame"),
            ("fields[games]", "title"),
        ]),
        parameters
    );
    assert_eq!(Some("secret-key"), header(&request, "X-API-Key"));
    assert_eq!(Some("application/vnd.api+json"), header(&request, "Accept"));
    assert_eq!(
        Some(concat!("CheevoPresence/", env!("CARGO_PKG_VERSION"))),
        header(&request, "User-Agent")
    );
    assert_eq!(
        UserActivity {
            game: Some((123, "~Hack~ Mega Game".to_owned())),
            rich_presence: "Playing Level 1".to_owned(),
            updated_at: Some(datetime!(2026-09-24 10:30:00.123456 UTC)),
            visible_role: Some("code-reviewer".to_owned()),
            displayable_roles: Some(vec!["developer".to_owned(), "code-reviewer".to_owned()]),
        },
        result
    );
}

#[tokio::test]
async fn timestamps_are_normalized_to_utc() {
    for timestamp in [
        "2026-09-24T10:30:00.123456Z",
        "2026-09-24T10:30:00.123456+00:00",
        "2026-09-24T12:30:00.123456+02:00",
        "2026-09-24T05:00:00.123456-05:30",
    ] {
        let mut payload = activity();
        payload["data"]["attributes"]["richPresenceUpdatedAt"] = json!(timestamp);
        let updated_at = fetch_activity(&payload).await.unwrap().updated_at.unwrap();
        assert_eq!(datetime!(2026-09-24 10:30:00.123456 UTC), updated_at);
        assert!(updated_at.offset().is_utc());
    }
}

#[tokio::test]
async fn a_user_who_never_played_has_no_game() {
    let mut payload = activity();
    payload["data"]["attributes"]["richPresence"] = Value::Null;
    payload["data"]["attributes"]["richPresenceUpdatedAt"] = Value::Null;
    payload["data"]["relationships"]["lastGame"]["data"] = Value::Null;
    payload["included"] = json!([]);

    let result = fetch_activity(&payload).await.unwrap();

    assert_eq!(None, result.game);
    assert_eq!(None, result.updated_at);
    assert_eq!("", result.rich_presence);
}

#[tokio::test]
async fn the_last_game_is_matched_by_type_and_id() {
    let mut payload = activity();
    payload["included"] = json!([
        {"type": "systems", "id": "123", "attributes": {"name": "NES"}},
        {"type": "games", "id": "456", "attributes": {"title": "Other"}},
        {"type": "games", "id": "123", "attributes": {"title": "~Hack~ Mega Game"}},
    ]);
    assert_eq!(
        Some((123, "~Hack~ Mega Game".to_owned())),
        fetch_activity(&payload).await.unwrap().game
    );
}

#[tokio::test]
async fn a_sparse_response_may_leave_out_the_link_to_the_game() {
    let mut payload = activity();
    payload["data"]
        .as_object_mut()
        .unwrap()
        .remove("relationships");
    let game = fetch_activity(&payload).await.unwrap().game;
    assert_eq!(Some(123), game.map(|(id, _)| id));

    payload["included"] = json!([]);
    assert_eq!(None, fetch_activity(&payload).await.unwrap().game);
}

#[tokio::test]
async fn unknown_roles_are_kept_and_empty_differs_from_missing() {
    for (roles, expected) in [
        (json!([]), Some(vec![])),
        (json!(null), None),
        (json!(["new-role"]), Some(vec!["new-role".to_owned()])),
    ] {
        let mut payload = activity();
        payload["data"]["attributes"]["visibleRole"] = Value::Null;
        payload["data"]["attributes"]["displayableRoles"] = roles;
        let result = fetch_activity(&payload).await.unwrap();
        assert_eq!(None, result.visible_role);
        assert_eq!(expected, result.displayable_roles);
    }
    let mut payload = activity();
    let attributes = payload["data"]["attributes"].as_object_mut().unwrap();
    attributes.remove("visibleRole");
    attributes.remove("displayableRoles");
    assert_eq!(
        None,
        fetch_activity(&payload).await.unwrap().displayable_roles
    );
}

#[tokio::test]
async fn malformed_activity_documents_are_rejected() {
    let mut with_errors = activity();
    with_errors["errors"] = json!([]);
    for payload in [
        json!(null),
        json!([]),
        json!({}),
        json!({"errors": [{"status": "401"}]}),
        json!({"data": null}),
        json!({"data": []}),
        json!({"data": {"type": "games", "id": "123", "attributes": {}}}),
        json!({"data": {"type": "users", "attributes": {}}}),
        json!({"data": {"type": "users", "id": "123", "attributes": []}}),
        with_errors,
    ] {
        assert_eq!(
            Err(RaError::UnexpectedResponse),
            fetch_activity(&payload).await,
            "{payload}"
        );
    }
}

#[tokio::test]
async fn invalid_activity_fields_are_rejected() {
    for (field, values) in [
        ("richPresence", vec![json!(123), json!([]), json!({})]),
        (
            "richPresenceUpdatedAt",
            vec![
                json!(123),
                json!(""),
                json!("bad"),
                json!("2026-09-24"),
                json!("2026-09-24T10:30:00"),
                json!("2026-02-30T10:30:00Z"),
            ],
        ),
        ("visibleRole", vec![json!(123), json!([]), json!({})]),
        (
            "displayableRoles",
            vec![json!("developer"), json!({}), json!([null]), json!([123])],
        ),
    ] {
        for value in values {
            let mut payload = activity();
            payload["data"]["attributes"][field] = value.clone();
            assert_eq!(
                Err(RaError::UnexpectedResponse),
                fetch_activity(&payload).await,
                "{field} {value}"
            );
        }
    }
    for field in ["richPresence", "richPresenceUpdatedAt"] {
        let mut payload = activity();
        payload["data"]["attributes"]
            .as_object_mut()
            .unwrap()
            .remove(field);
        assert_eq!(
            Err(RaError::UnexpectedResponse),
            fetch_activity(&payload).await,
            "{field}"
        );
    }
}

#[tokio::test]
async fn invalid_links_to_the_last_game_are_rejected() {
    let ids = [
        json!(null),
        json!(true),
        json!(123),
        json!(""),
        json!("0"),
        json!("-1"),
        json!("abc"),
        json!("1.5"),
    ];
    let links = [
        json!(null),
        json!([]),
        json!({}),
        json!({"data": []}),
        json!({"data": {"type": "users", "id": "123"}}),
    ];
    let games = ids.map(|id| json!({"data": {"type": "games", "id": id}}));
    for link in links.into_iter().chain(games) {
        let mut payload = activity();
        payload["data"]["relationships"]["lastGame"] = link.clone();
        assert_eq!(
            Err(RaError::UnexpectedResponse),
            fetch_activity(&payload).await,
            "{link}"
        );
    }
}

#[tokio::test]
async fn missing_conflicting_or_malformed_games_are_rejected() {
    let game = activity()["included"][0].clone();
    for included in [
        json!(null),
        json!({}),
        json!([]),
        json!([null]),
        json!([{"type": "games", "id": "456"}]),
        json!([{"type": "games", "id": "123", "attributes": {}}]),
        json!([{"type": "games", "id": "123", "attributes": {"title": null}}]),
        json!([game, game]),
    ] {
        let mut payload = activity();
        payload["included"] = included.clone();
        assert_eq!(
            Err(RaError::UnexpectedResponse),
            fetch_activity(&payload).await,
            "{included}"
        );
    }
    let mut payload = activity();
    payload["data"]["relationships"]["lastGame"]["data"] = Value::Null;
    assert_eq!(
        Err(RaError::UnexpectedResponse),
        fetch_activity(&payload).await
    );
}

#[tokio::test]
async fn an_ambiguous_game_without_a_link_is_rejected() {
    let other = json!({"type": "games", "id": "456", "attributes": {"title": "Other"}});
    for included in [
        Some(json!([activity()["included"][0], other])),
        Some(json!([{"type": "systems", "id": "123"}])),
        None,
    ] {
        let mut payload = activity();
        payload["data"]
            .as_object_mut()
            .unwrap()
            .remove("relationships");
        match &included {
            Some(included) => payload["included"] = included.clone(),
            None => drop(payload.as_object_mut().unwrap().remove("included")),
        }
        assert_eq!(
            Err(RaError::UnexpectedResponse),
            fetch_activity(&payload).await,
            "{included:?}"
        );
    }
}

#[tokio::test]
async fn recent_games_are_requested_without_game_attributes() {
    let api = Api::json(&json!({
        "data": [player_game("123")],
        "links": {"next": "https://api.example.test/next"},
    }))
    .await;

    let games = api
        .client
        .recent_games(&named(" Some User/ "), 10)
        .await
        .unwrap();

    let (path, parameters, request) = api.only_request().await;
    assert_eq!("/v2/users/Some%20User%2F/player-games", path);
    assert_eq!(
        query(&[
            (
                "fields[player-games]",
                "lastUnlockAt,lastUnlockHardcoreAt,game"
            ),
            ("include", "game"),
            ("fields[games]", ""),
            ("sort", "-lastPlayedAt"),
            ("page[number]", "1"),
            ("page[size]", "10"),
        ]),
        parameters
    );
    assert_eq!(Some("secret-key"), header(&request, "X-API-Key"));
    assert_eq!(
        vec![PlayerGame {
            game_id: 123,
            last_unlock: Some(NOW),
            last_hardcore_unlock: Some(datetime!(2026-09-24 10:00 UTC)),
        }],
        games
    );
}

#[tokio::test]
async fn one_game_can_be_looked_up_directly() {
    let api = Api::json(&json!({"data": [player_game("456")]})).await;
    let games = api.client.player_game(&user(), 456).await.unwrap();
    let (_, parameters, _) = api.only_request().await;
    assert_eq!(456, games[0].game_id);
    assert_eq!("456", parameters["filter[gameId]"]);
    assert_eq!("1", parameters["page[size]"]);
}

#[tokio::test]
async fn empty_collections_and_missing_unlocks_are_valid() {
    assert_eq!(Ok(vec![]), fetch_games(&json!({"data": []})).await);
    let mut game = player_game("123");
    game["attributes"] = json!({"lastUnlockAt": null, "lastUnlockHardcoreAt": null});
    assert_eq!(
        Ok(vec![PlayerGame {
            game_id: 123,
            last_unlock: None,
            last_hardcore_unlock: None,
        }]),
        fetch_games(&json!({"data": [game]})).await
    );
}

#[tokio::test]
async fn malformed_collections_are_rejected() {
    let mut payloads = vec![
        json!({}),
        json!({"data": null}),
        json!({"data": {}}),
        json!({"data": [null]}),
        json!({"data": [{}]}),
    ];
    for (key, value) in [
        ("type", json!("games")),
        ("id", json!(null)),
        ("attributes", json!(null)),
        ("relationships", json!({})),
    ] {
        let mut game = player_game("123");
        game[key] = value;
        payloads.push(json!({"data": [game]}));
    }
    for field in ["lastUnlockAt", "lastUnlockHardcoreAt"] {
        let mut game = player_game("123");
        game["attributes"][field] = json!("bad");
        payloads.push(json!({"data": [game]}));
        let mut game = player_game("123");
        game["attributes"].as_object_mut().unwrap().remove(field);
        payloads.push(json!({"data": [game]}));
    }
    for payload in payloads {
        assert_eq!(
            Err(RaError::UnexpectedResponse),
            fetch_games(&payload).await,
            "{payload}"
        );
    }
}

#[test]
fn the_latest_unlock_decides_the_mode_and_hardcore_wins_ties() {
    let game = |softcore, hardcore| PlayerGame {
        game_id: 1,
        last_unlock: softcore,
        last_hardcore_unlock: hardcore,
    };
    let yesterday = NOW - time::Duration::days(1);
    assert_eq!(None, latest_mode(&[]));
    assert_eq!(None, latest_mode(&[game(None, None)]));
    assert_eq!(
        Some(PlayMode::Softcore),
        latest_mode(&[game(None, Some(yesterday)), game(Some(NOW), None)])
    );
    assert_eq!(
        Some(PlayMode::Hardcore),
        latest_mode(&[
            game(None, Some(yesterday)),
            game(Some(NOW), None),
            game(None, Some(NOW)),
        ])
    );
}

#[tokio::test]
async fn older_endpoints_use_their_own_parameters() {
    let game = json!({
        "GameTitle": "Mega Game", "ConsoleID": "7", "ConsoleName": "NES", "ImageIcon": "/i.png",
    });
    let api = Api::json(&game).await;
    assert_eq!(
        Ok(GameMetadata {
            title: "Mega Game".to_owned(),
            console_id: 7,
            console_name: "NES".to_owned(),
            image_icon: Some("/i.png".to_owned()),
        }),
        api.client.game(&user(), 123).await
    );
    let (path, parameters, request) = api.only_request().await;
    assert_eq!("/API/API_GetGame.php", path);
    assert_eq!(
        query(&[("z", "user"), ("y", "secret-key"), ("i", "123")]),
        parameters
    );
    assert_eq!(None, header(&request, "X-API-Key"));

    let progress = json!({"123": {
        "NumPossibleAchievements": 10, "NumAchieved": "4", "NumAchievedHardcore": 3,
    }});
    let api = Api::json(&progress).await;
    assert_eq!(
        Ok(Progress {
            total: 10,
            earned: 4,
            earned_hardcore: 3,
        }),
        api.client.user_progress(&user(), 123).await
    );
    let (path, parameters, _) = api.only_request().await;
    assert_eq!("/API/API_GetUserProgress.php", path);
    assert_eq!(
        query(&[("u", "user"), ("y", "secret-key"), ("i", "123")]),
        parameters
    );

    for (permissions, expected) in [
        (json!(5), Some(5)),
        (json!("3"), Some(3)),
        (json!("bad"), None),
    ] {
        let api = Api::json(&json!({"Permissions": permissions})).await;
        assert_eq!(Ok(expected), api.client.permissions(&user()).await);
        let (path, parameters, _) = api.only_request().await;
        assert_eq!("/API/API_GetUserProfile.php", path);
        assert_eq!(query(&[("u", "user"), ("y", "secret-key")]), parameters);
    }
}

fn achievement(unlock: Unlock, badge: Option<&str>) -> Achievement {
    Achievement {
        unlock,
        badge: badge.map(str::to_owned),
    }
}

#[tokio::test]
async fn game_info_lists_achievements_in_display_order() {
    let api = Api::json(&json!({
        "ID": 668,
        "Title": "Mega Game",
        "ConsoleID": 7,
        "ConsoleName": "NES",
        "ImageIcon": null,
        "NumAchievements": 4,
        "NumAwardedToUser": 2,
        "NumAwardedToUserHardcore": 1,
        "UserTotalPlaytime": 22330,
        "Achievements": {
            "10": {"DisplayOrder": 2, "DateEarned": "2026-09-24 10:30:00", "BadgeName": "250336"},
            "9": {"DisplayOrder": 2, "BadgeName": "../1"},
            "11": {
                "DisplayOrder": 1,
                "DateEarned": "2026-09-24 10:30:00",
                "DateEarnedHardcore": "2026-09-24 10:30:00",
                "BadgeName": "00136",
                "Title": "Key Moment",
                "Description": "Find the key",
                "Points": 25,
            },
            "8": {"DisplayOrder": 3, "DateEarned": ""},
        },
    }))
    .await;

    assert_eq!(
        Ok(GameInfo {
            metadata: Some(GameMetadata {
                title: "Mega Game".to_owned(),
                console_id: 7,
                console_name: "NES".to_owned(),
                image_icon: None,
            }),
            progress: Some(Progress {
                total: 4,
                earned: 2,
                earned_hardcore: 1,
            }),
            playtime_seconds: Some(22330),
            achievements: vec![
                achievement(Unlock::Hardcore, Some("00136")),
                achievement(Unlock::Locked, None),
                achievement(Unlock::Softcore, Some("250336")),
                achievement(Unlock::Locked, None),
            ],
            details: BTreeMap::from([(
                11,
                AchievementDetails {
                    unlock: Unlock::Hardcore,
                    title: "Key Moment".to_owned(),
                    description: "Find the key".to_owned(),
                    points: 25,
                    badge: Some("00136".to_owned()),
                },
            )]),
        }),
        api.client.game_info(&user(), 668).await
    );
    let (path, parameters, _) = api.only_request().await;
    assert_eq!("/API/API_GetGameInfoAndUserProgress.php", path);
    assert_eq!(
        query(&[("u", "user"), ("y", "secret-key"), ("g", "668")]),
        parameters
    );
}

#[tokio::test]
async fn incomplete_game_info_leaves_gaps_for_other_requests() {
    let incomplete = json!({"UserTotalPlaytime": 0, "NumAchievements": true, "Achievements": []});
    for payload in [json!({}), incomplete] {
        let api = Api::json(&payload).await;
        assert_eq!(
            Ok(GameInfo::default()),
            api.client.game_info(&user(), 123).await
        );
    }
}

#[tokio::test]
async fn incomplete_games_and_progress_are_rejected() {
    for payload in [
        json!({}),
        json!({"GameTitle": 123, "ConsoleID": 7, "ConsoleName": "NES", "ImageIcon": null}),
        json!({"GameTitle": "Game", "ConsoleID": 7, "ConsoleName": "NES"}),
        json!({"123": []}),
        json!({"123": {"NumPossibleAchievements": -1, "NumAchieved": 0, "NumAchievedHardcore": 0}}),
        json!({"456": {"NumPossibleAchievements": 1, "NumAchieved": 0, "NumAchievedHardcore": 0}}),
    ] {
        let api = Api::json(&payload).await;
        let unexpected = Some(RaError::UnexpectedResponse);
        assert_eq!(unexpected, api.client.game(&user(), 123).await.err());
        assert_eq!(
            unexpected,
            api.client.user_progress(&user(), 123).await.err()
        );
    }
}

#[tokio::test]
async fn http_errors_are_reported_without_a_second_request() {
    for (status, expected) in [
        (401, RaError::InvalidKey),
        (403, RaError::Status(403)),
        (404, RaError::Status(404)),
        (429, RaError::Status(429)),
        (500, RaError::Status(500)),
        (503, RaError::Status(503)),
    ] {
        let api = Api::answering(ResponseTemplate::new(status)).await;
        assert_eq!([Some(expected); 10], all_failures(&api.client).await);
        assert_eq!(10, api.requests().await.len());
    }
}

#[tokio::test]
async fn a_slow_answer_times_out() {
    let api = Api::answering(ResponseTemplate::new(200).set_delay(TIMEOUT * 4)).await;
    assert_eq!(
        [Some(RaError::Timeout); 10],
        all_failures(&api.client).await
    );
}

#[tokio::test]
async fn an_unreachable_server_is_a_network_error() {
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let client = client(&format!("http://127.0.0.1:{port}"), REFUSAL_TIMEOUT);
    assert_eq!([Some(RaError::Network); 10], all_failures(&client).await);
}

#[tokio::test]
async fn invalid_json_is_an_unexpected_response() {
    let body = ResponseTemplate::new(200).set_body_string("<html>secret-key</html>");
    let api = Api::answering(body).await;
    assert_eq!(
        [Some(RaError::UnexpectedResponse); 10],
        all_failures(&api.client).await
    );
}

#[tokio::test]
async fn redirects_never_take_the_key_to_another_server() {
    let other = MockServer::start().await;
    let api = MockServer::start().await;
    Mock::given(path("/v2/users/user"))
        .respond_with(
            ResponseTemplate::new(302).insert_header("Location", format!("{}/x", other.uri())),
        )
        .mount(&api)
        .await;
    assert_eq!(
        Err(RaError::Status(302)),
        client(&api.uri(), TIMEOUT).user_activity(&user()).await
    );
    assert!(other.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn redirects_on_the_same_server_are_followed() {
    let api = MockServer::start().await;
    Mock::given(path("/v2/users/user"))
        .respond_with(ResponseTemplate::new(302).insert_header("Location", "/moved"))
        .mount(&api)
        .await;
    Mock::given(path("/moved"))
        .respond_with(ResponseTemplate::new(200).set_body_json(activity()))
        .mount(&api)
        .await;
    assert!(
        client(&api.uri(), TIMEOUT)
            .user_activity(&user())
            .await
            .is_ok()
    );
}

#[test]
fn errors_read_like_in_1_5_and_never_name_the_key() {
    for (error, text) in [
        (RaError::Timeout, "API error: request timed out"),
        (RaError::Network, "API error: network unavailable"),
        (RaError::InvalidKey, "Invalid Web API Key"),
        (RaError::Status(503), "API error: HTTP 503"),
        (
            RaError::UnexpectedResponse,
            "API error: unexpected response",
        ),
        (RaError::Failed, "API error: request failed"),
    ] {
        assert_eq!(text, error.to_string());
    }
    assert!(!format!("{:?}", user()).contains("secret-key"));
}

#[tokio::test]
async fn both_scores_come_from_the_profile() {
    let api = Api::json(&json!({"TotalPoints": 12480, "TotalSoftcorePoints": "1935"})).await;
    assert_eq!(
        Ok(Points {
            hardcore: 12480,
            softcore: 1935
        }),
        api.client.points(&user()).await
    );

    let api = Api::json(&json!({"TotalPoints": 12480})).await;
    assert_eq!(
        Err(RaError::UnexpectedResponse),
        api.client.points(&user()).await
    );
}

#[tokio::test]
async fn leaderboards_are_requested_all_at_once() {
    let results = json!([
        {"ID": 1, "RankAsc": true, "Description": "Be fast", "Format": "MILLISECS"},
        {"ID": 2, "RankAsc": false, "Description": "Keep time left", "Format": "TIMESECS"},
        {"ID": 3, "RankAsc": true, "Description": null, "Format": "VALUE"},
        {"RankAsc": true, "Description": "Nameless", "Format": "TIME"},
    ]);
    let api = Api::json(&json!({"Count": 4, "Total": 4, "Results": results})).await;
    let leaderboard = |description: &str, is_race| Leaderboard {
        description: description.to_owned(),
        is_race,
        rank: None,
    };
    assert_eq!(
        Ok(BTreeMap::from([
            (1, leaderboard("Be fast", true)),
            (2, leaderboard("Keep time left", false)),
            (3, leaderboard("", false)),
        ])),
        api.client.leaderboards(&user(), 14402).await
    );
    let (path, parameters, _) = api.only_request().await;
    assert_eq!("/API/API_GetGameLeaderboards.php", path);
    assert_eq!(
        query(&[
            ("z", "user"),
            ("y", "secret-key"),
            ("i", "14402"),
            ("c", "500")
        ]),
        parameters
    );
}

#[tokio::test]
async fn standings_skip_entries_without_a_rank() {
    let entry = |id: u32, rank: Value| {
        json!({"ID": id, "RankAsc": true, "UserEntry": {
            "User": "user", "Score": 12620, "FormattedScore": "2:06.20", "Rank": rank,
        }})
    };
    let results = [
        entry(19062, json!(2)),
        entry(19063, json!(0)),
        entry(19064, Value::Null),
    ];
    let api = Api::json(&json!({"Count": 3, "Total": 3, "Results": results})).await;
    let standing = Standing {
        score: 12620,
        rank: 2,
        lower_is_better: true,
    };
    assert_eq!(
        Ok(BTreeMap::from([(19062, standing)])),
        api.client.standings(&user(), 14402).await
    );
    let (path, parameters, _) = api.only_request().await;
    assert_eq!("/API/API_GetUserGameLeaderboards.php", path);
    assert_eq!(
        query(&[
            ("u", "user"),
            ("y", "secret-key"),
            ("i", "14402"),
            ("c", "500")
        ]),
        parameters
    );
}

#[tokio::test]
async fn the_size_of_a_leaderboard_needs_only_one_entry() {
    let api = Api::json(&json!({"Count": 1, "Total": 1287, "Results": []})).await;
    assert_eq!(
        Ok(1287),
        api.client.leaderboard_entries(&user(), 104370).await
    );
    let (path, parameters, _) = api.only_request().await;
    assert_eq!("/API/API_GetLeaderboardEntries.php", path);
    assert_eq!(
        query(&[
            ("z", "user"),
            ("y", "secret-key"),
            ("i", "104370"),
            ("c", "1")
        ]),
        parameters
    );
}
