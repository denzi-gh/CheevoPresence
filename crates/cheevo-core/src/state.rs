use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use time::OffsetDateTime;
use time::serde::rfc3339;

use crate::achievements::{Achievement, PlayMode};
use crate::roles::Role;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastGame {
    pub id: u32,
    pub title: String,
    pub console_name: String,
    pub image_icon: Option<String>,
    pub achievements: Vec<Achievement>,
    pub mode: Option<PlayMode>,
    pub playtime_seconds: Option<u32>,
    #[serde(with = "rfc3339")]
    pub seen_at: OffsetDateTime,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppState {
    #[serde(deserialize_with = "valid_or_default")]
    pub last_game: Option<LastGame>,
    #[serde(
        serialize_with = "rfc3339::option::serialize",
        deserialize_with = "valid_timestamp"
    )]
    pub last_update_check: Option<OffsetDateTime>,
    #[serde(deserialize_with = "valid_or_default")]
    pub notified_version: Option<String>,
    #[serde(deserialize_with = "valid_or_default")]
    pub role: Option<Role>,
}

fn valid_or_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: for<'a> Deserialize<'a> + Default,
{
    let raw = Value::deserialize(deserializer)?;
    Ok(T::deserialize(raw).unwrap_or_default())
}

fn valid_timestamp<'de, D>(deserializer: D) -> Result<Option<OffsetDateTime>, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = Value::deserialize(deserializer)?;
    Ok(rfc3339::option::deserialize(raw).unwrap_or_default())
}
