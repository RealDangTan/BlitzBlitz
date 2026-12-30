//! Lớp trên desktop: mỗi màn hình có một cửa sổ trong suốt phủ kín vùng làm việc, chứa thanh widget, các widget
//! ghim, Zét và thẻ nhắc.
//!
//! Giao diện báo những vùng nào là đồ thật ([`Desks::hit`]). Chuột ở trên vùng đó thì cửa sổ nhận chuột, ở chỗ khác
//! thì cho đi xuyên qua xuống app bên dưới. Không có gì để hiện thì cửa sổ ẩn đi cho nhẹ máy.
//!
//! Cửa sổ được hiện, ẩn và đổi kiểu bằng Win32 chứ không qua Tauri: các hàm của Tauri giành bàn phím của app mà
//! người dùng đang gõ.

use crate::{Shell, keys, lock, window};
use blitz_core::wire::{Bar, Corner, Desk as News, DeskInfo, DeskScreen, Drift, Event, WidgetKind};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant};
use tauri::{Manager, Monitor, WebviewWindow};
use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::System::SystemInformation::GetTickCount;
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, GetLastInputInfo, LASTINPUTINFO, VK_LBUTTON};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Chuột vào trong khoảng này tính từ góc nóng thì bắt đầu báo vị trí cho giao diện, px giao diện.
const NEAR: f64 = 60.0;
/// Rời góc rồi vẫn để cửa sổ hiện thêm chừng này, để thanh kịp chạy hoạt ảnh.
const LINGER: Duration = Duration::from_millis(1200);
const LAYOUT_EVERY: Duration = Duration::from_secs(2);

#[derive(Default)]
pub struct Desks {
    list: Mutex<BTreeMap<String, Desk>>,
    /// Mọi màn hình đang cắm.
    screens: Mutex<Vec<DeskScreen>>,
    drift: Mutex<Option<Drifting>>,
    /// App người dùng đang dùng ngay trước khi lớp này xin bàn phím, để trả lại.
    before: AtomicIsize,
    stale: AtomicBool,
    /// Đang có người giữ luồng chính. Xem [`Desks::still`].
    still: Mutex<()>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Rect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

impl Rect {
    fn holds(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }

    fn covers(&self, r: &Rect) -> bool {
        self.x <= r.x && self.y <= r.y && self.x + self.w >= r.x + r.w && self.y + self.h >= r.y + r.h
    }
}

impl From<[i32; 4]> for Rect {
    fn from([x, y, w, h]: [i32; 4]) -> Rect {
        Rect { x, y, w, h }
    }
}

/// Thứ đang được kéo mà con chuột đã sang màn hình khác.
struct Drifting {
    at: (i32, i32),
    /// Nó nằm ở lớp dưới các app khác.
    low: bool,
    /// Cửa sổ đang vẽ nó.
    to: Option<String>,
}

/// Một cửa sổ cần có.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    /// Cả màn hình, và phần không bị taskbar che. Px thật.
    screen: Rect,
    area: Rect,
    scale: f64,
    primary: bool,
    low: bool,
    /// Có góc nóng mở thanh widget không.
    corner: bool,
}

struct Desk {
    window: WebviewWindow,
    hwnd: isize,
    place: Place,
    zones: Vec<[f64; 4]>,
    hold: bool,
    open: bool,
    /// Trang đã dựng xong, vẽ được rồi.
    ready: bool,
    /// Thẻ nhắc đang hiện ở đây.
    card: bool,
    hot: bool,
    /// Còn hiện ít nhất tới lúc này.
    until: Option<Instant>,
    told: (i32, i32),
    shown: bool,
    /// Có app đang phủ kín màn hình này.
    covered: bool,
    through: Option<bool>,
}

impl Desks {
    /// Cài đặt vừa đổi: xếp lại cửa sổ ở nhịp tới.
    pub fn refresh(&self) {
        self.stale.store(true, Ordering::Relaxed);
    }

    /// Giữ trong lúc luồng chính bận lâu, như khi kéo file ra ngoài. Lớp này sẽ không nhờ luồng đó việc gì, nên nhịp của
    /// nó vẫn đều: rời khỏi widget là cửa sổ lại cho chuột đi xuyên, và file rơi đúng vào app bên dưới.
    pub fn still(&self) -> MutexGuard<'_, ()> {
        lock(&self.still)
    }

    pub fn info(&self, label: &str) -> DeskInfo {
        let list = lock(&self.list);
        let Some(d) = list.get(label) else { return DeskInfo::default() };
        let Place { screen, area, scale, primary, low, .. } = d.place;
        let others = lock(&self.screens).iter().filter(|s| Rect::from(s.whole) != screen).copied().collect();
        let whole = [screen.x, screen.y, screen.w, screen.h];
        let here = DeskScreen { whole, at: (area.x, area.y), size: (area.w as u32, area.h as u32), scale, primary };
        DeskInfo { here, low, others }
    }

    pub fn hit(&self, label: &str, zones: Vec<[f64; 4]>, hold: bool) {
        if let Some(d) = lock(&self.list).get_mut(label) {
            d.zones = zones;
            d.hold = hold;
        }
    }

    /// Thứ đang được kéo ở cửa sổ `from` đã sang màn hình khác: chuyển cho cửa sổ cùng lớp ở màn đó vẽ. Trả về bên đó đã vẽ
    /// được chưa. Chưa có cửa sổ thì nhịp tới dựng, xem [`wanted`].
    pub fn drift(&self, shell: &Shell, from: &str, now: Option<Drift>) -> bool {
        let next = now.as_ref().map(|n| {
            let mut list = lock(&self.list);
            let low = list.get(from).is_some_and(|d| d.place.low);
            let there = list.iter_mut().find(|(_, d)| d.ready && d.place.low == low && d.place.screen.holds(n.at.0, n.at.1));
            let to = there.map(|(label, d)| {
                d.until = Some(Instant::now() + LINGER);
                label.clone()
            });
            Drifting { at: n.at, low, to }
        });
        let to = next.as_ref().and_then(|n| n.to.clone());
        let was = std::mem::replace(&mut *lock(&self.drift), next).and_then(|n| n.to);
        if let Some(old) = was.filter(|old| to.as_ref() != Some(old)) {
            shell.tell_to(&old, Event::Drift(None));
        }
        let (Some(to), Some(now)) = (to, now) else {
            // Cần dựng một cửa sổ, hoặc cửa sổ dựng tạm không còn cần nữa.
            self.refresh();
            return false;
        };
        shell.tell_to(&to, Event::Drift(Some(Box::new(now))));
        true
    }

    /// Trang nào dựng xong cũng gọi hàm này một lần.
    pub fn bar(&self, label: &str, open: bool) {
        if let Some(d) = lock(&self.list).get_mut(label) {
            d.ready = true;
            d.open = open;
            d.until = Some(Instant::now() + LINGER);
        }
    }

    pub fn card(&self, label: &str, open: bool) {
        if let Some(d) = lock(&self.list).get_mut(label) {
            d.card = open;
        }
    }

    /// Người dùng vừa bấm phím đóng thẻ nhắc. Trả về cửa sổ đang có thẻ. Coi như thẻ đã đóng luôn, để trang có bị
    /// treo thì phím đó cũng được trả lại cho máy.
    pub fn shut(&self) -> Option<String> {
        let mut list = lock(&self.list);
        let (label, d) = list.iter_mut().find(|(_, d)| d.card)?;
        d.card = false;
        Some(label.clone())
    }

    /// Mọi cửa sổ nằm trên các app khác.
    pub fn on_top(&self) -> Vec<String> {
        lock(&self.list).iter().filter(|(_, d)| !d.place.low).map(|(l, _)| l.clone()).collect()
    }

    pub fn focus(&self, window: &WebviewWindow) {
        let hwnd = lock(&self.list).get(window.label()).map(|d| d.hwnd);
        if let Some(hwnd) = hwnd {
            if let Some(other) = other_app() {
                self.before.store(other, Ordering::Relaxed);
            }
            unsafe { SetForegroundWindow(hwnd as HWND) };
            let _ = window.as_ref().set_focus();
        }
    }

    /// Trả bàn phím về app mà [`Desks::focus`] vừa lấy của nó. Người dùng đã tự bấm sang app khác thì thôi.
    pub fn give_back(&self) {
        let before = self.before.swap(0, Ordering::Relaxed);
        if before != 0 && other_app().is_none() {
            unsafe { SetForegroundWindow(before as HWND) };
        }
    }

    /// Cửa sổ trên cùng của màn hình chính, nơi đặt những thứ mỗi máy chỉ có một cái. Trống khi có app đang phủ kín màn đó.
    /// Cửa sổ được giữ hiện thêm một lát, để thứ sắp mở ra kịp báo vùng của nó.
    pub fn main(&self) -> Option<String> {
        let mut list = lock(&self.list);
        let (label, d) = list.iter_mut().find(|(_, d)| d.place.primary && !d.place.low && !d.covered)?;
        d.until = Some(Instant::now() + LINGER);
        Some(label.clone())
    }

    /// Cửa sổ có thanh widget ở màn hình đang có chuột, để phím tắt mở đúng chỗ người dùng đang nhìn.
    pub fn at_cursor(&self) -> Option<String> {
        let (x, y) = cursor();
        let list = lock(&self.list);
        let high = || list.iter().filter(|(_, d)| !d.place.low);
        let here = high().find(|(_, d)| d.place.screen.holds(x, y) && d.place.corner);
        here.or_else(|| high().find(|(_, d)| d.place.primary)).map(|(l, _)| l.clone())
    }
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

pub fn start(shell: Arc<Shell>) {
    std::thread::Builder::new()
        .name("desktop".into())
        .spawn(move || {
            let mut laid: Option<Instant> = None;
            let mut front = None;
            loop {
                let still = shell.desks.still.try_lock();
                let free = !matches!(still, Err(TryLockError::WouldBlock));
                if free && (shell.desks.stale.swap(false, Ordering::Relaxed) || laid.is_none_or(|at| at.elapsed() > LAYOUT_EVERY)) {
                    layout(&shell);
                    laid = Some(Instant::now());
                }
                let bar = shell.home().local.bar.clone();
                front = if bar.skip_full { full_app(front) } else { None };
                let (busy, card) = pass(&shell, &bar, front);
                if free {
                    keys::hold_shut(&shell, card);
                }
                drop(still);
                std::thread::sleep(Duration::from_millis(if busy { 16 } else { 50 }));
            }
        })
        .expect("máy cấp được luồng");
}

/// So các màn hình đang cắm với các cửa sổ đang có, rồi thêm, bớt, dời cho khớp.
fn layout(shell: &Arc<Shell>) {
    let Ok(found) = shell.app.available_monitors() else { return };
    let main = shell.app.primary_monitor().ok().flatten();
    let screens: Vec<DeskScreen> = found.iter().map(|m| seen(m, main.as_ref())).collect();
    let want = wanted(shell, &screens);
    // Cắm hay rút một màn, hoặc một màn đổi cỡ, thì cửa sổ nào cũng phải tính lại xem mình vẽ những gì.
    let was = std::mem::replace(&mut *lock(&shell.desks.screens), screens.clone());
    let replugged = !was.is_empty() && was != screens;
    if replugged {
        // Mọi trang sắp nạp lại, nên cú kéo dở nào cũng đứt ở đây.
        *lock(&shell.desks.drift) = None;
    }
    // Đang khóa danh sách thì không được gọi sang luồng chính: lệnh `hit` ở đó cũng cần danh sách này.
    let gone: Vec<Desk> = {
        let mut list = lock(&shell.desks.list);
        let names: Vec<String> = list.keys().filter(|l| !want.contains_key(*l)).cloned().collect();
        names.iter().filter_map(|l| list.remove(l)).collect()
    };
    for d in gone {
        let _ = d.window.destroy();
    }
    for (label, place) in want {
        let old = lock(&shell.desks.list).get_mut(&label).map(|d| (d.hwnd, std::mem::replace(&mut d.place, place)));
        match old {
            Some((_, was)) if was == place && !replugged => {}
            Some((hwnd, was)) => {
                put(hwnd, &place);
                if replugged || was.area != place.area || was.scale != place.scale || was.primary != place.primary {
                    // Cỡ hoặc vai trò đổi thì giao diện tính lại từ đầu.
                    if let Some(w) = shell.app.get_webview_window(&label) {
                        let _ = w.eval("location.reload()");
                    }
                }
            }
            None => {
                if let Err(e) = make(shell, &label, place) {
                    eprintln!("cửa sổ {label}: {e}");
                }
            }
        }
    }
}

fn seen(m: &Monitor, main: Option<&Monitor>) -> DeskScreen {
    let area = m.work_area();
    DeskScreen {
        whole: [m.position().x, m.position().y, m.size().width as i32, m.size().height as i32],
        at: (area.position.x, area.position.y),
        size: (area.size.width, area.size.height),
        scale: m.scale_factor() * text_scale(),
        primary: main.is_none_or(|p| p.position() == m.position()),
    }
}

fn wanted(shell: &Shell, screens: &[DeskScreen]) -> BTreeMap<String, Place> {
    let local = shell.home().local.clone();
    let on = |w: &&blitz_core::wire::Widget| w.on && w.desk;
    let note_top = local.widgets.iter().find(|w| w.kind == WidgetKind::Note).is_none_or(|w| w.options.top);
    // Chỗ đứng của mọi thứ đang ghim, và nó nằm trên hay dưới các app khác.
    let mut pins: Vec<((i32, i32), bool)> =
        local.widgets.iter().filter(on).filter_map(|w| Some((w.at?, w.options.top))).collect();
    pins.extend(local.pins.values().map(|at| (*at, note_top)));
    // Thẻ nhắc bị kéo sang màn nào thì màn đó cần cửa sổ. Thẻ luôn nằm trên các app.
    pins.extend(local.card_at.iter().map(|(.., at)| (*at, true)));
    // Thứ đang được kéo sang cũng vậy, để người dùng thấy nó chạy theo chuột ở bên đó.
    pins.extend(lock(&shell.desks.drift).iter().map(|d| (d.at, !d.low)));
    // Thứ chưa có chỗ, hoặc từng nằm trên màn đã rút, thì màn hình chính nhận.
    let homeless_low = local.widgets.iter().filter(on).any(|w| w.at.is_none() && !w.options.top)
        || pins.iter().any(|((x, y), top)| !top && !screens.iter().any(|s| Rect::from(s.whole).holds(*x, *y)));

    let mut out = BTreeMap::new();
    let mut others = 1;
    for &DeskScreen { whole, at, size, scale, primary } in screens {
        let screen = Rect::from(whole);
        let area = Rect { x: at.0, y: at.1, w: size.0 as i32, h: size.1 as i32 };
        let number = if primary { 0 } else { others };
        others += i32::from(!primary);
        let corner = local.bar.on && (primary || local.bar.all_screens);
        let here = |top: bool| pins.iter().any(|((x, y), t)| *t == top && screen.holds(*x, *y));
        let place = Place { screen, area, scale, primary, low: false, corner };
        let label = format!("desk-{number}");
        // Thẻ nhắc của Habit còn ở lại một lát sau khi đã ghi, để ăn mừng và kể nhật ký.
        let card = lock(&shell.desks.list).get(&label).is_some_and(|d| d.card);
        if primary || corner || card || here(true) {
            out.insert(label, place);
        }
        if here(false) || (primary && homeless_low) {
            out.insert(format!("desk-low-{number}"), Place { low: true, corner: false, ..place });
        }
    }
    out
}

fn make(shell: &Arc<Shell>, label: &str, place: Place) -> tauri::Result<()> {
    let window = window::dress(shell, label)
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .always_on_top(!place.low)
        .always_on_bottom(place.low)
        .build()?;
    let hwnd = window.hwnd()?.0 as isize;
    put(hwnd, &place);
    let desk = Desk {
        window,
        hwnd,
        place,
        zones: Vec::new(),
        hold: false,
        open: false,
        ready: false,
        card: false,
        hot: false,
        until: None,
        told: (i32::MIN, 0),
        shown: false,
        covered: false,
        through: None,
    };
    lock(&shell.desks.list).insert(label.into(), desk);
    Ok(())
}

fn put(hwnd: isize, p: &Place) {
    let Rect { x, y, w, h } = p.area;
    unsafe { SetWindowPos(hwnd as HWND, std::ptr::null_mut(), x, y, w, h, SWP_NOACTIVATE | SWP_NOZORDER) };
}

/// Một nhịp: báo vị trí chuột, hiện hay ẩn, nhận chuột hay cho đi xuyên. Trả về có cần nhịp nhanh không, và có thẻ
/// nhắc nào người dùng đang thấy không.
fn pass(shell: &Shell, bar: &Bar, front: Option<Rect>) -> (bool, bool) {
    let (px, py) = cursor();
    let pressed = unsafe { GetAsyncKeyState(VK_LBUTTON as i32) } < 0;
    let (mut busy, mut card) = (false, false);
    let (mut news, mut turns) = (Vec::new(), Vec::new());
    for (label, d) in lock(&shell.desks.list).iter_mut() {
        let p = &d.place;
        let (x, y) = ((px - p.area.x) as f64 / p.scale, (py - p.area.y) as f64 / p.scale);
        let covered = front.is_some_and(|f| f.covers(&p.screen));
        d.covered = covered;
        let near = p.corner && !covered && p.screen.holds(px, py) && near_corner(p, bar.corner, x, y);
        // Đang kéo một thứ của app khác vào góc thì không phải là muốn mở thanh.
        let hot = near && (!pressed || d.hot || d.open);
        if hot || d.hot || d.open {
            d.until = Some(Instant::now() + LINGER);
            if d.told != (px, py) {
                d.told = (px, py);
                news.push((label.clone(), News::Cursor { x, y }));
            }
        }
        d.hot = hot;
        let lingering = d.until.is_some_and(|t| t > Instant::now());
        let show = !covered && (d.hold || d.open || lingering || !d.zones.is_empty());
        let inside = d.hold || d.zones.iter().any(|[l, t, w, h]| x >= *l && x < l + w && y >= *t && y < t + h);
        if d.through != Some(!inside) {
            d.through = Some(!inside);
            turns.push((d.hwnd, !inside));
        }
        unsafe {
            if d.shown != show {
                d.shown = show;
                ShowWindowAsync(d.hwnd as HWND, if show { SW_SHOWNOACTIVATE } else { SW_HIDE });
                if show && !p.low {
                    let keep = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS;
                    SetWindowPos(d.hwnd as HWND, HWND_TOPMOST, 0, 0, 0, 0, keep);
                }
            }
        }
        busy |= show;
        card |= show && d.card;
    }
    // Đổi kiểu cửa sổ phải đợi luồng chính, mà phím ` và lệnh `hit` ở luồng đó lại cần danh sách này: mở khóa rồi mới đổi.
    for (hwnd, through) in turns {
        unsafe { pass_through(hwnd as HWND, through) };
    }
    for (label, what) in news {
        shell.tell_to(&label, Event::Desk(what));
    }
    (busy, card)
}

fn near_corner(p: &Place, corner: Corner, x: f64, y: f64) -> bool {
    let (w, h) = (p.area.w as f64 / p.scale, p.area.h as f64 / p.scale);
    let dx = if corner.is_right() { w - x } else { x };
    let dy = if corner.is_bottom() { h - y } else { y };
    dx < NEAR && dy < NEAR
}

unsafe fn pass_through(hwnd: HWND, on: bool) {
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
fn other_app() -> Option<isize> {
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
fn full_app(before: Option<Rect>) -> Option<Rect> {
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

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect { x: 1920, y: 0, w: 2560, h: 1440 };

    fn place() -> Place {
        let area = Rect { h: 1400, ..SCREEN };
        Place { screen: SCREEN, area, scale: 1.25, primary: false, low: false, corner: true }
    }

    #[test]
    fn the_hot_corner_follows_the_setting_and_reaches_the_true_edge() {
        let p = place();
        assert!(near_corner(&p, Corner::Tl, 0.0, 0.0));
        assert!(!near_corner(&p, Corner::Tl, 100.0, 0.0));
        assert!(near_corner(&p, Corner::Br, 2047.0, 1119.0));
        // Taskbar nằm dưới vùng làm việc, nhưng góc thật của màn hình vẫn phải mở được.
        assert!(near_corner(&p, Corner::Br, 2047.0, 1151.0));
        assert!(!near_corner(&p, Corner::Br, 0.0, 1119.0));
    }

    #[test]
    fn only_an_app_over_the_whole_screen_hides_the_desk() {
        assert!(SCREEN.covers(&SCREEN));
        assert!(!Rect { h: 1400, ..SCREEN }.covers(&SCREEN));
        assert!(!Rect { x: 0, ..SCREEN }.covers(&SCREEN));
    }
}
