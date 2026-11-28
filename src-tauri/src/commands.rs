use crate::hotkeys::register_hotkeys;
use crate::state::AppState;
use crate::win32_overlay::{
    apply_bounds_to_window, apply_overlay_lock_state, clamp_bounds_to_monitors, open_url_windows,
};
use chat_audio::AudioEngine;
use chat_core::{
    AppSettings, ChatMessage, ConnectorTelemetry, CoreEvent, EventType, OverlayBounds, StatsSummary,
    YouTubeMode,
};
use chrono::Utc;
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ObsStatusDto {
    pub running: bool,
    pub url: String,
    pub clients: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InitialStateDto {
    pub settings: AppSettings,
    pub overlay_bounds: OverlayBounds,
    pub telemetry: Vec<ConnectorTelemetry>,
    pub recent_messages: Vec<ChatMessage>,
    pub obs_status: ObsStatusDto,
    pub has_youtube_api_key: bool,
    pub voices: Vec<String>,
}

#[tauri::command]
pub fn get_initial_state(state: State<'_, AppState>) -> Result<InitialStateDto, String> {
    let settings = state.settings.lock().unwrap().clone();
    let bounds = state.bounds.lock().unwrap().clone();
    let telemetry = state.connectors.snapshot_telemetry();
    let recent_messages = state
        .storage
        .query_recent_messages(settings.dashboard_max_messages)
        .unwrap_or_default();
    let (running, url, clients) = state.obs_server.status();
    let has_youtube_api_key = state
        .secrets
        .get_secret("youtube_api_key")
        .ok()
        .flatten()
        .map(|s| !s.is_empty())
        .unwrap_or(false);
    let voices = AudioEngine::available_voices();

    Ok(InitialStateDto {
        settings,
        overlay_bounds: bounds,
        telemetry,
        recent_messages,
        obs_status: ObsStatusDto {
            running,
            url,
            clients,
        },
        has_youtube_api_key,
        voices,
    })
}

#[tauri::command]
pub async fn update_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    new_settings: AppSettings,
) -> Result<AppSettings, String> {
    let prev = state.settings.lock().unwrap().clone();
    let saved = state
        .storage
        .save_settings(&new_settings)
        .map_err(|e| e.to_string())?;
    *state.settings.lock().unwrap() = saved.clone();

    if let Some(overlay) = app.get_webview_window("overlay") {
        if prev.is_locked != saved.is_locked {
            apply_overlay_lock_state(&overlay, saved.is_locked);
        }
    }

    if prev.stream_mode != saved.stream_mode {
        state
            .bus
            .publish(CoreEvent::StreamModeChanged(saved.stream_mode));
    }

    // Update YouTube config live
    let yt_key = state
        .secrets
        .get_secret("youtube_api_key")
        .ok()
        .flatten()
        .unwrap_or_default();
    state
        .connectors
        .set_youtube_config(saved.youtube_mode == YouTubeMode::Scrape, yt_key);

    // Update OBS server live if toggled or port/LAN/token changed
    state.obs_server.update_settings(saved.clone());
    if prev.obs_server_enabled != saved.obs_server_enabled
        || prev.obs_server_port != saved.obs_server_port
        || prev.obs_allow_lan != saved.obs_allow_lan
        || prev.obs_auth_token != saved.obs_auth_token
    {
        if saved.obs_server_enabled {
            if let Err(err) = state
                .obs_server
                .start(
                    saved.obs_server_port,
                    saved.obs_allow_lan,
                    saved.obs_auth_token.clone(),
                )
                .await
            {
                state.bus.publish(CoreEvent::ObsServerStatus {
                    running: false,
                    url: String::new(),
                    clients: 0,
                    error: Some(err),
                });
            }
        } else {
            state.obs_server.stop().await;
        }
    }

    // Re-register global hotkeys if bindings changed
    if prev.hotkey_stream_mode != saved.hotkey_stream_mode
        || prev.hotkey_lock_overlay != saved.hotkey_lock_overlay
        || prev.hotkey_clear_chat != saved.hotkey_clear_chat
    {
        register_hotkeys(&app, &state);
    }

    state.bus.publish(CoreEvent::SettingsUpdated(saved.clone()));
    Ok(saved)
}

#[tauri::command]
pub fn set_youtube_api_key(state: State<'_, AppState>, api_key: String) -> Result<bool, String> {
    let trimmed = api_key.trim().to_string();
    state
        .secrets
        .set_secret("youtube_api_key", &trimmed)
        .map_err(|e| e.to_string())?;
    let scrape = state.settings.lock().unwrap().youtube_mode == YouTubeMode::Scrape;
    state.connectors.set_youtube_config(scrape, trimmed.clone());
    Ok(!trimmed.is_empty())
}

#[tauri::command]
pub fn update_overlay_bounds(
    app: AppHandle,
    state: State<'_, AppState>,
    bounds: OverlayBounds,
    apply_window: bool,
) -> Result<OverlayBounds, String> {
    let clean = if let Some(overlay) = app.get_webview_window("overlay") {
        let clamped = clamp_bounds_to_monitors(&overlay, bounds);
        if apply_window {
            apply_bounds_to_window(&overlay, &clamped);
        }
        clamped
    } else {
        bounds
    };

    state
        .storage
        .save_bounds(&clean)
        .map_err(|e| e.to_string())?;
    *state.bounds.lock().unwrap() = clean.clone();
    state
        .bus
        .publish(CoreEvent::OverlayBoundsUpdated(clean.clone()));
    Ok(clean)
}

#[tauri::command]
pub async fn connect_platform(
    state: State<'_, AppState>,
    platform: String,
    target: String,
) -> Result<(), String> {
    let key = platform.trim().to_lowercase();
    let trimmed = target.trim().to_string();

    if key != "mock" && !trimmed.is_empty() {
        let mut settings = state.settings.lock().unwrap().clone();
        settings.saved_channels.insert(key.clone(), trimmed.clone());
        if let Ok(saved) = state.storage.save_settings(&settings) {
            *state.settings.lock().unwrap() = saved.clone();
            state.bus.publish(CoreEvent::SettingsUpdated(saved));
        }
    }

    state.connectors.connect(&key, &trimmed).await
}

#[tauri::command]
pub async fn disconnect_platform(state: State<'_, AppState>, platform: String) -> Result<(), String> {
    state.connectors.disconnect(&platform).await;
    Ok(())
}

#[tauri::command]
pub fn clear_messages(state: State<'_, AppState>) -> Result<(), String> {
    state.storage.clear_messages().map_err(|e| e.to_string())?;
    state.obs_server.clear_messages();
    state.bus.publish(CoreEvent::ClearMessages);
    Ok(())
}

#[tauri::command]
pub fn pin_message(
    state: State<'_, AppState>,
    message: ChatMessage,
    duration_secs: u64,
) -> Result<(), String> {
    state.bus.publish(CoreEvent::PinMessage {
        message,
        duration_secs: duration_secs.clamp(3, 120),
    });
    Ok(())
}

#[tauri::command]
pub fn test_sound(state: State<'_, AppState>, event_type: EventType) -> Result<(), String> {
    let s = state.settings.lock().unwrap().clone();
    state
        .audio
        .play_notification(event_type, s.sound_volume, &s.custom_sound_path);
    Ok(())
}

#[tauri::command]
pub fn speak_text(
    state: State<'_, AppState>,
    text: String,
    priority: bool,
) -> Result<(), String> {
    let s = state.settings.lock().unwrap().clone();
    state
        .audio
        .speak(&text, &s.tts_voice, s.tts_rate, s.tts_volume, priority);
    Ok(())
}

#[tauri::command]
pub fn skip_tts(state: State<'_, AppState>) -> Result<(), String> {
    state.audio.skip_tts();
    Ok(())
}

#[tauri::command]
pub fn clear_tts(state: State<'_, AppState>) -> Result<(), String> {
    state.audio.clear_tts();
    Ok(())
}

#[tauri::command]
pub fn get_stats(state: State<'_, AppState>, window_minutes: u32) -> Result<StatsSummary, String> {
    state
        .storage
        .query_stats(window_minutes, Utc::now().timestamp_millis())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn export_chat_data(
    state: State<'_, AppState>,
    format: String,
    window_minutes: u32,
) -> Result<String, String> {
    let now = Utc::now().timestamp_millis();
    if format.eq_ignore_ascii_case("csv") {
        state
            .storage
            .export_csv(window_minutes, now)
            .map_err(|e| e.to_string())
    } else {
        let since = now - (window_minutes.max(1) as i64) * 60_000;
        let msgs = state
            .storage
            .query_messages_since(since)
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&msgs).map_err(|e| e.to_string())
    }
}

#[tauri::command]
pub fn open_external_url(url: String) -> Result<(), String> {
    open_url_windows(&url)
}
