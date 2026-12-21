const ICONS: &str = include_str!("../../../console_icons.ini");

pub fn icon_url(console_id: u32) -> Option<&'static str> {
    ICONS.lines().find_map(|line| {
        let (id, url) = line.split_once('=')?;
        (id.trim().parse() == Ok(console_id)).then(|| url.trim())
    })
}
