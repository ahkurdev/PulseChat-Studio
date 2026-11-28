use crate::types::{AppSettings, ChatMessage, ConnectorTelemetry, OverlayBounds};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", content = "payload", rename_all = "camelCase")]
pub enum CoreEvent {
    ChatMessage(ChatMessage),
    PinMessage {
        message: ChatMessage,
        duration_secs: u64,
    },
    ClearMessages,
    StatusUpdate(ConnectorTelemetry),
    SettingsUpdated(AppSettings),
    OverlayBoundsUpdated(OverlayBounds),
    StreamModeChanged(bool),
    ObsServerStatus {
        running: bool,
        url: String,
        clients: usize,
        error: Option<String>,
    },
    TtsQueueUpdated {
        pending: usize,
        speaking: bool,
    },
}

#[derive(Clone)]
pub struct EventBus {
    tx: broadcast::Sender<CoreEvent>,
}

impl EventBus {
    pub fn new(capacity: usize) -> Self {
        let (tx, _) = broadcast::channel(capacity.max(64));
        Self { tx }
    }

    pub fn publish(&self, event: CoreEvent) {
        // Ignore SendError when there are temporarily zero subscribers
        let _ = self.tx.send(event);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<CoreEvent> {
        self.tx.subscribe()
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new(1024)
    }
}
