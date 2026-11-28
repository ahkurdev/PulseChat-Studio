use chat_audio::AudioEngine;
use chat_connectors::ConnectorManager;
use chat_core::{AppSettings, EventBus, OverlayBounds};
use chat_obs_server::ObsServerManager;
use chat_storage::{SecretStore, Storage};
use std::sync::{Arc, Mutex};

pub struct AppState {
    pub bus: EventBus,
    pub storage: Storage,
    pub secrets: Arc<dyn SecretStore>,
    pub audio: AudioEngine,
    pub obs_server: Arc<ObsServerManager>,
    pub connectors: Arc<ConnectorManager>,
    pub settings: Arc<Mutex<AppSettings>>,
    pub bounds: Arc<Mutex<OverlayBounds>>,
}
