use cheevo_core::leaderboards::Standing;

fn standing(lower_is_better: bool) -> Standing {
    Standing {
        score: 100,
        rank: 1,
        lower_is_better,
    }
}

#[test]
fn a_standing_counts_every_attempt_that_is_not_better() {
    let time = standing(true);
    assert_eq!(
        [99, 100, 101].map(|score| time.counts(score)),
        [false, true, true]
    );
    let points = standing(false);
    assert_eq!(
        [99, 100, 101].map(|score| points.counts(score)),
        [true, true, false]
    );
}
