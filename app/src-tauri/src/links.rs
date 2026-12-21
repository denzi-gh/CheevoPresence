use cheevo_core::log::Area;
use cheevo_core::log::tracing::Level;
use cheevo_core::log_event;
use cheevo_core::presence::profile_url;
use serde::Deserialize;
use tauri::{AppHandle, Runtime};
use tauri_plugin_opener::OpenerExt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Link {
    RaSettings,
    RaProfile,
    Help,
    SourceCode,
    Issues,
    Releases,
    KoFi,
}

impl Link {
    fn url(self, username: &str) -> String {
        match self {
            Self::RaSettings => "https://retroachievements.org/settings".to_owned(),
            Self::RaProfile => profile_url(username),
            Self::Help => "https://github.com/denzi-gh/CheevoPresence#readme".to_owned(),
            Self::SourceCode => "https://github.com/denzi-gh/CheevoPresence".to_owned(),
            Self::Issues => "https://github.com/denzi-gh/CheevoPresence/issues".to_owned(),
            Self::Releases => "https://github.com/denzi-gh/CheevoPresence/releases".to_owned(),
            Self::KoFi => "https://ko-fi.com/denzi".to_owned(),
        }
    }
}

pub fn open<R: Runtime>(app: &AppHandle<R>, link: Link, username: &str) {
    if let Err(error) = app.opener().open_url(link.url(username), None::<&str>) {
        log_event!(
            Level::WARN,
            Area::Error,
            "browser_not_opened",
            link = format!("{link:?}"),
            detail = error.to_string(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_can_only_name_known_links() {
        let link = |name: &str| serde_json::from_value::<Link>(name.into());
        assert_eq!(Link::RaSettings, link("ra_settings").unwrap());
        assert_eq!(Link::KoFi, link("ko_fi").unwrap());
        assert!(link("https://example.com").is_err());
    }

    #[test]
    fn the_profile_link_escapes_the_name() {
        assert_eq!(
            "https://retroachievements.org/user/a%2Fb%3F",
            Link::RaProfile.url("a/b?")
        );
    }
}
