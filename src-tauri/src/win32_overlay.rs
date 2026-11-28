use chat_core::OverlayBounds;
use tauri::{PhysicalPosition, PhysicalSize, Position, Size, WebviewWindow};

pub fn apply_overlay_lock_state(overlay: &WebviewWindow, locked: bool) {
    let _ = overlay.set_ignore_cursor_events(locked);
    let _ = overlay.set_always_on_top(true);

    #[cfg(target_os = "windows")]
    apply_win32_overlay_flags(overlay, locked);
}

#[cfg(target_os = "windows")]
fn apply_win32_overlay_flags(overlay: &WebviewWindow, locked: bool) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, HWND_TOPMOST,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, WS_EX_LAYERED, WS_EX_TOOLWINDOW,
        WS_EX_TRANSPARENT,
    };

    let Ok(raw_hwnd) = overlay.hwnd() else {
        return;
    };
    let hwnd = HWND(raw_hwnd.0);
    unsafe {
        let mut ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        ex_style |= (WS_EX_LAYERED.0 | WS_EX_TOOLWINDOW.0) as isize;
        if locked {
            ex_style |= WS_EX_TRANSPARENT.0 as isize;
        } else {
            ex_style &= !(WS_EX_TRANSPARENT.0 as isize);
        }
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex_style);
        let _ = SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

/// Ensures restored bounds fall inside at least one connected monitor so unplugged displays
/// never strand the overlay off-screen.
pub fn clamp_bounds_to_monitors(overlay: &WebviewWindow, mut bounds: OverlayBounds) -> OverlayBounds {
    bounds.width = bounds.width.clamp(240, 1920);
    bounds.height = bounds.height.clamp(220, 1600);

    if let Ok(monitors) = overlay.available_monitors() {
        if monitors.is_empty() {
            return bounds;
        }
        let visible = monitors.iter().any(|m| {
            let pos = m.position();
            let size = m.size();
            let right = pos.x + size.width as i32;
            let bottom = pos.y + size.height as i32;
            bounds.x + 80 > pos.x
                && bounds.x < right - 80
                && bounds.y + 80 > pos.y
                && bounds.y < bottom - 80
        });
        if !visible {
            if let Some(primary) = monitors.first() {
                let p = primary.position();
                bounds.x = p.x + 36;
                bounds.y = p.y + 36;
            }
        }
    }
    bounds
}

pub fn apply_bounds_to_window(overlay: &WebviewWindow, bounds: &OverlayBounds) {
    let _ = overlay.set_position(Position::Physical(PhysicalPosition::new(
        bounds.x, bounds.y,
    )));
    let _ = overlay.set_size(Size::Physical(PhysicalSize::new(
        bounds.width,
        bounds.height,
    )));
}

#[cfg(target_os = "windows")]
pub fn open_url_windows(url: &str) -> Result<(), String> {
    if !chat_core::is_safe_external_url(url) {
        return Err("Blocked unsafe URL scheme".to_string());
    }
    std::process::Command::new("rundll32.exe")
        .args(["url.dll,FileProtocolHandler", url])
        .spawn()
        .map_err(|e| format!("Failed to open URL: {}", e))?;
    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn open_url_windows(_url: &str) -> Result<(), String> {
    Err("Unsupported OS".to_string())
}
