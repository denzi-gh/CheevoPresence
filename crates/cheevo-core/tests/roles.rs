use cheevo_core::roles::{ForcedRole, Role, needs_permissions, resolve_dev_mode, resolve_role};

fn slugs(roles: &[&str]) -> Vec<String> {
    roles.iter().map(|&role| role.to_owned()).collect()
}

#[test]
fn special_permissions_map_to_roles() {
    for (permissions, role, label) in [
        (2, Role::JuniorDeveloper, "Junior Developer"),
        (3, Role::Developer, "Developer"),
        (4, Role::Moderator, "Moderator"),
        (5, Role::Admin, "Admin"),
        (6, Role::Admin, "Admin"),
    ] {
        assert_eq!(Some(role), Role::from_permissions(permissions));
        assert_eq!(label, role.label());
    }
    for permissions in [-2, -1, 0, 1, 7] {
        assert_eq!(None, Role::from_permissions(permissions));
    }
}

#[test]
fn visible_roles_map_to_roles() {
    for (slug, role, label) in [
        ("developer", Role::Developer, "Developer"),
        (
            "developer-junior",
            Role::JuniorDeveloper,
            "Junior Developer",
        ),
        ("event-manager", Role::EventManager, "Event Manager"),
        ("artist", Role::Artist, "Artist"),
        ("play-tester", Role::PlayTester, "Play Tester"),
        ("writer", Role::Writer, "Writer"),
        ("moderator", Role::Moderator, "Moderator"),
        ("code-reviewer", Role::CodeReviewer, "Code Reviewer"),
    ] {
        assert_eq!(Some(role), Role::from_visible_role(slug), "{slug}");
        assert_eq!(label, role.label());
    }
}

#[test]
fn visible_roles_accept_underscores_case_and_labels() {
    for (value, role) in [
        ("Code_Reviewer", Role::CodeReviewer),
        ("junior_developer", Role::JuniorDeveloper),
        ("event_manager", Role::EventManager),
        (" Play Tester ", Role::PlayTester),
    ] {
        assert_eq!(Some(role), Role::from_visible_role(value), "{value}");
    }
    for value in ["", "  ", "set-designer", "admin"] {
        assert_eq!(None, Role::from_visible_role(value), "{value}");
    }
}

#[test]
fn the_visible_role_wins_over_permissions() {
    assert_eq!(
        Some(Role::Artist),
        resolve_role(Some(3), Some("artist"), None)
    );
    assert_eq!(
        Some(Role::Developer),
        resolve_role(Some(3), Some("set-designer"), None)
    );
    assert_eq!(Some(Role::Developer), resolve_role(Some(3), None, None));
    assert_eq!(None, resolve_role(None, None, None));
}

#[test]
fn a_forced_role_replaces_the_real_one() {
    for (value, role) in [
        ("3", Some(Role::Developer)),
        ("5", Some(Role::Admin)),
        ("event_manager", Some(Role::EventManager)),
        ("code-reviewer", Some(Role::CodeReviewer)),
        ("1", None),
    ] {
        let forced = ForcedRole::parse(value);
        assert!(forced.is_some(), "{value}");
        assert_eq!(
            role,
            resolve_role(Some(2), Some("artist"), forced),
            "{value}"
        );
    }
}

#[test]
fn unknown_forced_roles_are_ignored() {
    for value in ["", "nope", "99", "0"] {
        assert_eq!(None, ForcedRole::parse(value), "{value}");
    }
}

#[test]
fn only_developer_roles_grant_dev_mode() {
    for roles in [
        &["developer"][..],
        &["developer-junior"],
        &["code-reviewer"],
        &["moderator"],
        &["artist", "developer"],
    ] {
        assert!(
            resolve_dev_mode(Some(1), Some(&slugs(roles)), None),
            "{roles:?}"
        );
    }
    for roles in [
        &["artist"][..],
        &["writer"],
        &["event-manager"],
        &["play-tester"],
        &["artist", "writer"],
        &[],
    ] {
        assert!(
            !resolve_dev_mode(Some(6), Some(&slugs(roles)), None),
            "{roles:?}"
        );
    }
}

#[test]
fn dev_mode_falls_back_to_permissions_without_a_role_list() {
    for (permissions, expected) in [
        (Some(3), true),
        (Some(6), true),
        (Some(7), true),
        (Some(1), false),
        (None, false),
    ] {
        assert_eq!(
            expected,
            resolve_dev_mode(permissions, None, None),
            "{permissions:?}"
        );
    }
}

#[test]
fn a_forced_role_decides_dev_mode() {
    for (value, expected) in [
        ("3", true),
        ("5", false),
        ("1", false),
        ("code-reviewer", true),
        ("artist", false),
    ] {
        assert_eq!(
            expected,
            resolve_dev_mode(Some(3), None, ForcedRole::parse(value)),
            "{value}"
        );
    }
}

#[test]
fn permissions_are_only_needed_when_the_roles_do_not_suffice() {
    let roles = slugs(&["developer"]);
    assert!(!needs_permissions(Some("developer"), Some(&roles), None));
    assert!(needs_permissions(Some("set-designer"), Some(&roles), None));
    assert!(needs_permissions(None, Some(&roles), None));
    assert!(needs_permissions(Some("developer"), None, None));
    assert!(!needs_permissions(None, None, ForcedRole::parse("1")));
}
