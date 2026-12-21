use serde::{Deserialize, Serialize};

pub const FORCE_ROLE_ENV: &str = "DEBUG_FORCE_ROLE_PERMISSION";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    JuniorDeveloper,
    Developer,
    CodeReviewer,
    Moderator,
    EventManager,
    Artist,
    PlayTester,
    Writer,
    Admin,
}

impl Role {
    pub fn label(self) -> &'static str {
        match self {
            Self::JuniorDeveloper => "Junior Developer",
            Self::Developer => "Developer",
            Self::CodeReviewer => "Code Reviewer",
            Self::Moderator => "Moderator",
            Self::EventManager => "Event Manager",
            Self::Artist => "Artist",
            Self::PlayTester => "Play Tester",
            Self::Writer => "Writer",
            Self::Admin => "Admin",
        }
    }

    pub fn from_permissions(permissions: i64) -> Option<Self> {
        match permissions {
            2 => Some(Self::JuniorDeveloper),
            3 => Some(Self::Developer),
            4 => Some(Self::Moderator),
            5 | 6 => Some(Self::Admin),
            _ => None,
        }
    }

    pub fn from_visible_role(name: &str) -> Option<Self> {
        let key = name.trim().to_lowercase().replace([' ', '-'], "_");
        match key.as_str() {
            "developer_junior" | "junior_developer" => Some(Self::JuniorDeveloper),
            "developer" => Some(Self::Developer),
            "code_reviewer" => Some(Self::CodeReviewer),
            "moderator" => Some(Self::Moderator),
            "event_manager" => Some(Self::EventManager),
            "artist" => Some(Self::Artist),
            "play_tester" => Some(Self::PlayTester),
            "writer" => Some(Self::Writer),
            _ => None,
        }
    }

    pub fn grants_dev_mode(self) -> bool {
        matches!(
            self,
            Self::JuniorDeveloper | Self::Developer | Self::CodeReviewer | Self::Moderator
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ForcedRole {
    None,
    Role(Role),
}

impl ForcedRole {
    pub fn from_env() -> Option<Self> {
        Self::parse(&std::env::var(FORCE_ROLE_ENV).ok()?)
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().parse::<i64>() {
            Ok(1) => Some(Self::None),
            Ok(permissions) => Role::from_permissions(permissions).map(Self::Role),
            Err(_) => Role::from_visible_role(value).map(Self::Role),
        }
    }

    fn role(self) -> Option<Role> {
        match self {
            Self::None => None,
            Self::Role(role) => Some(role),
        }
    }
}

pub fn resolve_role(
    permissions: Option<i64>,
    visible_role: Option<&str>,
    forced: Option<ForcedRole>,
) -> Option<Role> {
    if let Some(forced) = forced {
        return forced.role();
    }
    visible_role
        .and_then(Role::from_visible_role)
        .or_else(|| permissions.and_then(Role::from_permissions))
}

pub fn resolve_dev_mode(
    permissions: Option<i64>,
    displayable_roles: Option<&[String]>,
    forced: Option<ForcedRole>,
) -> bool {
    if let Some(forced) = forced {
        return forced.role().is_some_and(Role::grants_dev_mode);
    }
    match displayable_roles {
        Some(roles) => roles
            .iter()
            .filter_map(|role| Role::from_visible_role(role))
            .any(Role::grants_dev_mode),
        None => permissions.is_some_and(|permissions| permissions > 1),
    }
}

pub fn needs_permissions(
    visible_role: Option<&str>,
    displayable_roles: Option<&[String]>,
    forced: Option<ForcedRole>,
) -> bool {
    forced.is_none()
        && (displayable_roles.is_none() || visible_role.and_then(Role::from_visible_role).is_none())
}
