use std::collections::BTreeMap;

use serde::Serialize;

use crate::achievements::{AchievementDetails, Rarity, Unlock};
use crate::presence::badge_url;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Points {
    pub hardcore: u32,
    pub softcore: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Popup {
    pub title: String,
    pub text: String,
    pub hardcore: bool,
    pub rarity: Rarity,
    pub percent: Option<f64>,
    pub badge: Option<String>,
    pub points: u32,
    pub score: Option<u32>,
    pub earned: u32,
    pub total: u32,
    pub fresh: bool,
    pub set: Vec<Option<String>>,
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

    pub fn unlock(&mut self, id: u32, title: &str, hardcore: bool) -> Popup {
        let earned = self.earned(hardcore);
        let score = self.score(hardcore);
        let Some(achievement) = self.achievements.get_mut(&id) else {
            return Popup {
                title: title.to_owned(),
                text: String::new(),
                hardcore,
                rarity: Rarity::Common,
                percent: None,
                badge: None,
                points: 0,
                score: None,
                earned: 0,
                total: 0,
                fresh: false,
                set: Vec::new(),
            };
        };
        let before = achievement.unlock;
        let fresh = !counts(before, hardcore);
        let popup = Popup {
            title: achievement.title.clone(),
            text: achievement.description.clone(),
            hardcore,
            rarity: achievement.rarity(),
            percent: achievement.percent(),
            badge: achievement.badge.as_deref().map(picture),
            points: achievement.points,
            score: score.filter(|_| fresh),
            earned,
            total: 0,
            fresh,
            set: Vec::new(),
        };
        if fresh {
            achievement.unlock = if hardcore {
                Unlock::Hardcore
            } else {
                Unlock::Softcore
            };
            if let Some(points) = &mut self.points {
                if hardcore {
                    points.hardcore += popup.points;
                } else {
                    points.softcore += popup.points;
                }
                if hardcore && before == Unlock::Softcore {
                    points.softcore = points.softcore.saturating_sub(popup.points);
                }
            }
        }
        let total = u32::try_from(self.achievements.len()).unwrap_or(u32::MAX);
        let complete = fresh && self.earned(hardcore) == total;
        Popup {
            total,
            set: if complete { self.badges() } else { Vec::new() },
            ..popup
        }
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

    fn earned(&self, hardcore: bool) -> u32 {
        let earned = self
            .achievements
            .values()
            .filter(|achievement| counts(achievement.unlock, hardcore))
            .count();
        u32::try_from(earned).unwrap_or(u32::MAX)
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
