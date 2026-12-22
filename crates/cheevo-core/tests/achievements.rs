use cheevo_core::achievements::{AchievementDetails, Rarity, Unlock};

fn details(awarded: u32, players: u32) -> AchievementDetails {
    AchievementDetails {
        unlock: Unlock::Locked,
        title: "Title".to_owned(),
        description: String::new(),
        points: 5,
        badge: None,
        awarded,
        players,
    }
}

#[test]
fn rarity_follows_the_share_of_players() {
    for (awarded, expected) in [
        (500, Rarity::Common),
        (101, Rarity::Common),
        (100, Rarity::Rare),
        (21, Rarity::Rare),
        (20, Rarity::VeryRare),
        (0, Rarity::VeryRare),
    ] {
        assert_eq!(details(awarded, 1000).rarity(), expected, "{awarded}");
    }
}

#[test]
fn small_or_unknown_audiences_are_never_rare() {
    assert_eq!(details(0, 19).rarity(), Rarity::Common);
    assert_eq!(details(0, 0).rarity(), Rarity::Common);
    assert_eq!(details(0, 0).percent(), None);
    assert_eq!(details(12, 10).percent(), Some(100.0));
}
