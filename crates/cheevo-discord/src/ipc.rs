use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use cheevo_core::log::Area;
use cheevo_core::log_event;
use cheevo_core::presence::Activity;
use discord_rich_presence::{DiscordIpc, DiscordIpcClient};
use serde_json::Value;
use tokio::sync::oneshot;
use tokio::time::timeout;
use tracing::Level;

use crate::payload::{handshake, set_activity};
use crate::{APP_ID, PresenceSink, SinkError};

const ANSWER_TIMEOUT: Duration = Duration::from_secs(5);
const OP_HANDSHAKE: u8 = 0;
const OP_FRAME: u8 = 1;
const OP_CLOSE: u8 = 2;
const OP_PING: u8 = 3;
const OP_PONG: u8 = 4;

type Answer = Result<(), SinkError>;

struct Job {
    activity: Option<Activity>,
    answer: oneshot::Sender<Answer>,
}

pub struct IpcSink {
    jobs: mpsc::Sender<Job>,
    busy: Arc<AtomicBool>,
    connected: bool,
    answer_timeout: Duration,
}

impl Default for IpcSink {
    fn default() -> Self {
        Self::with_answer_timeout(ANSWER_TIMEOUT)
    }
}

impl IpcSink {
    pub fn with_answer_timeout(answer_timeout: Duration) -> Self {
        let (jobs, queue) = mpsc::channel();
        let busy = Arc::new(AtomicBool::new(false));
        let worker_busy = Arc::clone(&busy);
        thread::spawn(move || work(&queue, &worker_busy));
        Self {
            jobs,
            busy,
            connected: false,
            answer_timeout,
        }
    }

    async fn request(&self, activity: Option<Activity>) -> Answer {
        if self.busy.swap(true, Ordering::SeqCst) {
            return Err(SinkError::NoAnswer);
        }
        let (answer, answered) = oneshot::channel();
        if self.jobs.send(Job { activity, answer }).is_err() {
            return Err(SinkError::NotOpen);
        }
        match timeout(self.answer_timeout, answered).await {
            Ok(Ok(answer)) => answer,
            _ => Err(SinkError::NoAnswer),
        }
    }
}

impl PresenceSink for IpcSink {
    async fn set(&mut self, activity: &Activity) -> Answer {
        self.connected = false;
        let answer = self.request(Some(activity.clone())).await;
        self.connected = answer.is_ok();
        answer
    }

    async fn clear(&mut self) {
        self.connected = false;
        let _ = self.request(None).await;
    }

    fn is_connected(&self) -> bool {
        self.connected
    }
}

fn work(queue: &mpsc::Receiver<Job>, busy: &AtomicBool) {
    let mut connection = None;
    while let Ok(job) = queue.recv() {
        let answer = match &job.activity {
            Some(activity) => show(&mut connection, activity),
            None => {
                if let Some(connection) = connection.take() {
                    Connection::end(connection);
                }
                Ok(())
            }
        };
        busy.store(false, Ordering::SeqCst);
        // Nobody waits anymore, and closing the connection removes the presence.
        if job.answer.send(answer).is_err() {
            connection = None;
        }
    }
}

fn show(connection: &mut Option<Connection>, activity: &Activity) -> Answer {
    if let Some(open) = connection {
        match open.exchange(Some(activity)) {
            Err(SinkError::NotOpen) => *connection = None,
            answer => return answer,
        }
    }
    connection
        .insert(Connection::open()?)
        .exchange(Some(activity))
        .inspect_err(|_| *connection = None)
}

struct Connection {
    client: DiscordIpcClient,
    nonce: u64,
}

impl Connection {
    fn open() -> Result<Self, SinkError> {
        let started = Instant::now();
        let mut client = DiscordIpcClient::new(APP_ID);
        client.connect_ipc().map_err(not_open)?;
        client.send(handshake(), OP_HANDSHAKE).map_err(not_open)?;
        let mut connection = Self { client, nonce: 0 };
        connection
            .answer(|frame| frame["evt"] == "READY")
            .inspect_err(|error| {
                log_event!(
                    Level::WARN,
                    Area::Discord,
                    "ipc_connect_failed",
                    detail = error.to_string(),
                );
            })?;
        log_event!(
            Level::INFO,
            Area::Discord,
            "ipc_connected",
            elapsed_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        );
        Ok(connection)
    }

    fn exchange(&mut self, activity: Option<&Activity>) -> Answer {
        self.nonce += 1;
        let nonce = self.nonce.to_string();
        self.client
            .send(set_activity(activity, &nonce), OP_FRAME)
            .map_err(not_open)?;
        self.answer(|frame| frame["nonce"] == nonce.as_str())
    }

    fn answer(&mut self, is_answer: impl Fn(&Value) -> bool) -> Answer {
        loop {
            let (op, frame) = self.client.recv().map_err(not_open)?;
            match u8::try_from(op) {
                Ok(OP_PING) => self.client.send(frame, OP_PONG).map_err(not_open)?,
                Ok(OP_CLOSE) => return Err(SinkError::Refused(message(&frame))),
                _ if frame["evt"] == "ERROR" => {
                    return Err(SinkError::Refused(message(&frame["data"])));
                }
                _ if is_answer(&frame) => return Ok(()),
                _ => {}
            }
        }
    }

    fn end(mut self) {
        let cleared = self.exchange(None);
        let _ = self.client.close();
        log_event!(
            Level::INFO,
            Area::Discord,
            "cleared",
            success = cleared.is_ok(),
        );
    }
}

fn not_open(error: discord_rich_presence::error::Error) -> SinkError {
    log_event!(
        Level::DEBUG,
        Area::Discord,
        "ipc_unavailable",
        detail = error.to_string(),
    );
    SinkError::NotOpen
}

fn message(data: &Value) -> String {
    data["message"]
        .as_str()
        .unwrap_or("no reason given")
        .to_owned()
}
