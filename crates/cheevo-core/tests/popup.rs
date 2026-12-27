use std::collections::BTreeMap;

use cheevo_core::achievements::{AchievementDetails, Unlock};
use cheevo_core::popup::{Board, Points, Popup};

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
fn an_unlock_shows_the_score_before_it() {
    let mut board = board(&[Unlock::Hardcore, Unlock::Locked, Unlock::Locked]);

    let popup = board.unlock(2, "From the log", true);

    assert_eq!(popup.title, "From the set");
    assert_eq!(
        popup.badge.as_deref(),
        Some("https://media.retroachievements.org/Badge/00136.png")
    );
    assert_eq!((popup.score, popup.points), (Some(1000), 25));
    assert_eq!(board.unlock(3, "", true).score, Some(1025));
}

#[test]
fn repeating_an_unlock_adds_no_points() {
    let mut board = board(&[Unlock::Hardcore, Unlock::Locked]);
    assert_eq!(board.unlock(1, "", true).score, None);
    assert_eq!(board.unlock(1, "", false).score, None);
    assert_eq!(board.unlock(2, "", true).score, Some(1000));
}

#[test]
fn points_move_from_softcore_to_hardcore() {
    let mut board = board(&[Unlock::Softcore, Unlock::Locked, Unlock::Locked]);
    assert_eq!(board.unlock(1, "", true).score, Some(1000));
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
    assert_eq!((popup.points, popup.score, popup.badge), (0, None, None));
}

#[test]
fn an_achievement_without_points_shows_no_score() {
    let achievements = BTreeMap::from([(1, achievement(Unlock::Locked, 0))]);
    let mut board = Board::new(achievements, Some(POINTS));
    assert_eq!(board.unlock(1, "", true).score, None);
}

#[test]
fn a_popup_tells_the_overlay_its_kind() {
    let unlocked = Popup::Unlocked(Board::default().unlock(9, "Subset Hero", true));
    let sent = serde_json::to_value(unlocked).unwrap();
    assert_eq!(sent["kind"], "unlocked");
    assert_eq!(sent["title"], "Subset Hero");

    let hidden = Popup::Tracker {
        id: 3,
        display: None,
    };
    assert_eq!(
        serde_json::to_value(hidden).unwrap(),
        serde_json::json!({ "kind": "tracker", "id": 3, "display": null })
    );
}
