use crate::state::AppState;
use crate::win32_overlay::apply_overlay_lock_state;
use chat_core::CoreEvent;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tracing::warn;

#[derive(Clone, Copy)]
enum HotkeyAction {
    ToggleStreamMode,
    ToggleLockOverlay,
    ClearMessages,
}

pub fn register_hotkeys(app: &AppHandle, state: &AppState) {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();

    let settings = state.settings.lock().unwrap().clone();
    let bindings = [
        (settings.hotkey_stream_mode, HotkeyAction::ToggleStreamMode),
        (settings.hotkey_lock_overlay, HotkeyAction::ToggleLockOverlay),
        (settings.hotkey_clear_chat, HotkeyAction::ClearMessages),
    ];

    for (key, action) in bindings {
        let trimmed = key.trim();
        if trimmed.is_empty() {
            continue;
        }
        let res = gs.on_shortcut(trimmed, move |app_handle, _shortcut, event| {
            if event.state != ShortcutState::Pressed {
                return;
            }
            let Some(st) = app_handle.try_state::<AppState>() else {
                return;
            };
            match action {
                HotkeyAction::ToggleStreamMode => {
                    let mut next = st.settings.lock().unwrap().clone();
                    next.stream_mode = !next.stream_mode;
                    if let Ok(saved) = st.storage.save_settings(&next) {
                        *st.settings.lock().unwrap() = saved.clone();
                        st.obs_server.update_settings(saved.clone());
                        st.bus.publish(CoreEvent::StreamModeChanged(saved.stream_mode));
                        st.bus.publish(CoreEvent::SettingsUpdated(saved));
                    }
                }
                HotkeyAction::ToggleLockOverlay => {
                    let mut next = st.settings.lock().unwrap().clone();
                    next.is_locked = !next.is_locked;
                    if let Ok(saved) = st.storage.save_settings(&next) {
                        *st.settings.lock().unwrap() = saved.clone();
                        if let Some(overlay) = app_handle.get_webview_window("overlay") {
                            apply_overlay_lock_state(&overlay, saved.is_locked);
                        }
                        st.bus.publish(CoreEvent::SettingsUpdated(saved));
                    }
                }
                HotkeyAction::ClearMessages => {
                    let _ = st.storage.clear_messages();
                    st.obs_server.clear_messages();
                    st.bus.publish(CoreEvent::ClearMessages);
                }
            }
        });
        if let Err(e) = res {
            warn!("failed to register hotkey '{}': {}", trimmed, e);
        }
    }
}
