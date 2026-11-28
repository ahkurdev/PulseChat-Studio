use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path as AxumPath, Query, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use chat_core::{AppSettings, ChatMessage, CoreEvent, EventBus};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;
use tower_http::set_header::SetResponseHeaderLayer;
use tracing::{error, info};

#[derive(Clone)]
struct ServerState {
    bus: EventBus,
    dist_dir: PathBuf,
    settings: Arc<Mutex<AppSettings>>,
    recent_messages: Arc<Mutex<VecDeque<ChatMessage>>>,
    client_count: Arc<AtomicUsize>,
    running_url: Arc<Mutex<Option<String>>>,
    auth_token: String,
}

#[derive(Deserialize)]
struct WsQuery {
    token: Option<String>,
}

#[derive(Serialize)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
enum ObsWirePacket {
    Snapshot {
        settings: AppSettings,
        messages: Vec<ChatMessage>,
    },
    Message(ChatMessage),
    Pin {
        message: ChatMessage,
        duration_secs: u64,
    },
    Clear,
    Settings(AppSettings),
    StreamMode(bool),
}

pub struct ObsServerManager {
    bus: EventBus,
    dist_dir: PathBuf,
    settings: Arc<Mutex<AppSettings>>,
    recent_messages: Arc<Mutex<VecDeque<ChatMessage>>>,
    cancel: Mutex<Option<CancellationToken>>,
    client_count: Arc<AtomicUsize>,
    running_url: Arc<Mutex<Option<String>>>,
}

impl ObsServerManager {
    pub fn new(bus: EventBus, dist_dir: PathBuf, initial_settings: AppSettings) -> Self {
        Self {
            bus,
            dist_dir,
            settings: Arc::new(Mutex::new(initial_settings)),
            recent_messages: Arc::new(Mutex::new(VecDeque::with_capacity(64))),
            cancel: Mutex::new(None),
            client_count: Arc::new(AtomicUsize::new(0)),
            running_url: Arc::new(Mutex::new(None)),
        }
    }

    pub fn push_message(&self, msg: ChatMessage) {
        let mut guard = self.recent_messages.lock().unwrap();
        if guard.len() >= 50 {
            guard.pop_front();
        }
        guard.push_back(msg);
    }

    pub fn clear_messages(&self) {
        self.recent_messages.lock().unwrap().clear();
    }

    pub fn update_settings(&self, new_settings: AppSettings) {
        *self.settings.lock().unwrap() = new_settings;
    }

    pub fn status(&self) -> (bool, String, usize) {
        let url = self.running_url.lock().unwrap().clone();
        match url {
            Some(u) => (true, u, self.client_count.load(Ordering::Relaxed)),
            None => (false, String::new(), 0),
        }
    }

    pub async fn start(&self, port: u16, allow_lan: bool, auth_token: String) -> Result<String, String> {
        self.stop().await;

        let host = if allow_lan {
            IpAddr::V4(Ipv4Addr::UNSPECIFIED)
        } else {
            IpAddr::V4(Ipv4Addr::LOCALHOST)
        };
        let addr = SocketAddr::new(host, port.max(1024));
        let listener = TcpListener::bind(addr)
            .await
            .map_err(|e| format!("Failed to bind {}: {}", addr, e))?;

        let local_port = listener.local_addr().map(|a| a.port()).unwrap_or(port);
        let base_url = format!("http://127.0.0.1:{}", local_port);
        let token_trimmed = auth_token.trim().to_string();
        let display_url = if token_trimmed.is_empty() {
            format!("{}/overlay", base_url)
        } else {
            format!("{}/overlay?token={}", base_url, token_trimmed)
        };

        let token = CancellationToken::new();
        *self.cancel.lock().unwrap() = Some(token.clone());
        *self.running_url.lock().unwrap() = Some(display_url.clone());

        let state = ServerState {
            bus: self.bus.clone(),
            dist_dir: self.dist_dir.clone(),
            settings: self.settings.clone(),
            recent_messages: self.recent_messages.clone(),
            client_count: self.client_count.clone(),
            running_url: self.running_url.clone(),
            auth_token: token_trimmed,
        };

        let csp_value = HeaderValue::from_static(
            "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' https: data:; connect-src 'self' ws: wss:; font-src 'self' data:",
        );

        let app = Router::new()
            .route("/", get(serve_overlay_html))
            .route("/overlay", get(serve_overlay_html))
            .route("/health", get(serve_health))
            .route("/ws", get(ws_handler))
            .route("/assets/{*path}", get(serve_asset))
            .layer(SetResponseHeaderLayer::overriding(
                header::CONTENT_SECURITY_POLICY,
                csp_value,
            ))
            .layer(SetResponseHeaderLayer::overriding(
                header::X_CONTENT_TYPE_OPTIONS,
                HeaderValue::from_static("nosniff"),
            ))
            .with_state(state);

        let bus_clone = self.bus.clone();
        let clients_clone = self.client_count.clone();
        let url_clone = display_url.clone();

        tokio::spawn(async move {
            info!("OBS Browser Source server listening on {}", addr);
            bus_clone.publish(CoreEvent::ObsServerStatus {
                running: true,
                url: url_clone,
                clients: clients_clone.load(Ordering::Relaxed),
                error: None,
            });

            let serve = axum::serve(listener, app).with_graceful_shutdown(async move {
                token.cancelled().await;
            });

            if let Err(e) = serve.await {
                error!("OBS server exited with error: {}", e);
                bus_clone.publish(CoreEvent::ObsServerStatus {
                    running: false,
                    url: String::new(),
                    clients: 0,
                    error: Some(e.to_string()),
                });
            }
        });

        Ok(display_url)
    }

    pub async fn stop(&self) {
        if let Some(cancel) = self.cancel.lock().unwrap().take() {
            cancel.cancel();
        }
        *self.running_url.lock().unwrap() = None;
        self.bus.publish(CoreEvent::ObsServerStatus {
            running: false,
            url: String::new(),
            clients: 0,
            error: None,
        });
    }
}

fn token_authorized(expected: &str, provided: Option<&str>) -> bool {
    if expected.is_empty() {
        return true;
    }
    let Some(cand) = provided else {
        return false;
    };
    constant_time_eq(expected.as_bytes(), cand.as_bytes())
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

async fn serve_health(State(state): State<ServerState>) -> impl IntoResponse {
    axum::Json(serde_json::json!({
        "status": "ok",
        "clients": state.client_count.load(Ordering::Relaxed)
    }))
}

async fn serve_overlay_html(
    State(state): State<ServerState>,
    Query(q): Query<WsQuery>,
) -> Response {
    if !token_authorized(&state.auth_token, q.token.as_deref()) {
        return (StatusCode::UNAUTHORIZED, "Unauthorized").into_response();
    }
    let overlay_path = state.dist_dir.join("overlay.html");
    match tokio::fs::read_to_string(&overlay_path).await {
        Ok(html) => Html(html).into_response(),
        Err(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Html(
                "<!doctype html><html><body style='background:#070709;color:#f4f4f6;font-family:sans-serif;padding:24px'>PulseChat Overlay bundle not built yet. Run <code>npm run build</code>.</body></html>"
                    .to_string(),
            ),
        )
            .into_response(),
    }
}

async fn serve_asset(
    State(state): State<ServerState>,
    AxumPath(req_path): AxumPath<String>,
) -> Response {
    let assets_root = state.dist_dir.join("assets");
    let Some(safe_path) = resolve_safe_subpath(&assets_root, &req_path) else {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    };
    match tokio::fs::read(&safe_path).await {
        Ok(bytes) => {
            let mime = mime_guess::from_path(&safe_path)
                .first_or_octet_stream()
                .essence_str()
                .to_string();
            (
                StatusCode::OK,
                [(header::CONTENT_TYPE, mime)],
                bytes,
            )
                .into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, "Not found").into_response(),
    }
}

/// Prevents path traversal (`../`) outside `root`.
pub fn resolve_safe_subpath(root: &Path, relative: &str) -> Option<PathBuf> {
    let clean_rel = relative.trim_start_matches(['/', '\\']);
    if clean_rel.is_empty() || clean_rel.contains("..") {
        return None;
    }
    let root_canon = std::fs::canonicalize(root).ok()?;
    let candidate = std::fs::canonicalize(root_canon.join(clean_rel)).ok()?;
    if candidate.starts_with(&root_canon) && candidate.is_file() {
        Some(candidate)
    } else {
        None
    }
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<ServerState>,
    Query(q): Query<WsQuery>,
) -> Response {
    if !token_authorized(&state.auth_token, q.token.as_deref()) {
        return (StatusCode::UNAUTHORIZED, "Unauthorized").into_response();
    }
    ws.on_upgrade(move |socket| handle_ws_client(socket, state))
}

async fn handle_ws_client(socket: WebSocket, state: ServerState) {
    let count = state.client_count.fetch_add(1, Ordering::Relaxed) + 1;
    let url = state.running_url.lock().unwrap().clone().unwrap_or_default();
    state.bus.publish(CoreEvent::ObsServerStatus {
        running: true,
        url,
        clients: count,
        error: None,
    });

    let (mut sender, mut receiver) = socket.split();

    // Send initial snapshot
    let snapshot = {
        let settings = state.settings.lock().unwrap().clone();
        let messages: Vec<ChatMessage> = state.recent_messages.lock().unwrap().iter().cloned().collect();
        ObsWirePacket::Snapshot { settings, messages }
    };
    if let Ok(json) = serde_json::to_string(&snapshot) {
        let _ = sender.send(Message::Text(json.into())).await;
    }

    let mut bus_rx = state.bus.subscribe();
    let send_task = tokio::spawn(async move {
        while let Ok(evt) = bus_rx.recv().await {
            let packet = match evt {
                CoreEvent::ChatMessage(m) => Some(ObsWirePacket::Message(m)),
                CoreEvent::PinMessage {
                    message,
                    duration_secs,
                } => Some(ObsWirePacket::Pin {
                    message,
                    duration_secs,
                }),
                CoreEvent::ClearMessages => Some(ObsWirePacket::Clear),
                CoreEvent::SettingsUpdated(s) => Some(ObsWirePacket::Settings(s)),
                CoreEvent::StreamModeChanged(hidden) => Some(ObsWirePacket::StreamMode(hidden)),
                _ => None,
            };
            if let Some(pkt) = packet {
                if let Ok(json) = serde_json::to_string(&pkt) {
                    if sender.send(Message::Text(json.into())).await.is_err() {
                        break;
                    }
                }
            }
        }
    });

    while let Some(Ok(msg)) = receiver.next().await {
        if matches!(msg, Message::Close(_)) {
            break;
        }
    }

    send_task.abort();
    let remaining = state.client_count.fetch_sub(1, Ordering::Relaxed).saturating_sub(1);
    let url = state.running_url.lock().unwrap().clone().unwrap_or_default();
    state.bus.publish(CoreEvent::ObsServerStatus {
        running: true,
        url,
        clients: remaining,
        error: None,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_authorization_checks_exact_match() {
        assert!(token_authorized("", None));
        assert!(!token_authorized("secret123", None));
        assert!(!token_authorized("secret123", Some("secret124")));
        assert!(token_authorized("secret123", Some("secret123")));
    }

    #[test]
    fn path_traversal_is_rejected() {
        let dir = std::env::temp_dir().join("pulsechat_obs_test");
        let _ = std::fs::create_dir_all(&dir);
        let asset = dir.join("app.js");
        std::fs::write(&asset, b"console.log(1)").unwrap();

        assert!(resolve_safe_subpath(&dir, "app.js").is_some());
        assert!(resolve_safe_subpath(&dir, "../secret.txt").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
