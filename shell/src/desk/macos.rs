//! Phần macOS của lớp trên desktop.
//!
//! Mọi tọa độ ở đây là điểm (point) của macOS chứ không phải px thật: các màn hình có thể nét khác nhau, và chỉ tính bằng
//! điểm thì chúng mới nằm cạnh nhau không chồng lên nhau. Một điểm đúng bằng một px giao diện, nên độ phóng luôn là 1.
//!
//! App đang phủ kín màn hình thì macOS cho nó một Space riêng, và cửa sổ của ta tự nó không hiện ở đó.

use super::Rect;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSApplicationActivationOptions, NSRunningApplication, NSWindow, NSWorkspace};
use objc2_core_graphics::{CGEvent, CGEventSource, CGEventSourceStateID, CGEventType, CGMouseButton};
use std::sync::mpsc::channel;
use tauri::{AppHandle, LogicalPosition, LogicalSize, Monitor, WebviewWindow, WebviewWindowBuilder, Wry};

pub type Handle = WebviewWindow;

pub fn handle(window: &WebviewWindow) -> tauri::Result<Handle> {
    Ok(window.clone())
}

/// Hiện ở mọi Space, và bấm vào widget là ăn ngay chứ không phải bấm lần đầu để gọi app lên.
pub fn dress(w: WebviewWindowBuilder<'_, Wry, AppHandle>) -> WebviewWindowBuilder<'_, Wry, AppHandle> {
    w.accept_first_mouse(true).visible_on_all_workspaces(true)
}

/// Các màn hình đang cắm, và màn hình chính. AppKit chỉ cho hỏi trên luồng chính.
pub fn screens(app: &AppHandle) -> Option<(Vec<Monitor>, Option<Monitor>)> {
    let (tell, told) = channel();
    let me = app.clone();
    app.run_on_main_thread(move || {
        let _ = tell.send(me.available_monitors().ok().map(|all| (all, me.primary_monitor().ok().flatten())));
    })
    .ok()?;
    told.recv().ok()?
}

/// Cả màn hình, kể cả phần menu bar và Dock.
pub fn whole(m: &Monitor) -> Rect {
    let (at, size) = (m.position().to_logical::<f64>(m.scale_factor()), m.size().to_logical::<f64>(m.scale_factor()));
    rect(at, size)
}

/// Phần không bị menu bar và Dock che.
pub fn area(m: &Monitor) -> Rect {
    let a = m.work_area();
    rect(a.position.to_logical(m.scale_factor()), a.size.to_logical(m.scale_factor()))
}

fn rect(at: LogicalPosition<f64>, size: LogicalSize<f64>) -> Rect {
    Rect { x: at.x.round() as i32, y: at.y.round() as i32, w: size.width.round() as i32, h: size.height.round() as i32 }
}

pub fn scale(_: &Monitor) -> f64 {
    1.0
}

/// macOS không phóng chữ của trang web theo cài đặt của máy.
pub fn text_scale() -> f64 {
    1.0
}

pub fn put(window: &Handle, area: &Rect) {
    let _ = window.set_size(LogicalSize::new(area.w, area.h));
    let _ = window.set_position(LogicalPosition::new(area.x, area.y));
}

/// Hiện hoặc ẩn mà không giành bàn phím: `show` của Tauri biến cửa sổ thành cửa sổ đang gõ.
pub fn show(window: &Handle, on: bool, _top: bool) {
    if !on {
        let _ = window.hide();
        return;
    }
    let me = window.clone();
    let _ = window.run_on_main_thread(move || {
        if let Ok(ns) = me.ns_window() {
            // SAFETY: `ns_window` trả về NSWindow của chính cửa sổ này, còn sống vì `me` đang giữ nó, và đây là luồng chính.
            unsafe { &*ns.cast::<NSWindow>() }.orderFrontRegardless();
        }
    });
}

pub fn pass_through(window: &Handle, on: bool) {
    let _ = window.set_ignore_cursor_events(on);
}

pub fn to_front(window: &Handle) {
    let _ = window.set_focus();
}

/// Số tiến trình của app đang nhận phím, nếu không phải app này.
pub fn other_app() -> Option<isize> {
    let pid = NSWorkspace::sharedWorkspace().frontmostApplication()?.processIdentifier();
    (pid > 0 && pid as u32 != std::process::id()).then_some(pid as isize)
}

pub fn back_to(pid: isize) {
    let Some(app) = NSRunningApplication::runningApplicationWithProcessIdentifier(pid as i32) else { return };
    // Từ macOS 14, app đang đứng trước phải tự nhường thì app kia mới lên được.
    if objc2::available!(macos = 14.0)
        && let Some(main) = MainThreadMarker::new()
    {
        NSApplication::sharedApplication(main).yieldActivationToApplication(&app);
    }
    app.activateWithOptions(NSApplicationActivationOptions::empty());
}

/// Nút trái của chuột đang được giữ.
pub fn pressed() -> bool {
    CGEventSource::button_state(CGEventSourceStateID::CombinedSessionState, CGMouseButton::Left)
}

/// Người dùng đã không chạm chuột hay bàn phím bao nhiêu giây.
pub fn idle() -> u32 {
    /// `kCGAnyInputEventType`: loại nào cũng tính.
    const ANY: CGEventType = CGEventType(u32::MAX);
    CGEventSource::seconds_since_last_event_type(CGEventSourceStateID::CombinedSessionState, ANY) as u32
}

pub fn cursor() -> (i32, i32) {
    let Some(now) = CGEvent::new(None) else { return (0, 0) };
    let at = CGEvent::location(Some(&now));
    (at.x.floor() as i32, at.y.floor() as i32)
}

pub fn full_app(_before: Option<Rect>) -> Option<Rect> {
    None
}
