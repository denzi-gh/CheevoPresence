pub const TRAY_FLAG: &str = "--tray";
const SMOKE_FLAG: &str = "--smoke";
const SMOKE_UPDATE_FLAG: &str = "--smoke-update";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Smoke {
    Interface,
    Update,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct StartupArgs {
    pub tray: bool,
    pub smoke: Option<Smoke>,
}

impl StartupArgs {
    pub fn parse(args: impl IntoIterator<Item = String>) -> Self {
        let mut parsed = Self::default();
        for arg in args {
            match arg.as_str() {
                TRAY_FLAG => parsed.tray = true,
                SMOKE_FLAG => parsed.smoke = Some(Smoke::Interface),
                SMOKE_UPDATE_FLAG => parsed.smoke = Some(Smoke::Update),
                _ => {}
            }
        }
        parsed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> StartupArgs {
        StartupArgs::parse(args.iter().map(ToString::to_string))
    }

    #[test]
    fn a_plain_start_opens_the_window() {
        assert_eq!(parse(&[]), StartupArgs::default());
    }

    #[test]
    fn the_tray_flag_of_1_5_autostart_entries_still_works() {
        assert!(parse(&["--tray"]).tray);
    }

    #[test]
    fn unknown_arguments_are_ignored() {
        let args = parse(&["--settings", "file.txt", "--smoke"]);
        assert_eq!(
            args,
            StartupArgs {
                tray: false,
                smoke: Some(Smoke::Interface)
            }
        );
    }

    #[test]
    fn an_update_can_be_smoke_tested() {
        assert_eq!(Some(Smoke::Update), parse(&["--smoke-update"]).smoke);
    }
}
