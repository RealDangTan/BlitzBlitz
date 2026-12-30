//! Lớp trên desktop: mỗi màn hình có một cửa sổ trong suốt phủ kín vùng làm việc, chứa thanh widget, các widget
//! ghim, Zét và thẻ nhắc.
//!
//! Giao diện báo những vùng nào là đồ thật ([`Desks::hit`]). Chuột ở trên vùng đó thì cửa sổ nhận chuột, ở chỗ khác
//! thì cho đi xuyên qua xuống app bên dưới. Không có gì để hiện thì cửa sổ ẩn đi cho nhẹ máy.
//!
//! Mọi lời gọi thẳng tới hệ điều hành nằm trong [`os`]: `desk/windows.rs` và `desk/macos.rs`. Linux chưa có lớp này, xem
//! `desk_off.rs`.

// Tay cầm cửa sổ là một con số trên Windows, nhưng là một món phải `clone` trên macOS.
#![cfg_attr(windows, allow(clippy::clone_on_copy))]

use crate::{Shell, keys, lock, window};
use blitz_core::wire::{Bar, Corner, Desk as News, DeskInfo, Event, WidgetKind};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant};
use tauri::{Manager, Monitor, WebviewWindow};

#[cfg_attr(windows, path = "desk/windows.rs")]
#[cfg_attr(target_os = "macos", path = "desk/macos.rs")]
mod os;

pub use os::{cursor, idle, text_scale};

/// Chuột vào trong khoảng này tính từ góc nóng thì bắt đầu báo vị trí cho giao diện, px giao diện.
const NEAR: f64 = 60.0;
/// Rời góc rồi vẫn để cửa sổ hiện thêm chừng này, để thanh kịp chạy hoạt ảnh.
const LINGER: Duration = Duration::from_millis(1200);
const LAYOUT_EVERY: Duration = Duration::from_secs(2);

#[derive(Default)]
pub struct Desks {
    list: Mutex<BTreeMap<String, Desk>>,
    /// Mọi màn hình đang cắm, cả phần taskbar.
    screens: Mutex<Vec<Rect>>,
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
    handle: os::Handle,
    place: Place,
    zones: Vec<[f64; 4]>,
    hold: bool,
    open: bool,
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
        let Some(d) = list.get(label) else { return DeskInfo { scale: 1.0, ..DeskInfo::default() } };
        let Place { screen, area, scale, primary, low, .. } = d.place;
        let others = lock(&self.screens).iter().filter(|s| **s != screen).map(|s| [s.x, s.y, s.w, s.h]).collect();
        DeskInfo { primary, at: (area.x, area.y), size: (area.w as u32, area.h as u32), scale, low, others }
    }

    pub fn hit(&self, label: &str, zones: Vec<[f64; 4]>, hold: bool) {
        if let Some(d) = lock(&self.list).get_mut(label) {
            d.zones = zones;
            d.hold = hold;
        }
    }

    pub fn bar(&self, label: &str, open: bool) {
        if let Some(d) = lock(&self.list).get_mut(label) {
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
        let handle = lock(&self.list).get(window.label()).map(|d| d.handle.clone());
        if let Some(handle) = handle {
            if let Some(other) = os::other_app() {
                self.before.store(other, Ordering::Relaxed);
            }
            os::to_front(&handle);
            let _ = window.as_ref().set_focus();
        }
    }

    /// Trả bàn phím về app mà [`Desks::focus`] vừa lấy của nó. Người dùng đã tự bấm sang app khác thì thôi.
    pub fn give_back(&self) {
        let before = self.before.swap(0, Ordering::Relaxed);
        if before != 0 && os::other_app().is_none() {
            os::back_to(before);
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
                front = if bar.skip_full { os::full_app(front) } else { None };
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
    let Some((screens, main)) = os::screens(&shell.app) else { return };
    let want = wanted(shell, &screens, main.as_ref());
    // Cắm hay rút một màn thì cửa sổ nào cũng phải tính lại xem mình vẽ những gì.
    let replugged = {
        let now: Vec<Rect> = screens.iter().map(os::whole).collect();
        let was = std::mem::replace(&mut *lock(&shell.desks.screens), now.clone());
        !was.is_empty() && was != now
    };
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
        let old = lock(&shell.desks.list).get_mut(&label).map(|d| (d.handle.clone(), std::mem::replace(&mut d.place, place)));
        match old {
            Some((_, was)) if was == place && !replugged => {}
            Some((handle, was)) => {
                os::put(&handle, &place.area);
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

fn wanted(shell: &Shell, screens: &[Monitor], main: Option<&Monitor>) -> BTreeMap<String, Place> {
    let local = shell.home().local.clone();
    let on = |w: &&blitz_core::wire::Widget| w.on && w.desk;
    let note_top = local.widgets.iter().find(|w| w.kind == WidgetKind::Note).is_none_or(|w| w.options.top);
    // Chỗ đứng của mọi thứ đang ghim, và nó nằm trên hay dưới các app khác.
    let mut pins: Vec<((i32, i32), bool)> =
        local.widgets.iter().filter(on).filter_map(|w| Some((w.at?, w.options.top))).collect();
    pins.extend(local.pins.values().map(|at| (*at, note_top)));
    // Thẻ nhắc bị kéo sang màn nào thì màn đó cần cửa sổ. Thẻ luôn nằm trên các app.
    pins.extend(local.card_at.iter().map(|(.., at)| (*at, true)));
    // Thứ chưa có chỗ, hoặc từng nằm trên màn đã rút, thì màn hình chính nhận.
    let homeless_low = local.widgets.iter().filter(on).any(|w| w.at.is_none() && !w.options.top)
        || pins.iter().any(|((x, y), top)| !top && !screens.iter().any(|m| os::whole(m).holds(*x, *y)));

    let mut out = BTreeMap::new();
    let mut others = 1;
    for m in screens {
        let primary = main.is_none_or(|p| p.position() == m.position());
        let (screen, area) = (os::whole(m), os::area(m));
        let number = if primary { 0 } else { others };
        others += i32::from(!primary);
        let corner = local.bar.on && (primary || local.bar.all_screens);
        let here = |top: bool| pins.iter().any(|((x, y), t)| *t == top && screen.holds(*x, *y));
        let place = Place { screen, area, scale: os::scale(m), primary, low: false, corner };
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
    let window = os::dress(window::dress(shell, label))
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
    let handle = os::handle(&window)?;
    os::put(&handle, &place.area);
    let desk = Desk {
        window,
        handle,
        place,
        zones: Vec::new(),
        hold: false,
        open: false,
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

/// Một nhịp: báo vị trí chuột, hiện hay ẩn, nhận chuột hay cho đi xuyên. Trả về có cần nhịp nhanh không, và có thẻ
/// nhắc nào người dùng đang thấy không.
fn pass(shell: &Shell, bar: &Bar, front: Option<Rect>) -> (bool, bool) {
    let (px, py) = cursor();
    let pressed = os::pressed();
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
            turns.push((d.handle.clone(), !inside));
        }
        if d.shown != show {
            d.shown = show;
            os::show(&d.handle, show, !p.low);
        }
        busy |= show;
        card |= show && d.card;
    }
    // Đổi kiểu cửa sổ phải đợi luồng chính, mà phím ` và lệnh `hit` ở luồng đó lại cần danh sách này: mở khóa rồi mới đổi.
    for (handle, through) in turns {
        os::pass_through(&handle, through);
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
