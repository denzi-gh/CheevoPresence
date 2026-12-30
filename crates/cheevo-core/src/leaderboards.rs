#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Leaderboard {
    pub description: String,
    pub is_race: bool,
    pub rank: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Standing {
    pub score: i64,
    pub rank: u32,
    pub lower_is_better: bool,
}

impl Standing {
    pub fn counts(&self, score: i64) -> bool {
        if self.lower_is_better {
            self.score <= score
        } else {
            self.score >= score
        }
    }
}
