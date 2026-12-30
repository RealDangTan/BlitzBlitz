//! Cửa sổ chính, và các lệnh điều khiển cửa sổ.

use blitz_core::t;
use crate::Shell;
use crate::commands::Me;
use blitz_core::{Id, web};
use blitz_core::wire::{DeskInfo, Dial, Go, Oops, Song, Win};
use std::sync::Arc;
#[cfg(desktop)]
use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, RunEvent, WebviewUrl, WebviewWindowBuilder};

#[cfg(desktop)]
pub use pc::*;
#[cfg(mobile)]
pub use pocket::*;

pub const MAIN: &str = "main";

/// Có phải cửa sổ chính không. Trên Android, màn mở lại mang tên `main-2`, `main-3`…, xem `pocket::on_run`.
pub fn is_main(label: &str) -> bool {
    label.strip_prefix(MAIN).is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
}

fn build<'a>(shell: &'a Shell, label: &str) -> WebviewWindowBuilder<'a, tauri::Wry, AppHandle> {
    let w = WebviewWindowBuilder::new(&shell.app, label, WebviewUrl::App("index.html".into()));
    outward(w, shell.app.clone())
}

/// Link ra ngoài thì mở bằng trình duyệt của máy. Tauri tự nó chặn mọi cửa sổ mới, nên không có đoạn này thì bấm link nào
/// cũng im lặng.
#[cfg(desktop)]
fn outward(w: WebviewWindowBuilder<'_, tauri::Wry, AppHandle>, _: AppHandle) -> WebviewWindowBuilder<'_, tauri::Wry, AppHandle> {
    w.on_new_window(|url, _| {
        if web::may_open(url.as_str()) {
            std::thread::spawn(move || {
                if let Err(e) = blitz_files::open_web(url.as_str()) {
                    eprintln!("mở link: {e}");
                }
            });
        }
        NewWindowResponse::Deny
    })
}

/// Trên Android, link mở ngay trong khung của app và thay mất cả app, nên phải chặn lại ở đây rồi giao cho máy.
#[cfg(mobile)]
fn outward(w: WebviewWindowBuilder<'_, tauri::Wry, AppHandle>, app: AppHandle) -> WebviewWindowBuilder<'_, tauri::Wry, AppHandle> {
    w.on_navigation(move |url| {
        let own = url.host_str().is_some_and(|h| h.ends_with(".localhost")) || !web::may_open(url.as_str());
        if !own {
            crate::phone::open_web(&app, url.as_str());
        }
        own
    })
}

fn oops(e: tauri::Error) -> Oops {
    Oops(if cfg!(any(target_os = "macos", target_os = "linux")) {
        t!("Máy chưa cho app mở cửa sổ: {e}", e)
    } else {
        t!("Windows chưa cho app mở cửa sổ: {e}", e)
    })
}

#[tauri::command]
pub async fn open_main(shell: Me<'_>, go: Option<Go>) -> Result<(), Oops> {
    let me = shell.inner().clone();
    crate::commands::away(move || open(&me, go).map_err(oops)).await
}

#[cfg(desktop)]
mod pc {
    use super::*;
    use crate::{lock, sandbox};
    use blitz_core::wire::Event;
    use serde::{Deserialize, Serialize};
    use std::time::{Duration, Instant};
    use tauri::{Manager, PhysicalPosition, PhysicalSize, WebviewWindow, WindowEvent};

    const FRAME: &str = "window";
    /// Đóng cửa sổ lâu hơn chừng này thì bỏ hẳn nó đi cho nhẹ máy. Bấm mở lại thì dựng lại từ đầu.
    const FORGET: Duration = Duration::from_secs(600);
    /// Mọi cửa sổ phải dùng đúng một bộ, vì chúng chung một trình duyệt. Dòng đầu là bộ mặc định của Tauri; dòng sau
    /// để chuông nhắc giờ kêu được khi người dùng chưa bấm vào cửa sổ nào.
    const BROWSER: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
                           --autoplay-policy=no-user-gesture-required";

    /// Chỗ đứng của cửa sổ chính ở lần đóng trước, px thật.
    #[derive(Clone, Copy, Serialize, Deserialize)]
    struct Frame {
        at: (i32, i32),
        size: (u32, u32),
        max: bool,
    }

    /// Cỡ cửa sổ chính ở lần mở đầu tiên, vừa với màn hình đang dùng. Đơn vị của Tauri, chưa tính cỡ chữ của Windows.
    struct Fit {
        size: (f64, f64),
        min: (f64, f64),
        max: bool,
    }

    impl Fit {
        /// Cỡ của bản vẽ, và cỡ nhỏ nhất mà bố cục còn đứng vững. Px giao diện.
        const WANT: (f64, f64) = (1440.0, 900.0);
        const LEAST: (f64, f64) = (1000.0, 620.0);

        fn here(shell: &Shell) -> Fit {
            let text = crate::desk::text_scale();
            let room = shell.app.primary_monitor().ok().flatten().map(|m| {
                let area = m.work_area().size.to_logical::<f64>(m.scale_factor());
                (area.width, area.height)
            });
            Fit::into(room.unwrap_or((1920.0, 1040.0)), text)
        }

        fn into(room: (f64, f64), text: f64) -> Fit {
            let within = |(w, h): (f64, f64), part: f64| ((w * text).min(room.0 * part), (h * text).min(room.1 * part));
            let max = Fit::WANT.0 * text > room.0 || Fit::WANT.1 * text > room.1;
            Fit { size: within(Fit::WANT, 0.92), min: within(Fit::LEAST, 0.9), max }
        }
    }

    /// Cài đặt chung cho mọi cửa sổ của app.
    pub fn dress<'a>(
        shell: &'a Shell,
        label: &str,
    ) -> WebviewWindowBuilder<'a, tauri::Wry, AppHandle> {
        let mut args = BROWSER.to_owned();
        // Chỉ bản thử mới mở được cổng cho công cụ kiểm thử điều khiển.
        if let Some(port) = sandbox().and_then(|_| std::env::var("BLITZ_PORT").ok()?.parse::<u16>().ok()) {
            args += &format!(" --remote-debugging-port={port}");
        }
        let mut w = build(shell, label)
            .title("BlitzBlitz")
            .additional_browser_args(&args)
            .zoom_hotkeys_enabled(false)
            .general_autofill_enabled(false)
            // Không tắt thì trang web không nhận được file kéo vào.
            .disable_drag_drop_handler();
        if sandbox().is_some() {
            w = w.data_directory(shell.places.cache.join("webview"));
        }
        w
    }

    /// Lúc app khởi động. Mở cùng Windows thì chỉ nằm ở khay.
    pub fn first(shell: &Arc<Shell>) -> tauri::Result<()> {
        if std::env::args().any(|a| a == "--tray") && shell.home().local.tray {
            return Ok(());
        }
        open(shell, None)
    }

    /// Mở cửa sổ chính, ở `go` nếu có. Không gọi từ một lệnh chạy trên luồng chính.
    pub fn open(shell: &Arc<Shell>, go: Option<Go>) -> tauri::Result<()> {
        *lock(&shell.hidden) = None;
        if let Some(w) = shell.app.get_webview_window(MAIN) {
            w.unminimize()?;
            w.show()?;
            w.set_focus()?;
            if let Some(go) = go {
                shell.tell_to(MAIN, Event::Go(go));
            }
            return Ok(());
        }
        *lock(&shell.go) = go;
        let fit = Fit::here(shell);
        let mut w = dress(shell, MAIN)
            .inner_size(fit.size.0, fit.size.1)
            .min_inner_size(fit.min.0, fit.min.1)
            .maximized(fit.max)
            .center();
        let frame: Option<Frame> = shell.home().store.get(FRAME).ok().flatten();
        let frame = frame.filter(|f| on_screen(shell, f));
        if frame.is_some() {
            w = w.maximized(false).visible(false);
        }
        let w = w.build()?;
        crate::badge::wear(shell, &w);
        if let Some(f) = frame {
            w.set_size(PhysicalSize::new(f.size.0, f.size.1))?;
            w.set_position(PhysicalPosition::new(f.at.0, f.at.1))?;
            if f.max {
                w.maximize()?;
            }
            w.show()?;
            w.set_focus()?;
        }
        let me = shell.clone();
        w.on_window_event(move |e| {
            if let WindowEvent::CloseRequested { api, .. } = e {
                api.prevent_close();
                close(&me);
            }
        });
        Ok(())
    }

    /// Mở từ luồng chính (khay, phím tắt, lần chạy thứ hai): dựng cửa sổ ngay tại đó sẽ đứng máy.
    pub fn open_soon(shell: Arc<Shell>, go: Option<Go>) {
        std::thread::spawn(move || {
            if let Err(e) = open(&shell, go) {
                eprintln!("mở cửa sổ chính: {e}");
            }
        });
    }

    /// Màn hình của lần trước có thể đã rút ra: phải thấy được một mảng thanh tiêu đề thì mới dùng lại chỗ cũ.
    fn on_screen(shell: &Shell, f: &Frame) -> bool {
        let (x, y) = (f.at.0 + f.size.0 as i32 / 2, f.at.1 + 10);
        let screens = shell.app.available_monitors().unwrap_or_default();
        screens.iter().any(|m| {
            let a = m.work_area();
            let within = |v: i32, from: i32, len: u32| v >= from && v < from + len as i32;
            within(x, a.position.x, a.size.width) && within(y, a.position.y, a.size.height)
        })
    }

    fn remember(shell: &Shell, w: &WebviewWindow) {
        let old: Option<Frame> = shell.home().store.get(FRAME).ok().flatten();
        let max = w.is_maximized().unwrap_or(false);
        if w.is_minimized().unwrap_or(true) {
            return;
        }
        let (Ok(at), Ok(size)) = (w.outer_position(), w.inner_size()) else { return };
        let now = Frame { at: (at.x, at.y), size: (size.width, size.height), max };
        // Đang phóng to thì giữ cỡ của lúc chưa phóng to, để thu lại vẫn đúng.
        let kept = if max { old.map_or(now, |o| Frame { max, ..o }) } else { now };
        let _ = shell.home().store.set(FRAME, &kept);
    }

    /// Người dùng bấm đóng: xuống khay, hoặc tắt hẳn nếu họ chọn vậy.
    fn close(shell: &Arc<Shell>) {
        let Some(w) = shell.app.get_webview_window(MAIN) else { return };
        remember(shell, &w);
        if shell.home().local.tray {
            let _ = w.hide();
            *lock(&shell.hidden) = Some(Instant::now());
        } else {
            shell.app.exit(0);
        }
    }

    pub fn forget_hidden(shell: &Shell) {
        let mut hidden = lock(&shell.hidden);
        if hidden.is_some_and(|at| at.elapsed() > FORGET) {
            *hidden = None;
            drop(hidden);
            if let Some(w) = shell.app.get_webview_window(MAIN) {
                let _ = w.destroy();
            }
        }
    }

    pub fn on_run(app: &AppHandle, event: RunEvent) {
        // Bấm icon ở Dock lúc cửa sổ chính đang ẩn. Lớp widget cũng là cửa sổ, nên không hỏi có cửa sổ nào đang hiện.
        #[cfg(target_os = "macos")]
        if let RunEvent::Reopen { .. } = event {
            open_soon(app.state::<Arc<Shell>>().inner().clone(), None);
            return;
        }
        if let RunEvent::ExitRequested { code, api, .. } = event {
            let shell = app.state::<Arc<Shell>>();
            // Không còn cửa sổ nào không có nghĩa là muốn tắt app: nó còn phải nhắc giờ.
            if code.is_none() && shell.home().local.tray {
                api.prevent_exit();
                return;
            }
            if let Some(w) = app.get_webview_window(MAIN).filter(|w| w.is_visible().unwrap_or(false)) {
                remember(&shell, &w);
            }
        }
    }

    #[tauri::command]
    pub fn win(shell: Me<'_>, window: WebviewWindow, what: Win) -> Result<(), Oops> {
        match what {
            Win::Minimize => window.minimize(),
            Win::Maximize if window.is_maximized().unwrap_or(false) => window.unmaximize(),
            Win::Maximize => window.maximize(),
            Win::Drag => window.start_dragging(),
            Win::Close if window.label() == MAIN => {
                close(&shell);
                Ok(())
            }
            Win::Close => window.hide(),
        }
        .map_err(oops)
    }

    #[tauri::command]
    pub fn desk(shell: Me<'_>, window: WebviewWindow) -> DeskInfo {
        shell.desks.info(window.label())
    }

    #[tauri::command]
    pub fn hit(shell: Me<'_>, window: WebviewWindow, zones: Vec<[f64; 4]>, hold: bool) {
        shell.desks.hit(window.label(), zones, hold);
    }

    #[tauri::command]
    pub fn bar(shell: Me<'_>, window: WebviewWindow, open: bool) {
        shell.desks.bar(window.label(), open);
    }

    #[tauri::command]
    pub fn focus(shell: Me<'_>, window: WebviewWindow) {
        shell.desks.focus(&window);
    }

    #[tauri::command]
    pub fn card(shell: Me<'_>, window: WebviewWindow, open: bool) {
        shell.desks.card(window.label(), open);
    }

    #[tauri::command]
    pub fn give_back(shell: Me<'_>) {
        shell.desks.give_back();
    }

    #[tauri::command]
    pub fn idle() -> u32 {
        crate::desk::idle()
    }

    #[tauri::command]
    pub async fn song() -> Result<Option<Song>, Oops> {
        crate::commands::away(|| Ok(crate::music::song())).await
    }

    #[tauri::command]
    pub async fn dial(what: Dial) -> Result<(), Oops> {
        crate::commands::away(move || crate::music::dial(what)).await
    }

    /// Kéo một file đã cất ra ngoài. Người dùng thả xong thì lệnh này mới trả lời.
    #[tauri::command]
    pub async fn drag_out(shell: Me<'_>, id: Id) -> Result<(), Oops> {
        let copy = crate::commands::named_copy(&shell, &id).await?;
        let shell = shell.inner().clone();
        crate::commands::away(move || {
            let lost = |why: String| {
                eprintln!("kéo file ra ngoài: {why}");
                Oops(t!("Chưa kéo được file này ra ngoài. Bạn thử lại nhé.").into())
            };
            let _busy = shell.desks.still();
            let (tell, told) = std::sync::mpsc::channel();
            shell
                .app
                .run_on_main_thread(move || {
                    let _ = tell.send(crate::drag::out(&copy).map_err(|e| e.to_string()));
                })
                .map_err(|e| lost(e.to_string()))?;
            told.recv().map_err(|e| lost(e.to_string()))?.map_err(lost)
        })
        .await
    }

    #[cfg(test)]
    mod tests {
        use super::Fit;

        #[test]
        fn the_first_window_fits_the_screen() {
            // Laptop 1920x1080 phóng 125%, chữ Windows 120%: chỉ còn 1280x720 px giao diện.
            let f = Fit::into((1536.0, 864.0), 1.2);
            assert!(f.max && f.size.0 <= 1536.0 && f.size.1 <= 864.0 && f.min.1 <= 864.0);
            // Màn hình lớn thì đúng cỡ bản vẽ.
            let f = Fit::into((2560.0, 1392.0), 1.0);
            assert_eq!((f.size, f.min, f.max), ((1440.0, 900.0), (1000.0, 620.0), false));
        }
    }
}

#[cfg(mobile)]
mod pocket {
    use super::*;
    use crate::{badge, lock, phone};
    use std::sync::atomic::{AtomicU32, Ordering};
    use tauri::Manager;

    /// Người dùng vuốt bỏ app ngay lúc nó đang mở thì ở đây không còn màn nào để dựng. Không phải lỗi: lần mở sau
    /// [`on_run`] dựng.
    pub fn first(shell: &Arc<Shell>) -> tauri::Result<()> {
        if let Err(e) = build(shell, MAIN).build() {
            eprintln!("dựng màn chính: {e}");
        }
        Ok(())
    }

    pub fn open(shell: &Arc<Shell>, go: Option<Go>) -> tauri::Result<()> {
        if let Some(go) = go {
            shell.tell_main(blitz_core::wire::Event::Go(go));
        }
        Ok(())
    }

    /// Android hủy màn chính khi người dùng vuốt bỏ app, đổi icon, hoặc máy thiếu bộ nhớ. Tauri khi đó muốn thoát cả tiến
    /// trình, và màn vừa được mở lại trong đúng tiến trình ấy sẽ chết theo. Nên tiến trình cứ sống, muốn tắt nó lúc nào là
    /// việc của Android, còn màn mới thì được dựng khung ở đây.
    pub fn on_run(app: &AppHandle, event: RunEvent) {
        match event {
            RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
            RunEvent::ActivityRequested { activity_id, .. } => again(app, activity_id),
            _ => {}
        }
    }

    /// Khung mới phải mang tên mới: màn cũ có thể chưa bị hủy xong, và lúc dọn thì wry gỡ mọi thứ theo tên khung.
    fn again(app: &AppHandle, activity: i32) {
        static TURN: AtomicU32 = AtomicU32::new(2);
        let shell = app.state::<Arc<Shell>>().inner().clone();
        let label = format!("{MAIN}-{}", TURN.fetch_add(1, Ordering::Relaxed));
        if let Err(e) = build(&shell, &label).activity_id(activity).build() {
            eprintln!("dựng lại màn chính: {e}");
            return;
        }
        // Những gì đổi trong lúc không có màn nào thì chưa sang được Kotlin.
        *lock(&shell.badge) = None;
        badge::set(&shell);
        phone::plan(&shell);
    }

    #[tauri::command]
    pub fn win(_what: Win) {}

    #[tauri::command]
    pub fn desk() -> DeskInfo {
        DeskInfo::default()
    }

    #[tauri::command]
    pub fn hit(_zones: Vec<[f64; 4]>, _hold: bool) {}

    #[tauri::command]
    pub fn bar(_open: bool) {}

    #[tauri::command]
    pub fn focus() {}

    #[tauri::command]
    pub fn card(_open: bool) {}

    #[tauri::command]
    pub fn give_back() {}

    #[tauri::command]
    pub fn idle() -> u32 {
        0
    }

    #[tauri::command]
    pub fn song() -> Option<Song> {
        None
    }

    #[tauri::command]
    pub fn dial(_what: Dial) {}

    #[tauri::command]
    pub fn drag_out(_id: Id) {}
}
