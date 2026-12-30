use std::collections::BTreeMap;

use serde_json::{Map, Value};
use time::format_description::well_known::Rfc3339;
use time::{OffsetDateTime, UtcOffset};

use super::RaError;
use crate::achievements::{Achievement, AchievementDetails, PlayMode, Progress, Unlock};
use crate::config::to_int;
use crate::leaderboards::{Leaderboard, Standing};

type Fields = Map<String, Value>;
type Parsed<T> = Result<T, RaError>;

const INVALID: RaError = RaError::UnexpectedResponse;
const TIMES: [&str; 5] = ["TIME", "MILLISECS", "TIMESECS", "SECS_AS_MINS", "MINUTES"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserActivity {
    pub game: Option<(u32, String)>,
    pub rich_presence: String,
    pub updated_at: Option<OffsetDateTime>,
    pub visible_role: Option<String>,
    pub displayable_roles: Option<Vec<String>>,
}

impl UserActivity {
    pub(super) fn parse(document: &Fields) -> Parsed<Self> {
        let user = resource(data(document)?, "users")?;
        let attributes = object(user.get("attributes"))?;
        let roles = match attributes.get("displayableRoles") {
            None | Some(Value::Null) => None,
            Some(roles) => Some(
                roles
                    .as_array()
                    .ok_or(INVALID)?
                    .iter()
                    .map(|role| role.as_str().map(str::to_owned).ok_or(INVALID))
                    .collect::<Parsed<_>>()?,
            ),
        };
        Ok(Self {
            game: last_game(document, user)?,
            rich_presence: text(attributes.get("richPresence").ok_or(INVALID)?)?
                .unwrap_or_default(),
            updated_at: timestamp(attributes.get("richPresenceUpdatedAt"))?,
            visible_role: text(attributes.get("visibleRole").unwrap_or(&Value::Null))?,
            displayable_roles: roles,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerGame {
    pub game_id: u32,
    pub last_unlock: Option<OffsetDateTime>,
    pub last_hardcore_unlock: Option<OffsetDateTime>,
}

impl PlayerGame {
    pub(super) fn parse_all(document: &Fields) -> Parsed<Vec<Self>> {
        data(document)?
            .as_array()
            .ok_or(INVALID)?
            .iter()
            .map(|item| {
                let item = resource(item, "player-games")?;
                let attributes = object(item.get("attributes"))?;
                let relationships = object(item.get("relationships"))?;
                let game = object(relationships.get("game"))?;
                Ok(Self {
                    game_id: game_id(game.get("data").ok_or(INVALID)?)?,
                    last_unlock: timestamp(attributes.get("lastUnlockAt"))?,
                    last_hardcore_unlock: timestamp(attributes.get("lastUnlockHardcoreAt"))?,
                })
            })
            .collect()
    }
}

pub fn latest_mode(games: &[PlayerGame]) -> Option<PlayMode> {
    let softcore = games.iter().filter_map(|game| game.last_unlock).max();
    let hardcore = games
        .iter()
        .filter_map(|game| game.last_hardcore_unlock)
        .max();
    match (hardcore, softcore) {
        (None, None) => None,
        _ if hardcore >= softcore => Some(PlayMode::Hardcore),
        _ => Some(PlayMode::Softcore),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameMetadata {
    pub title: String,
    pub console_id: u32,
    pub console_name: String,
    pub image_icon: Option<String>,
}

impl GameMetadata {
    pub(super) fn parse(game: &Fields) -> Option<Self> {
        let title = game.get("GameTitle").or_else(|| game.get("Title"))?;
        Some(Self {
            title: title.as_str()?.to_owned(),
            console_id: count(game.get("ConsoleID"))?,
            console_name: game.get("ConsoleName")?.as_str()?.to_owned(),
            image_icon: match game.get("ImageIcon")? {
                Value::Null => None,
                icon => Some(icon.as_str()?.to_owned()).filter(|icon| !icon.is_empty()),
            },
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GameInfo {
    pub metadata: Option<GameMetadata>,
    pub progress: Option<Progress>,
    pub playtime_seconds: Option<u32>,
    pub achievements: Vec<Achievement>,
    pub details: BTreeMap<u32, AchievementDetails>,
}

impl GameInfo {
    pub(super) fn parse(info: &Fields) -> Self {
        Self {
            metadata: GameMetadata::parse(info),
            progress: progress(
                info,
                [
                    "NumAchievements",
                    "NumAwardedToUser",
                    "NumAwardedToUserHardcore",
                ],
            ),
            playtime_seconds: count(info.get("UserTotalPlaytime")).filter(|seconds| *seconds > 0),
            achievements: achievements(info),
            details: details(info),
        }
    }
}

pub(super) fn progress_from_user_progress(games: &Fields, game_id: u32) -> Option<Progress> {
    progress(
        games.get(&game_id.to_string())?.as_object()?,
        [
            "NumPossibleAchievements",
            "NumAchieved",
            "NumAchievedHardcore",
        ],
    )
}

pub(super) fn leaderboards(leaderboards: &Fields) -> Parsed<BTreeMap<u32, Leaderboard>> {
    let read = |leaderboard: &Value| {
        let text = |key: &str| leaderboard.get(key).and_then(Value::as_str);
        let lower_is_better = leaderboard.get("RankAsc").and_then(Value::as_bool);
        let is_time = text("Format").is_some_and(|format| TIMES.contains(&format));
        let read = Leaderboard {
            description: text("Description").unwrap_or_default().to_owned(),
            is_race: is_time && lower_is_better == Some(true),
            rank: None,
        };
        Some((count(leaderboard.get("ID"))?, read))
    };
    Ok(results(leaderboards)?.iter().filter_map(read).collect())
}

pub(super) fn standings(leaderboards: &Fields) -> Parsed<BTreeMap<u32, Standing>> {
    let standing = |leaderboard: &Value| {
        let entry = leaderboard.get("UserEntry")?;
        let standing = Standing {
            score: to_int(entry.get("Score")?)?,
            rank: count(entry.get("Rank")).filter(|rank| *rank > 0)?,
            lower_is_better: leaderboard.get("RankAsc")?.as_bool()?,
        };
        Some((count(leaderboard.get("ID"))?, standing))
    };
    Ok(results(leaderboards)?.iter().filter_map(standing).collect())
}

pub(super) fn entries(leaderboard: &Fields) -> Parsed<u32> {
    count(leaderboard.get("Total")).ok_or(INVALID)
}

fn results(leaderboards: &Fields) -> Parsed<&Vec<Value>> {
    leaderboards
        .get("Results")
        .and_then(Value::as_array)
        .ok_or(INVALID)
}

fn progress(fields: &Fields, [total, earned, earned_hardcore]: [&str; 3]) -> Option<Progress> {
    Some(Progress {
        total: count(fields.get(total))?,
        earned: count(fields.get(earned))?,
        earned_hardcore: count(fields.get(earned_hardcore))?,
    })
}

fn achievements(info: &Fields) -> Vec<Achievement> {
    let Some(items) = info.get("Achievements").and_then(Value::as_object) else {
        return Vec::new();
    };
    let ordered: BTreeMap<(u32, u32), Achievement> = items
        .iter()
        .filter_map(|(id, achievement)| {
            let achievement = achievement.as_object()?;
            let unlock = unlock(achievement);
            let order = count(achievement.get("DisplayOrder")).unwrap_or(0);
            let badge = badge_name(achievement.get("BadgeName"));
            Some(((order, id.parse().ok()?), Achievement { unlock, badge }))
        })
        .collect();
    ordered.into_values().collect()
}

fn unlock(achievement: &Fields) -> Unlock {
    let earned = |key: &str| {
        achievement
            .get(key)
            .and_then(Value::as_str)
            .is_some_and(|date| !date.is_empty())
    };
    if earned("DateEarnedHardcore") {
        Unlock::Hardcore
    } else if earned("DateEarned") {
        Unlock::Softcore
    } else {
        Unlock::Locked
    }
}

fn details(info: &Fields) -> BTreeMap<u32, AchievementDetails> {
    let Some(items) = info.get("Achievements").and_then(Value::as_object) else {
        return BTreeMap::new();
    };
    items
        .iter()
        .filter_map(|(id, achievement)| {
            let achievement = achievement.as_object()?;
            let details = AchievementDetails {
                unlock: unlock(achievement),
                title: achievement.get("Title")?.as_str()?.to_owned(),
                description: achievement
                    .get("Description")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                points: count(achievement.get("Points")).unwrap_or(0),
                badge: badge_name(achievement.get("BadgeName")),
            };
            Some((id.parse().ok()?, details))
        })
        .collect()
}

fn badge_name(value: Option<&Value>) -> Option<String> {
    let name = value?.as_str()?;
    let valid = !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_alphanumeric());
    valid.then(|| name.to_owned())
}

fn count(value: Option<&Value>) -> Option<u32> {
    match value? {
        Value::Number(number) => u32::try_from(number.as_u64()?).ok(),
        Value::String(text) => text.trim().parse().ok(),
        _ => None,
    }
}

fn data(document: &Fields) -> Parsed<&Value> {
    if document.contains_key("errors") {
        return Err(INVALID);
    }
    document.get("data").ok_or(INVALID)
}

fn object(value: Option<&Value>) -> Parsed<&Fields> {
    value.and_then(Value::as_object).ok_or(INVALID)
}

fn resource<'a>(value: &'a Value, kind: &str) -> Parsed<&'a Fields> {
    let fields = object(Some(value))?;
    let has_id = fields
        .get("id")
        .and_then(Value::as_str)
        .is_some_and(|id| !id.is_empty());
    if has_id && fields.get("type").and_then(Value::as_str) == Some(kind) {
        Ok(fields)
    } else {
        Err(INVALID)
    }
}

fn game_id(value: &Value) -> Parsed<u32> {
    resource(value, "games")?["id"]
        .as_str()
        .filter(|id| id.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|id| id.parse().ok())
        .filter(|id| *id > 0)
        .ok_or(INVALID)
}

fn text(value: &Value) -> Parsed<Option<String>> {
    match value {
        Value::Null => Ok(None),
        Value::String(text) => Ok(Some(text.clone())),
        _ => Err(INVALID),
    }
}

fn timestamp(value: Option<&Value>) -> Parsed<Option<OffsetDateTime>> {
    let Some(text) = text(value.ok_or(INVALID)?)? else {
        return Ok(None);
    };
    OffsetDateTime::parse(&text, &Rfc3339)
        .map(|time| Some(time.to_offset(UtcOffset::UTC)))
        .map_err(|_| INVALID)
}

fn last_game(document: &Fields, user: &Fields) -> Parsed<Option<(u32, String)>> {
    let included = match document.get("included") {
        None => None,
        Some(included) => Some(included.as_array().ok_or(INVALID)?),
    };
    let mut games = BTreeMap::new();
    for item in included.into_iter().flatten() {
        let fields = object(Some(item))?;
        if fields.get("type").and_then(Value::as_str) == Some("games")
            && games.insert(game_id(item)?, fields).is_some()
        {
            return Err(INVALID);
        }
    }

    let relationships = match user.get("relationships") {
        None => None,
        relationships => object(relationships)?.get("lastGame"),
    };
    let id = match relationships {
        Some(last_game) => match object(Some(last_game))?.get("data").ok_or(INVALID)? {
            Value::Null if games.is_empty() => return Ok(None),
            Value::Null => return Err(INVALID),
            reference => game_id(reference)?,
        },
        None => match (included, games.keys().next()) {
            (Some(included), None) if included.is_empty() => return Ok(None),
            (Some(_), Some(id)) if games.len() == 1 => *id,
            _ => return Err(INVALID),
        },
    };
    let game = games.get(&id).ok_or(INVALID)?;
    let title = object(game.get("attributes"))?
        .get("title")
        .and_then(Value::as_str)
        .ok_or(INVALID)?;
    Ok(Some((id, title.to_owned())))
}
