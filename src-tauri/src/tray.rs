use crate::state::AppState;
use crate::win32_overlay::apply_overlay_lock_state;
use chat_core::CoreEvent;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager};

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let show_item = MenuItem::with_id(app, "show", "Open PulseChat Studio", true, None::<&str>)?;
    let lock_item = MenuItem::with_id(app, "lock", "Toggle Lock Overlay", true, None::<&str>)?;
    let stream_item = MenuItem::with_id(app, "stream", "Toggle Stream Mode (F9)", true, None::<&str>)?;
    let clear_item = MenuItem::with_id(app, "clear", "Clear Chat Overlay", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit PulseChat Studio", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[&show_item, &lock_item, &stream_item, &clear_item, &quit_item],
    )?;

    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("PulseChat Studio")
        .on_menu_event(|app, event| {
            let Some(st) = app.try_state::<AppState>() else {
                return;
            };
            match event.id.as_ref() {
                "show" => {
                    if let Some(dash) = app.get_webview_window("dashboard") {
                        let _ = dash.show();
                        let _ = dash.set_focus();
                    }
                }
                "lock" => {
                    let mut next = st.settings.lock().unwrap().clone();
                    next.is_locked = !next.is_locked;
                    if let Ok(saved) = st.storage.save_settings(&next) {
                        *st.settings.lock().unwrap() = saved.clone();
                        if let Some(overlay) = app.get_webview_window("overlay") {
                            apply_overlay_lock_state(&overlay, saved.is_locked);
                        }
                        st.bus.publish(CoreEvent::SettingsUpdated(saved));
                    }
                }
                "stream" => {
                    let mut next = st.settings.lock().unwrap().clone();
                    next.stream_mode = !next.stream_mode;
                    if let Ok(saved) = st.storage.save_settings(&next) {
                        *st.settings.lock().unwrap() = saved.clone();
                        st.obs_server.update_settings(saved.clone());
                        st.bus.publish(CoreEvent::StreamModeChanged(saved.stream_mode));
                        st.bus.publish(CoreEvent::SettingsUpdated(saved));
                    }
                }
                "clear" => {
                    let _ = st.storage.clear_messages();
                    st.obs_server.clear_messages();
                    st.bus.publish(CoreEvent::ClearMessages);
                }
                "quit" => {
                    let obs = st.obs_server.clone();
                    let connectors = st.connectors.clone();
                    tauri::async_runtime::spawn(async move {
                        connectors.disconnect_all().await;
                        obs.stop().await;
                    });
                    app.exit(0);
                }
                _ => {}
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}
