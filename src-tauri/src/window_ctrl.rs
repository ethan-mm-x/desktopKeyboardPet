use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, Position, Size, WebviewWindow,
};

pub const IDLE_W: u32 = 240;
pub const IDLE_H: u32 = 280;
pub const PRACTICE_W: f64 = 820.0;
pub const PRACTICE_H: f64 = 740.0;

pub fn main_window(app: &AppHandle) -> Result<WebviewWindow, String> {
    app.get_webview_window("main")
        .ok_or_else(|| "main window missing".into())
}

pub fn practice_window(app: &AppHandle) -> Result<WebviewWindow, String> {
    app.get_webview_window("practice")
        .ok_or_else(|| "practice window missing".into())
}

fn place_pet_bottom_right(win: &WebviewWindow) -> Result<(), String> {
    let monitor = win
        .current_monitor()
        .map_err(|e| e.to_string())?
        .or(win.primary_monitor().map_err(|e| e.to_string())?)
        .ok_or_else(|| "no monitor".to_string())?;

    let screen = monitor.size();
    let scale = monitor.scale_factor();
    let margin_x = (24.0 * scale).round() as i32;
    // leave room for Dock
    let margin_y = (56.0 * scale).round() as i32;
    let width = (IDLE_W as f64 * scale).round() as i32;
    let height = (IDLE_H as f64 * scale).round() as i32;

    let x = (screen.width as i32 - width - margin_x).max(0);
    let y = (screen.height as i32 - height - margin_y).max(0);

    win.set_position(Position::Physical(PhysicalPosition { x, y }))
        .map_err(|e| e.to_string())
}

pub fn ensure_pet_window(app: &AppHandle) -> Result<(), String> {
    let win = main_window(app)?;
    let _ = win.set_decorations(false);
    let _ = win.set_shadow(false);
    let _ = win.set_always_on_top(true);
    let _ = win.set_resizable(false);
    win.set_size(Size::Logical(LogicalSize {
        width: IDLE_W as f64,
        height: IDLE_H as f64,
    }))
    .map_err(|e| e.to_string())?;
    let _ = place_pet_bottom_right(&win);
    let _ = win.show();
    Ok(())
}

pub fn show_practice(app: &AppHandle) -> Result<(), String> {
    let win = practice_window(app)?;
    let _ = win.set_resizable(true);
    let _ = win.set_decorations(true);
    let _ = win.set_shadow(true);
    // 练习窗不要置顶，否则会干扰 macOS Cmd+Tab 切应用
    let _ = win.set_always_on_top(false);
    win.set_size(Size::Logical(LogicalSize {
        width: PRACTICE_W,
        height: PRACTICE_H,
    }))
    .map_err(|e| e.to_string())?;
    win.show().map_err(|e| e.to_string())?;
    // show first, then center on the active monitor
    win.center().map_err(|e| e.to_string())?;
    let _ = win.set_focus();
    let _ = app.emit("practice-ready", ());
    Ok(())
}

pub fn hide_practice(app: &AppHandle) -> Result<(), String> {
    if let Ok(win) = practice_window(app) {
        let _ = win.hide();
    }
    let _ = app.emit("practice-closed", ());
    Ok(())
}
