use std::collections::BTreeMap;

use serde::Serialize;

use crate::achievements::{AchievementDetails, Unlock};
use crate::presence::badge_url;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Points {
    pub hardcore: u32,
    pub softcore: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Popup {
    Unlocked(Unlocked),
    Progress {
        id: u32,
        task: String,
        badge: Option<String>,
        before: u32,
        now: u32,
        target: u32,
    },
    Challenge {
        id: u32,
        badge: Option<String>,
        state: ChallengeState,
    },
    ChallengeFailed {
        title: String,
        text: String,
        badge: Option<String>,
    },
    LeaderboardStarted {
        id: u32,
        title: String,
        text: String,
    },
    LeaderboardFailed {
        id: u32,
        title: String,
    },
    LeaderboardSubmitted {
        id: u32,
        title: String,
        score: String,
        rank: Option<Rank>,
    },
    Tracker {
        id: u32,
        display: Option<String>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ChallengeState {
    Active,
    Earned,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Rank {
    pub before: Option<u32>,
    pub now: u32,
    pub entries: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Unlocked {
    pub title: String,
    pub text: String,
    pub hardcore: bool,
    pub badge: Option<String>,
    pub points: u32,
    pub score: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Board {
    achievements: BTreeMap<u32, AchievementDetails>,
    points: Option<Points>,
}

impl Board {
    pub fn new(achievements: BTreeMap<u32, AchievementDetails>, points: Option<Points>) -> Self {
        Self {
            achievements,
            points,
        }
    }

    pub fn badges(&self) -> Vec<Option<String>> {
        self.achievements
            .values()
            .map(|achievement| achievement.badge.as_deref().map(picture))
            .collect()
    }

    pub fn unlock(&mut self, id: u32, title: &str, hardcore: bool) -> Unlocked {
        let score = self.score(hardcore);
        let Some(achievement) = self.achievements.get_mut(&id) else {
            return Unlocked {
                title: title.to_owned(),
                text: String::new(),
                hardcore,
                badge: None,
                points: 0,
                score: None,
            };
        };
        let before = achievement.unlock;
        let fresh = !counts(before, hardcore);
        let points = achievement.points;
        if fresh {
            achievement.unlock = if hardcore {
                Unlock::Hardcore
            } else {
                Unlock::Softcore
            };
        }
        let popup = Unlocked {
            title: achievement.title.clone(),
            text: achievement.description.clone(),
            hardcore,
            badge: achievement.badge.as_deref().map(picture),
            points,
            score: score.filter(|_| fresh && points > 0),
        };
        if let Some(total) = self.points.as_mut().filter(|_| fresh) {
            if hardcore {
                total.hardcore += points;
            } else {
                total.softcore += points;
            }
            if hardcore && before == Unlock::Softcore {
                total.softcore = total.softcore.saturating_sub(points);
            }
        }
        popup
    }

    pub fn confirm_score(&mut self, hardcore: bool, total: u32) {
        if let Some(points) = &mut self.points {
            let points = if hardcore {
                &mut points.hardcore
            } else {
                &mut points.softcore
            };
            *points = total.max(*points);
        }
    }

    fn score(&self, hardcore: bool) -> Option<u32> {
        self.points.map(|points| {
            if hardcore {
                points.hardcore
            } else {
                points.softcore
            }
        })
    }
}

fn picture(badge: &str) -> String {
    format!("{}.png", badge_url(badge))
}

fn counts(unlock: Unlock, hardcore: bool) -> bool {
    match unlock {
        Unlock::Locked => false,
        Unlock::Softcore => !hardcore,
        Unlock::Hardcore => true,
    }
}
