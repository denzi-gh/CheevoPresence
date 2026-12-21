use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[cfg(unix)]
use unix as system;
#[cfg(windows)]
use windows as system;

pub use system::isolated;

pub const HANDSHAKE: u32 = 0;
pub const FRAME: u32 = 1;
pub const CLOSE: u32 = 2;
pub const PING: u32 = 3;
pub const PONG: u32 = 4;

const SCENARIO_TIMEOUT: Duration = Duration::from_secs(20);

pub struct FakeDiscord(system::Listener);

impl FakeDiscord {
    pub fn start() -> Self {
        Self(system::Listener::start())
    }

    pub async fn accept(&mut self) -> Client {
        Client(self.0.accept().await)
    }
}

pub struct Client(system::Stream);

impl Client {
    pub async fn ready(mut self) -> Self {
        assert_eq!(HANDSHAKE, self.receive().await.0);
        self.send(FRAME, json!({ "cmd": "DISPATCH", "evt": "READY" }))
            .await;
        self
    }

    pub async fn accept_activity(&mut self) -> Value {
        let (op, frame) = self.receive().await;
        assert_eq!(FRAME, op);
        let answer = json!({ "cmd": "SET_ACTIVITY", "evt": null, "nonce": frame["nonce"] });
        self.send(FRAME, answer).await;
        frame
    }

    pub async fn receive(&mut self) -> (u32, Value) {
        let op = self.0.read_u32_le().await.unwrap();
        let length = self.0.read_u32_le().await.unwrap();
        let mut body = vec![0; length as usize];
        self.0.read_exact(&mut body).await.unwrap();
        (op, serde_json::from_slice(&body).unwrap())
    }

    pub async fn send(&mut self, op: u32, frame: Value) {
        let body = frame.to_string();
        let mut bytes = op.to_le_bytes().to_vec();
        bytes.extend(u32::try_from(body.len()).unwrap().to_le_bytes());
        bytes.extend(body.as_bytes());
        self.0.write_all(&bytes).await.unwrap();
    }

    pub async fn wait_until_closed(mut self) {
        assert!(self.0.read_u8().await.is_err());
    }
}

fn run(scenario: impl Future<Output = ()>) {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            tokio::time::timeout(SCENARIO_TIMEOUT, scenario)
                .await
                .expect("the scenario got stuck");
        });
}

#[cfg(unix)]
mod unix {
    use std::path::PathBuf;
    use std::process::Command;

    use tokio::net::UnixListener;

    pub use tokio::net::UnixStream as Stream;

    const FOLDER: &str = "FAKE_DISCORD_FOLDER";

    pub struct Listener {
        listener: UnixListener,
        path: PathBuf,
    }

    impl Listener {
        pub fn start() -> Self {
            let path = PathBuf::from(std::env::var_os(FOLDER).unwrap()).join("discord-ipc-0");
            Self {
                listener: UnixListener::bind(&path).unwrap(),
                path,
            }
        }

        pub async fn accept(&mut self) -> Stream {
            self.listener.accept().await.unwrap().0
        }
    }

    impl Drop for Listener {
        fn drop(&mut self) {
            std::fs::remove_file(&self.path).unwrap();
        }
    }

    pub fn isolated(name: &str, scenario: impl Future<Output = ()>) {
        if std::env::var_os(FOLDER).is_some() {
            return super::run(scenario);
        }
        let folder = tempfile::tempdir().unwrap();
        let output = Command::new(std::env::current_exe().unwrap())
            .args([name, "--exact", "--nocapture"])
            .env(FOLDER, folder.path())
            .env("XDG_RUNTIME_DIR", folder.path())
            .env("TMPDIR", folder.path())
            .env("TMP", folder.path())
            .env("TEMP", folder.path())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[cfg(windows)]
mod windows {
    use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};

    pub use tokio::net::windows::named_pipe::NamedPipeServer as Stream;

    const PIPE: &str = r"\\.\pipe\discord-ipc-0";

    pub struct Listener(NamedPipeServer);

    impl Listener {
        pub fn start() -> Self {
            Self(ServerOptions::new().create(PIPE).unwrap())
        }

        pub async fn accept(&mut self) -> Stream {
            self.0.connect().await.unwrap();
            let next = ServerOptions::new().create(PIPE).unwrap();
            std::mem::replace(&mut self.0, next)
        }
    }

    pub fn isolated(_name: &str, scenario: impl Future<Output = ()>) {
        super::run(scenario);
    }
}
