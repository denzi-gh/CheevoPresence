use std::collections::BTreeMap;

use cheevo_core::achievements::{AchievementDetails, Rarity, Unlock};
use cheevo_core::popup::{Board, Points};

const POINTS: Points = Points {
    hardcore: 1000,
    softcore: 200,
};

fn achievement(unlock: Unlock, points: u32) -> AchievementDetails {
    AchievementDetails {
        unlock,
        title: "From the set".to_owned(),
        description: "Do it".to_owned(),
        points,
        badge: Some("00136".to_owned()),
        awarded: 50,
        players: 1000,
    }
}

fn board(unlocks: &[Unlock]) -> Board {
    let achievements: BTreeMap<_, _> = (1..)
        .zip(unlocks)
        .map(|(id, unlock)| (id, achievement(*unlock, 25)))
        .collect();
    Board::new(achievements, Some(POINTS))
}

#[test]
fn an_unlock_shows_the_state_before_it() {
    let mut board = board(&[Unlock::Hardcore, Unlock::Locked, Unlock::Locked]);

    let popup = board.unlock(2, "From the log", true);

    assert_eq!(popup.title, "From the set");
    assert_eq!(
        popup.badge.as_deref(),
        Some("https://media.retroachievements.org/Badge/00136.png")
    );
    assert_eq!(popup.rarity, Rarity::Rare);
    assert_eq!(popup.percent, Some(5.0));
    assert_eq!((popup.score, popup.points), (Some(1000), 25));
    assert_eq!((popup.earned, popup.total, popup.fresh), (1, 3, true));
    assert!(popup.set.is_empty());
}

#[test]
fn the_last_unlock_brings_the_whole_set() {
    let mut board = board(&[Unlock::Hardcore, Unlock::Locked, Unlock::Locked]);

    assert!(board.unlock(2, "", true).set.is_empty());
    let last = board.unlock(3, "", true);

    assert_eq!(last.score, Some(1025));
    assert_eq!(last.set.len(), 3);
}

#[test]
fn repeating_an_unlock_changes_nothing() {
    let mut board = board(&[Unlock::Hardcore]);
    let popup = board.unlock(1, "", true);
    assert_eq!((popup.fresh, popup.score), (false, None));
    assert!(popup.set.is_empty());
    assert!(!board.unlock(1, "", false).fresh);
}

#[test]
fn points_move_from_softcore_to_hardcore() {
    let mut board = board(&[Unlock::Softcore, Unlock::Locked, Unlock::Locked]);
    let popup = board.unlock(1, "", true);
    assert_eq!((popup.score, popup.earned), (Some(1000), 0));
    assert_eq!(board.unlock(2, "", false).score, Some(175));
    assert_eq!(board.unlock(3, "", true).score, Some(1025));
}

#[test]
fn the_score_from_the_log_corrects_ours_upwards_only() {
    let mut board = board(&[Unlock::Locked, Unlock::Locked, Unlock::Locked]);
    board.confirm_score(true, 1500);
    assert_eq!(board.unlock(1, "", true).score, Some(1500));
    board.confirm_score(true, 1510);
    assert_eq!(board.unlock(2, "", true).score, Some(1525));
}

#[test]
fn an_unknown_achievement_shows_its_title_from_the_log() {
    let popup = Board::default().unlock(9, "Subset Hero", true);
    assert_eq!(popup.title, "Subset Hero");
    assert_eq!((popup.total, popup.score, popup.badge), (0, None, None));
}
