use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlayMode {
    Hardcore,
    Softcore,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Unlock {
    Locked,
    Softcore,
    Hardcore,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Achievement {
    pub unlock: Unlock,
    pub badge: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    pub total: u32,
    pub earned: u32,
    pub earned_hardcore: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Rarity {
    Common,
    Rare,
    VeryRare,
}

const MIN_PLAYERS_FOR_RARITY: u32 = 20;
const RARE_PERCENT: f64 = 10.0;
const VERY_RARE_PERCENT: f64 = 2.0;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AchievementDetails {
    pub unlock: Unlock,
    pub title: String,
    pub description: String,
    pub points: u32,
    pub badge: Option<String>,
    pub awarded: u32,
    pub players: u32,
}

impl AchievementDetails {
    pub fn percent(&self) -> Option<f64> {
        (self.players > 0)
            .then(|| (f64::from(self.awarded) * 100.0 / f64::from(self.players)).min(100.0))
    }

    pub fn rarity(&self) -> Rarity {
        match self.percent() {
            Some(percent) if self.players >= MIN_PLAYERS_FOR_RARITY => {
                if percent <= VERY_RARE_PERCENT {
                    Rarity::VeryRare
                } else if percent <= RARE_PERCENT {
                    Rarity::Rare
                } else {
                    Rarity::Common
                }
            }
            _ => Rarity::Common,
        }
    }
}
