mod client;
mod models;

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};

pub use self::client::{Credentials, RaClient, RaError};
pub use self::models::{GameInfo, GameMetadata, PlayerGame, UserActivity, latest_mode};

const RESERVED: AsciiSet = NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

pub(crate) fn quote(segment: &str) -> String {
    utf8_percent_encode(segment.trim(), &RESERVED).to_string()
}
