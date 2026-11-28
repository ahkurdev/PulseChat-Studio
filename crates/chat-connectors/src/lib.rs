pub mod kick;
pub mod mock;
pub mod proto_wire;
pub mod tiktok;
pub mod twitch;
pub mod youtube;

use async_trait::async_trait;
use chat_core::{ChatMessage, ConnectionStatus, ConnectorTelemetry, CoreEvent, EventBus, ReconnectPolicy};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};

pub type MessageSink = Arc<dyn Fn(ChatMessage) + Send + Sync>;

#[async_trait]
pub trait PlatformSession: Send + Sync {
    async fn run(
        &self,
        target: String,
        sink: MessageSink,
        telemetry: TelemetryReporter,
        cancel: CancellationToken,
    ) -> Result<(), String>;
}

#[derive(Clone)]
pub struct TelemetryReporter {
    connector: String,
    target: String,
    bus: EventBus,
    state_map: Arc<Mutex<HashMap<String, ConnectorTelemetry>>>,
}

impl TelemetryReporter {
    pub fn report(
        &self,
        status: ConnectionStatus,
        latency_ms: Option<u64>,
        attempt: u32,
        max_attempts: u32,
        error_message: Option<String>,
    ) {
        let t = ConnectorTelemetry {
            connector: self.connector.clone(),
            status,
            target: self.target.clone(),
            latency_ms,
            attempt,
            max_attempts,
            error_message,
        };
        self.state_map
            .lock()
            .unwrap()
            .insert(self.connector.clone(), t.clone());
        self.bus.publish(CoreEvent::StatusUpdate(t));
    }
}

pub struct ConnectorManager {
    bus: EventBus,
    sink: MessageSink,
    youtube_api_key: Arc<Mutex<String>>,
    youtube_scrape_mode: Arc<Mutex<bool>>,
    workers: Arc<Mutex<HashMap<String, CancellationToken>>>,
    telemetry: Arc<Mutex<HashMap<String, ConnectorTelemetry>>>,
}

impl ConnectorManager {
    pub fn new(bus: EventBus, sink: MessageSink) -> Self {
        let mut telemetry = HashMap::new();
        for name in ["mock", "twitch", "youtube", "tiktok", "kick"] {
            telemetry.insert(name.to_string(), ConnectorTelemetry::idle(name));
        }
        Self {
            bus,
            sink,
            youtube_api_key: Arc::new(Mutex::new(String::new())),
            youtube_scrape_mode: Arc::new(Mutex::new(true)),
            workers: Arc::new(Mutex::new(HashMap::new())),
            telemetry: Arc::new(Mutex::new(telemetry)),
        }
    }

    pub fn set_youtube_config(&self, scrape_mode: bool, api_key: String) {
        *self.youtube_scrape_mode.lock().unwrap() = scrape_mode;
        *self.youtube_api_key.lock().unwrap() = api_key;
    }

    pub fn snapshot_telemetry(&self) -> Vec<ConnectorTelemetry> {
        let guard = self.telemetry.lock().unwrap();
        ["mock", "twitch", "youtube", "tiktok", "kick"]
            .iter()
            .filter_map(|k| guard.get(*k).cloned())
            .collect()
    }

    pub async fn connect(&self, platform: &str, target: &str) -> Result<(), String> {
        let key = platform.trim().to_lowercase();
        let trimmed_target = target.trim().to_string();
        if key != "mock" && trimmed_target.is_empty() {
            return Err("Channel / target cannot be empty".to_string());
        }

        // Cancel any previous running worker for this platform
        self.disconnect(&key).await;

        let cancel = CancellationToken::new();
        self.workers
            .lock()
            .unwrap()
            .insert(key.clone(), cancel.clone());

        let reporter = TelemetryReporter {
            connector: key.clone(),
            target: trimmed_target.clone(),
            bus: self.bus.clone(),
            state_map: self.telemetry.clone(),
        };

        reporter.report(ConnectionStatus::Connecting, None, 0, 8, None);

        let sink = self.sink.clone();
        let yt_scrape = *self.youtube_scrape_mode.lock().unwrap();
        let yt_key = self.youtube_api_key.lock().unwrap().clone();

        tokio::spawn(async move {
            let mut policy = ReconnectPolicy::default_stream_policy();
            loop {
                if cancel.is_cancelled() {
                    reporter.report(ConnectionStatus::Idle, None, 0, policy.max_attempts, None);
                    break;
                }

                let res = match key.as_str() {
                    "mock" => mock::run_mock(trimmed_target.clone(), sink.clone(), reporter.clone(), cancel.clone()).await,
                    "twitch" => twitch::run_twitch(trimmed_target.clone(), sink.clone(), reporter.clone(), cancel.clone()).await,
                    "kick" => kick::run_kick(trimmed_target.clone(), sink.clone(), reporter.clone(), cancel.clone()).await,
                    "youtube" => {
                        youtube::run_youtube(
                            trimmed_target.clone(),
                            yt_scrape,
                            yt_key.clone(),
                            sink.clone(),
                            reporter.clone(),
                            cancel.clone(),
                        )
                        .await
                    }
                    "tiktok" => tiktok::run_tiktok(trimmed_target.clone(), sink.clone(), reporter.clone(), cancel.clone()).await,
                    other => Err(format!("Unsupported connector: {}", other)),
                };

                if cancel.is_cancelled() {
                    reporter.report(ConnectionStatus::Idle, None, 0, policy.max_attempts, None);
                    break;
                }

                match res {
                    Ok(()) => {
                        // Clean stream termination
                        reporter.report(ConnectionStatus::Idle, None, 0, policy.max_attempts, None);
                        break;
                    }
                    Err(err_msg) => {
                        // Do not endlessly retry invalid config or explicit non-live offline messages unless transient
                        let fatal = err_msg.contains("API key not configured")
                            || err_msg.contains("Unsupported connector")
                            || err_msg.contains("not found");
                        if fatal || key == "mock" {
                            warn!("[{}] fatal error: {}", key, err_msg);
                            reporter.report(
                                ConnectionStatus::Error,
                                None,
                                policy.current_attempt(),
                                policy.max_attempts,
                                Some(err_msg),
                            );
                            break;
                        }

                        if let Some(delay) = policy.next_delay(0.12) {
                            let attempt = policy.current_attempt();
                            info!(
                                "[{}] reconnecting attempt {}/{} in {:?}: {}",
                                key, attempt, policy.max_attempts, delay, err_msg
                            );
                            reporter.report(
                                ConnectionStatus::Reconnecting,
                                None,
                                attempt,
                                policy.max_attempts,
                                Some(err_msg),
                            );
                            tokio::select! {
                                _ = cancel.cancelled() => {
                                    reporter.report(ConnectionStatus::Idle, None, 0, policy.max_attempts, None);
                                    break;
                                }
                                _ = tokio::time::sleep(delay) => {}
                            }
                        } else {
                            reporter.report(
                                ConnectionStatus::Error,
                                None,
                                policy.max_attempts,
                                policy.max_attempts,
                                Some(err_msg),
                            );
                            break;
                        }
                    }
                }
            }
        });

        Ok(())
    }

    pub async fn disconnect(&self, platform: &str) {
        let key = platform.trim().to_lowercase();
        if let Some(token) = self.workers.lock().unwrap().remove(&key) {
            token.cancel();
        }
        let idle = ConnectorTelemetry::idle(&key);
        self.telemetry.lock().unwrap().insert(key, idle.clone());
        self.bus.publish(CoreEvent::StatusUpdate(idle));
    }

    pub async fn disconnect_all(&self) {
        let keys: Vec<String> = self.workers.lock().unwrap().keys().cloned().collect();
        for k in keys {
            self.disconnect(&k).await;
        }
    }
}

pub fn make_event_channel() -> (mpsc::UnboundedSender<ChatMessage>, mpsc::UnboundedReceiver<ChatMessage>) {
    mpsc::unbounded_channel()
}
