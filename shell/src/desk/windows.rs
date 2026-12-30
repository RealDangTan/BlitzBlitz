//! Phần Windows của lớp trên desktop. Cửa sổ được hiện, ẩn và đổi kiểu bằng Win32 chứ không qua Tauri: các hàm của Tauri
//! giành bàn phím của app mà người dùng đang gõ.

use super::Rect;
use tauri::{AppHandle, Monitor, WebviewWindow, WebviewWindowBuilder, Wry};
use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::System::SystemInformation::GetTickCount;
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, GetLastInputInfo, LASTINPUTINFO, VK_LBUTTON};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// HWND của cửa sổ.
pub type Handle = isize;

pub fn handle(window: &WebviewWindow) -> tauri::Result<Handle> {
    Ok(window.hwnd()?.0 as isize)
}

pub fn dress(w: WebviewWindowBuilder<'_, Wry, AppHandle>) -> WebviewWindowBuilder<'_, Wry, AppHandle> {
    w
}

/// Các màn hình đang cắm, và màn hình chính.
pub fn screens(app: &AppHandle) -> Option<(Vec<Monitor>, Option<Monitor>)> {
    Some((app.available_monitors().ok()?, app.primary_monitor().ok().flatten()))
}

/// Phần không bị taskbar che.
pub fn area(m: &Monitor) -> Rect {
    let a = m.work_area();
    Rect { x: a.position.x, y: a.position.y, w: a.size.width as i32, h: a.size.height as i32 }
}

pub fn scale(m: &Monitor) -> f64 {
    m.scale_factor() * text_scale()
}

/// Cả màn hình, kể cả phần taskbar.
pub fn whole(m: &Monitor) -> Rect {
    Rect { x: m.position().x, y: m.position().y, w: m.size().width as i32, h: m.size().height as i32 }
}

/// Cỡ chữ người dùng đặt trong Windows, 1.0 là bình thường. WebView2 phóng cả trang theo số này, còn Tauri thì chỉ
/// biết độ phóng của màn hình.
pub fn text_scale() -> f64 {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (key, name) = (wide(r"Software\Microsoft\Accessibility"), wide("TextScaleFactor"));
    let (mut percent, mut size) = (0u32, 4u32);
    let read = unsafe {
        let to = (&raw mut percent).cast();
        RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), to, &mut size)
    };
    if read == 0 { percent.clamp(100, 225) as f64 / 100.0 } else { 1.0 }
}

pub fn put(hwnd: &Handle, area: &Rect) {
    let Rect { x, y, w, h } = *area;
    unsafe { SetWindowPos(*hwnd as HWND, std::ptr::null_mut(), x, y, w, h, SWP_NOACTIVATE | SWP_NOZORDER) };
}

/// Hiện hoặc ẩn mà không giành bàn phím. `top` là cửa sổ nằm trên mọi app.
pub fn show(hwnd: &Handle, on: bool, top: bool) {
    let hwnd = *hwnd as HWND;
    unsafe {
        ShowWindowAsync(hwnd, if on { SW_SHOWNOACTIVATE } else { SW_HIDE });
        if on && top {
            let keep = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS;
            SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, keep);
        }
    }
}

pub fn to_front(hwnd: &Handle) {
    unsafe { SetForegroundWindow(*hwnd as HWND) };
}

pub fn back_to(app: isize) {
    unsafe { SetForegroundWindow(app as HWND) };
}

/// Nút trái của chuột đang được giữ.
pub fn pressed() -> bool {
    unsafe { GetAsyncKeyState(VK_LBUTTON as i32) < 0 }
}

/// Cho chuột đi xuyên qua cửa sổ, hay nhận chuột.
pub fn pass_through(hwnd: &Handle, on: bool) {
    let hwnd = *hwnd as HWND;
    let bits = (WS_EX_TRANSPARENT | WS_EX_LAYERED) as isize;
    unsafe {
        let old = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let new = if on { old | bits } else { old & !bits };
        if old != new {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new);
        }
    }
}

/// Cửa sổ đang có bàn phím, nếu nó là của app khác.
pub fn other_app() -> Option<isize> {
    unsafe {
        let hwnd = GetForegroundWindow();
        let mut pid = 0;
        if hwnd.is_null() || GetWindowThreadProcessId(hwnd, &mut pid) == 0 {
            return None;
        }
        (pid != GetCurrentProcessId()).then_some(hwnd as isize)
    }
}

/// Người dùng đã không chạm chuột hay bàn phím bao nhiêu giây.
pub fn idle() -> u32 {
    let mut last = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    // Cả hai số đều đếm mili giây từ lúc bật máy và cùng quay về 0 sau 49 ngày, nên trừ kiểu quay vòng.
    unsafe { if GetLastInputInfo(&mut last) == 0 { 0 } else { GetTickCount().wrapping_sub(last.dwTime) / 1000 } }
}

pub fn cursor() -> (i32, i32) {
    let mut p = POINT { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut p) };
    (p.x, p.y)
}

/// Khung của app đang chiếm trọn một màn hình, như khi xem phim hay chơi game. Người dùng bấm sang màn hình khác thì
/// app đó vẫn chiếm màn hình của nó, nên nhớ lại khung cũ cho tới khi có app khác hiện lên trên đúng màn hình đó.
pub fn full_app(before: Option<Rect>) -> Option<Rect> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return before;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == GetCurrentProcessId() {
            return before;
        }
        let mut name = [0u16; 64];
        let len = GetClassNameW(hwnd, name.as_mut_ptr(), name.len() as i32).max(0) as usize;
        let name = String::from_utf16_lossy(&name[..len]);
        // Bấm ra nền desktop cũng là một cửa sổ phủ kín màn hình.
        if ["Progman", "WorkerW", "Shell_TrayWnd", "XamlExplorerHostIslandWindow"].contains(&name.as_str()) {
            return None;
        }
        let framed = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32 & WS_CAPTION == WS_CAPTION;
        let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        if framed || GetWindowRect(hwnd, &mut r) == 0 {
            return None;
        }
        Some(Rect { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top })
    }
}
