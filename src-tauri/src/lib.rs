mod commands;
mod hotkeys;
mod state;
mod tray;
mod win32_overlay;

use chat_audio::AudioEngine;
use chat_connectors::ConnectorManager;
use chat_core::{ChatMessage, CoreEvent, EventBus, OverlayBounds, YouTubeMode};
use chat_filter::FilterEngine;
use chat_obs_server::ObsServerManager;
use chat_storage::{KeyringSecretStore, SecretStore, Storage};
use chrono::Utc;
use state::AppState;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager, WindowEvent};
use tracing::{error, info};
use tracing_subscriber::EnvFilter;
use win32_overlay::{apply_bounds_to_window, apply_overlay_lock_state, clamp_bounds_to_monitors};

pub fn run() {
    let _guard = init_logging();

    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            let app_data = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| PathBuf::from("."));
            let db_path = app_data.join("pulsechat.db");
            let storage = Storage::open(&db_path).expect("failed to initialize SQLite storage");

            // Prune history older than 30 days on startup
            let cutoff = Utc::now().timestamp_millis() - 30 * 24 * 60 * 60 * 1000;
            let _ = storage.prune_older_than(cutoff);

            let initial_settings = storage.load_settings().unwrap_or_default();
            let initial_bounds = storage.load_bounds().unwrap_or_default();
            let secrets: Arc<dyn SecretStore> =
                Arc::new(KeyringSecretStore::new("com.ahkurdev.pulsechatstudio"));

            let bus = EventBus::new(2048);
            let filter = Arc::new(FilterEngine::new());
            let audio = AudioEngine::start(bus.clone());

            let dist_dir = resolve_dist_dir(app);
            let obs_server = Arc::new(ObsServerManager::new(
                bus.clone(),
                dist_dir,
                initial_settings.clone(),
            ));

            let settings_arc = Arc::new(Mutex::new(initial_settings.clone()));
            let bounds_arc = Arc::new(Mutex::new(initial_bounds.clone()));

            // Pipeline: Connector -> Filter/Rule Engine -> SQLite -> Audio/TTS -> OBS Server -> EventBus
            let sink_settings = settings_arc.clone();
            let sink_filter = filter.clone();
            let sink_storage = storage.clone();
            let sink_audio = audio.clone();
            let sink_obs = obs_server.clone();
            let sink_bus = bus.clone();

            let message_sink = Arc::new(move |mut msg: ChatMessage| {
                let settings_snapshot = sink_settings.lock().unwrap().clone();
                let now = Utc::now().timestamp_millis();
                let decision = sink_filter.evaluate(&msg, &settings_snapshot, now);
                if !decision.allow {
                    return;
                }

                if let Some(color) = decision.highlight_color {
                    let extras = msg.extra.get_or_insert_with(Default::default);
                    extras.highlight_color = Some(color);
                }
                if let Some(pin_sec) = decision.pin_seconds {
                    let extras = msg.extra.get_or_insert_with(Default::default);
                    extras.pinned_seconds = Some(pin_sec);
                    sink_bus.publish(CoreEvent::PinMessage {
                        message: msg.clone(),
                        duration_secs: pin_sec,
                    });
                }

                let _ = sink_storage.insert_message(&msg);
                sink_obs.push_message(msg.clone());
                sink_bus.publish(CoreEvent::ChatMessage(msg.clone()));

                if decision.play_sound {
                    sink_audio.play_notification(
                        msg.event_type,
                        settings_snapshot.sound_volume,
                        &settings_snapshot.custom_sound_path,
                    );
                }
                if decision.speak_tts {
                    let spoken = format!("{} says: {}", msg.username, msg.message);
                    sink_audio.speak(
                        &spoken,
                        &settings_snapshot.tts_voice,
                        settings_snapshot.tts_rate,
                        settings_snapshot.tts_volume,
                        msg.event_type.is_paid_or_highlight(),
                    );
                }
            });

            let connectors = Arc::new(ConnectorManager::new(bus.clone(), message_sink));
            let yt_key = secrets
                .get_secret("youtube_api_key")
                .ok()
                .flatten()
                .unwrap_or_default();
            connectors.set_youtube_config(initial_settings.youtube_mode == YouTubeMode::Scrape, yt_key);

            let state = AppState {
                bus: bus.clone(),
                storage: storage.clone(),
                secrets,
                audio,
                obs_server: obs_server.clone(),
                connectors: connectors.clone(),
                settings: settings_arc.clone(),
                bounds: bounds_arc.clone(),
            };
            app.manage(state);

            // Configure overlay window position & click-through state
            if let Some(overlay) = app.get_webview_window("overlay") {
                let clamped = clamp_bounds_to_monitors(&overlay, initial_bounds);
                *bounds_arc.lock().unwrap() = clamped.clone();
                apply_bounds_to_window(&overlay, &clamped);
                apply_overlay_lock_state(&overlay, initial_settings.is_locked);

                let ov_handle = overlay.clone();
                let st_handle = app.handle().clone();
                overlay.on_window_event(move |event| match event {
                    WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
                        let Some(st) = st_handle.try_state::<AppState>() else {
                            return;
                        };
                        let locked = st.settings.lock().unwrap().is_locked;
                        if locked {
                            return;
                        }
                        if let (Ok(pos), Ok(size)) =
                            (ov_handle.outer_position(), ov_handle.outer_size())
                        {
                            let b = OverlayBounds {
                                x: pos.x,
                                y: pos.y,
                                width: size.width,
                                height: size.height,
                                monitor_id: None,
                            };
                            *st.bounds.lock().unwrap() = b.clone();
                            let _ = st.storage.save_bounds(&b);
                            st.bus.publish(CoreEvent::OverlayBoundsUpdated(b));
                        }
                    }
                    _ => {}
                });
            }

            // Close entire app cleanly when dashboard closes
            if let Some(dashboard) = app.get_webview_window("dashboard") {
                let app_handle = app.handle().clone();
                dashboard.on_window_event(move |event| {
                    if matches!(event, WindowEvent::CloseRequested { .. }) {
                        if let Some(st) = app_handle.try_state::<AppState>() {
                            let obs = st.obs_server.clone();
                            let conn = st.connectors.clone();
                            tauri::async_runtime::block_on(async move {
                                conn.disconnect_all().await;
                                obs.stop().await;
                            });
                        }
                        app_handle.exit(0);
                    }
                });
            }

            // Forward CoreEvent bus to Tauri frontend windows
            let mut rx = bus.subscribe();
            let emit_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                while let Ok(evt) = rx.recv().await {
                    let _ = emit_handle.emit("pulsechat://event", &evt);
                }
            });

            // Start OBS server if enabled at startup
            if initial_settings.obs_server_enabled {
                let obs = obs_server.clone();
                let port = initial_settings.obs_server_port;
                let lan = initial_settings.obs_allow_lan;
                let tok = initial_settings.obs_auth_token.clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(e) = obs.start(port, lan, tok).await {
                        error!("failed to start OBS server on launch: {}", e);
                    }
                });
            }

            let st_ref = app.state::<AppState>();
            hotkeys::register_hotkeys(app.handle(), &st_ref);
            if let Err(e) = tray::setup_tray(app.handle()) {
                error!("tray setup warning: {}", e);
            }

            info!("PulseChat Studio initialized");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_initial_state,
            commands::update_settings,
            commands::set_youtube_api_key,
            commands::update_overlay_bounds,
            commands::connect_platform,
            commands::disconnect_platform,
            commands::clear_messages,
            commands::pin_message,
            commands::test_sound,
            commands::speak_text,
            commands::skip_tts,
            commands::clear_tts,
            commands::get_stats,
            commands::export_chat_data,
            commands::open_external_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running PulseChat Studio");
}

fn resolve_dist_dir(app: &tauri::App) -> PathBuf {
    if let Ok(res_dir) = app.path().resource_dir() {
        let candidate = res_dir.join("dist");
        if candidate.join("overlay.html").is_file() {
            return candidate;
        }
    }
    PathBuf::from("../dist")
}

fn init_logging() -> tracing_appender::non_blocking::WorkerGuard {
    let log_dir = std::env::temp_dir().join("PulseChatStudio").join("logs");
    let _ = std::fs::create_dir_all(&log_dir);
    let file_appender = tracing_appender::rolling::daily(&log_dir, "pulsechat.log");
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(non_blocking)
        .with_ansi(false)
        .try_init();
    guard
}
