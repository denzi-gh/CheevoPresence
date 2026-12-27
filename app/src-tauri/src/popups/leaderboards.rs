use std::collections::BTreeMap;
use std::time::Duration;

use cheevo_core::leaderboards::{Leaderboard, Standing};
use cheevo_core::log::Area;
use cheevo_core::log::tracing::Level;
use cheevo_core::log_event;
use cheevo_core::popup::Rank;
use cheevo_core::ra::{Credentials, RaClient, RaError};
use tokio::time::{sleep, timeout};

const LOOK_AFTER_SECONDS: [u64; 4] = [1, 1, 2, 2];
const PATIENCE: Duration = Duration::from_secs(10);

pub type Leaderboards = BTreeMap<u32, Leaderboard>;

pub async fn load(api: &RaClient, user: &Credentials, game_id: u32) -> Leaderboards {
    let (leaderboards, standings) = tokio::join!(
        api.leaderboards(user, game_id),
        api.standings(user, game_id),
    );
    let mut leaderboards = or_empty(leaderboards);
    for (id, standing) in or_empty(standings) {
        leaderboards.entry(id).or_default().rank = Some(standing.rank);
    }
    leaderboards
}

pub async fn rank_after(
    api: &RaClient,
    user: &Credentials,
    game_id: u32,
    leaderboard: u32,
    score: i64,
    before: Option<u32>,
) -> Option<Rank> {
    let look = || async {
        let standings = api.standings(user, game_id).await.ok()?;
        standings.get(&leaderboard).copied()
    };
    let rank = async {
        let now = counted(score, look).await?.rank;
        let entries = api.leaderboard_entries(user, leaderboard).await.ok()?;
        Some(Rank {
            before,
            now,
            entries: entries.max(now),
        })
    };
    timeout(PATIENCE, rank).await.ok().flatten()
}

async fn counted<Look>(score: i64, look: impl Fn() -> Look) -> Option<Standing>
where
    Look: Future<Output = Option<Standing>>,
{
    for seconds in LOOK_AFTER_SECONDS {
        sleep(Duration::from_secs(seconds)).await;
        let standing = look().await.filter(|standing| standing.counts(score));
        if standing.is_some() {
            return standing;
        }
    }
    None
}

fn or_empty<T: Default>(answer: Result<T, RaError>) -> T {
    answer.unwrap_or_else(|error| {
        log_event!(
            Level::WARN,
            Area::Popup,
            "leaderboards_not_loaded",
            detail = error.to_string(),
        );
        T::default()
    })
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use tokio::time::Instant;

    use super::{Standing, counted};

    async fn seconds_until_counted(score: i64, scores: &[Option<i64>]) -> (Option<i64>, u64) {
        let looks = Cell::new(0);
        let start = Instant::now();
        let found = counted(score, || async {
            let look = looks.replace(looks.get() + 1).min(scores.len() - 1);
            scores[look].map(|score| Standing {
                score,
                rank: 1,
                lower_is_better: true,
            })
        })
        .await;
        (found.map(|found| found.score), start.elapsed().as_secs())
    }

    #[tokio::test(start_paused = true)]
    async fn a_new_best_waits_until_the_site_has_counted_it() {
        let scores = [Some(900), None, Some(800)];
        assert_eq!((Some(800), 4), seconds_until_counted(800, &scores).await);
    }

    #[tokio::test(start_paused = true)]
    async fn a_worse_attempt_keeps_the_best_one_at_once() {
        assert_eq!(
            (Some(700), 1),
            seconds_until_counted(800, &[Some(700)]).await
        );
    }

    #[tokio::test(start_paused = true)]
    async fn an_attempt_that_never_counts_has_no_rank() {
        assert_eq!((None, 6), seconds_until_counted(800, &[None]).await);
        assert_eq!((None, 6), seconds_until_counted(800, &[Some(900)]).await);
    }
}
