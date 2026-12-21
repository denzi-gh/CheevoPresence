mod ipc;
mod payload;

use cheevo_core::presence::Activity;

pub use ipc::IpcSink;

pub const APP_ID: &str = "1485964205713788958";

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SinkError {
    #[error("Discord is not open")]
    NotOpen,
    #[error("Discord did not answer")]
    NoAnswer,
    #[error("Discord refused: {0}")]
    Refused(String),
}

pub trait PresenceSink: Send {
    fn set(&mut self, activity: &Activity) -> impl Future<Output = Result<(), SinkError>> + Send;
    fn clear(&mut self) -> impl Future<Output = ()> + Send;
    fn is_connected(&self) -> bool;
}
