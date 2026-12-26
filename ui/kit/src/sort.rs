//! Nhấn giữ một dòng hay cả một thư mục trong dock rồi kéo để đổi chỗ. Dùng chung cho Tasks, Board và Profile.
//!
//! Chuột đi vài điểm ảnh là nhấc lên. Ngón tay thì phải giữ yên một nhịp, không thì là đang cuộn. Các khối chỉ trượt bằng
//! `transform`, không khối nào bị gỡ khỏi trang trong lúc kéo: gỡ đúng khối đang chạm thì trình duyệt cắt luôn cú chạm.

use crate::on::Drag;
use crate::view::{calm_motion, clock_ms};
use leptos::ev::PointerEvent;
use leptos::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Element, HtmlElement};

/// Ngón tay đi quá chừng này thì là đang cuộn, không phải đang giữ.
pub const STILL: f64 = 8.0;
pub const HOLD_MS: u64 = 300;
/// Chuột đi quá chừng này mới tính là kéo, để cú bấm run tay vẫn là bấm.
const START: f64 = 6.0;
/// Khối vừa thả trượt vào chỗ trong chừng này.
const SLIDE_MS: u64 = 160;
/// Dải ở mép trên và mép dưới làm dock cuộn, và tốc độ nhanh nhất, px mỗi giây.
const EDGE: f64 = 56.0;
const FAST: f64 = 620.0;

thread_local! {
    /// Đã có khối nhận cú nhấn này. Board nằm trong thư mục, nên thư mục không nhấc theo.
    static HELD: Cell<bool> = const { Cell::new(false) };
    static LIFTED: Cell<bool> = const { Cell::new(false) };
    /// Các khối đang lệch khỏi chỗ thật của chúng trong trang.
    static MOVED: RefCell<Vec<HtmlElement>> = const { RefCell::new(Vec::new()) };
    static HUSH: Closure<dyn Fn(web_sys::Event)> = Closure::new(|e: web_sys::Event| {
        if LIFTED.get() {
            e.prevent_default();
        }
    });
}

pub fn point(e: &PointerEvent) -> (f64, f64) {
    (e.client_x() as f64, e.client_y() as f64)
}

pub fn far(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// Cuộn ngay một đoạn, không trượt. Trả về khung có nhúc nhích không.
pub fn nudge(el: &Element, left: f64, top: f64) -> bool {
    let old = (el.scroll_left(), el.scroll_top());
    el.set_scroll_left(old.0 + left.round() as i32);
    el.set_scroll_top(old.1 + top.round() as i32);
    old != (el.scroll_left(), el.scroll_top())
}

/// Gọi `step` ở mỗi khung hình, kèm số giây vừa trôi qua, tới khi nó trả về `false`.
pub fn every_frame(step: impl FnMut(f64) -> bool + 'static) {
    fn next(mut step: impl FnMut(f64) -> bool + 'static, last: f64) {
        request_animation_frame(move || {
            let now = clock_ms();
            if step(((now - last) / 1000.0).min(0.05)) {
                next(step, now);
            }
        });
    }
    next(step, clock_ms());
}

/// Các khối còn đứng ở chỗ vừa thả. Giữ tới khi dữ liệu đã theo thứ tự mới rồi bỏ đi; thao tác hỏng thì cũng chỉ cần bỏ đi
/// là chúng về lại chỗ cũ.
pub struct Settle(());

impl Drop for Settle {
    fn drop(&mut self) {
        // Trang được vẽ lại theo dữ liệu mới trước khung hình kế tiếp, nên bỏ `transform` lúc đó thì không khối nào nhúc nhích.
        request_animation_frame(put_back);
    }
}

fn put_back() {
    for e in MOVED.take() {
        let style = HtmlElement::style(&e);
        for name in ["transition", "transform"].into_iter().chain(RAISED.iter().map(|x| x.0)) {
            let _ = style.remove_property(name);
        }
    }
    HELD.set(false);
}

/// Dáng của khối đang cầm trên tay.
const RAISED: [(&str, &str); 5] = [
    ("position", "relative"),
    ("z-index", "6"),
    ("background", "var(--dock)"),
    ("border-radius", "14px"),
    ("box-shadow", "0 10px 22px rgba(35, 40, 74, .24)"),
];

/// Đưa `id` tới chỗ thứ `to` của dãy.
pub fn moved_to(mut all: Vec<String>, id: &str, to: usize) -> Vec<String> {
    all.retain(|x| x != id);
    all.insert(to.min(all.len()), id.to_owned());
    all
}

/// Gọi trong `on:pointerdown` của một khối. `area` là khung chứa cả dãy, `css` chọn các khối trong khung đó từ trên xuống,
/// nên khối ở nhiều tầng khác nhau vẫn chung một dãy. `least` là chỗ cao nhất được đứng vào.
///
/// Thả ở chỗ khác thì `done` nhận chỗ mới trong dãy. Ngón tay nhấc lên rồi thả ngay tại chỗ thì mở menu của khối đó.
///
/// `done` chạy sau khi khối đã trượt vào chỗ. Lúc đó người dùng có thể đã sang tab khác và màn này đã đóng, nên `Memo` và
/// `Signal` của màn phải đọc sẵn trước khi gọi hàm này, đừng đọc trong `done`.
pub fn sort_in(e: &PointerEvent, area: &'static str, css: &'static str, least: usize, done: impl FnOnce(usize, Settle) + 'static) {
    let target = e.target().and_then(|t| t.dyn_into::<Element>().ok());
    let off = target.as_ref().is_some_and(|t| t.closest("input,textarea,[aria-haspopup]").is_ok_and(|b| b.is_some()));
    let Some(mine) = e.current_target().and_then(|t| t.dyn_into::<HtmlElement>().ok()) else { return };
    if e.button() != 0 || off || HELD.replace(true) {
        return;
    }
    let touch = e.pointer_type() != "mouse";
    let live = Rc::new(RefCell::new(Live { from: point(e), at: point(e), waiting: true, moved: false, row: None, catches: vec![] }));
    let lift = {
        let live = live.clone();
        move || lift(&live, &mine, area, css, least)
    };
    if touch {
        let (live, lift) = (live.clone(), lift.clone());
        set_timeout(
            move || {
                if live.borrow().waiting {
                    lift();
                }
            },
            Duration::from_millis(HOLD_MS),
        );
    }
    let end = live.clone();
    Drag::start(
        move |e| {
            let go = {
                let l = &mut *live.borrow_mut();
                l.at = point(&e);
                let far = far(l.at, l.from);
                l.moved |= l.row.is_some() && far > START;
                l.waiting &= !touch || far <= STILL;
                l.waiting && !touch && far > START
            };
            if go {
                lift();
            }
            if live.borrow().row.is_some() {
                e.prevent_default();
                live.borrow_mut().follow();
            }
        },
        move |e| {
            let (row, moved, catches) = {
                let l = &mut *end.borrow_mut();
                l.waiting = false;
                (l.row.take(), l.moved, std::mem::take(&mut l.catches))
            };
            if !catches.is_empty() {
                // Cú bấm trình duyệt gửi theo ngay sau khi thả thì không tính.
                set_timeout(move || drop(catches), Duration::from_millis(60));
            }
            LIFTED.set(false);
            let Some(row) = row else {
                // Đã bấm Esc giữa chừng thì các khối còn đang trượt về, và lúc về tới nơi sẽ tự nhả.
                if MOVED.with_borrow(Vec::is_empty) {
                    HELD.set(false);
                }
                return;
            };
            if e.type_() == "pointercancel" {
                row.go_home();
                return;
            }
            row.land(done);
            if let Some(t) = target.filter(|_| touch && !moved) {
                open_menu(&t, point(&e));
            }
        },
    );
}

struct Live {
    /// Con trỏ đứng ở đâu lúc nhấn, và đang ở đâu.
    from: (f64, f64),
    at: (f64, f64),
    /// Còn có thể nhấc lên. Ngón tay đi trước khi đủ nhịp là đang cuộn, nên thôi.
    waiting: bool,
    /// Đã kéo đi thật từ sau lúc nhấc lên.
    moved: bool,
    row: Option<Row>,
    catches: Vec<Catch>,
}

impl Live {
    fn follow(&mut self) {
        let dy = self.at.1 - self.from.1;
        if let Some(row) = &mut self.row {
            row.follow(dy);
        }
    }
}

fn lift(live: &Rc<RefCell<Live>>, mine: &HtmlElement, area: &str, css: &str, least: usize) {
    live.borrow_mut().waiting = false;
    let Some(row) = Row::read(mine, area, css, least) else { return };
    row.raise();
    LIFTED.set(true);
    let esc = live.clone();
    let hush = |e: &web_sys::Event| {
        e.stop_propagation();
        e.prevent_default();
    };
    let catches = vec![
        Catch::new("click", move |e| hush(&e)),
        // Android gửi menu chuột phải khi giữ lâu, đúng lúc đang cầm khối trên tay.
        Catch::new("contextmenu", move |e| {
            if LIFTED.get() {
                hush(&e);
            }
        }),
        Catch::new("keydown", move |e| {
            let is_esc = e.dyn_ref::<web_sys::KeyboardEvent>().is_some_and(|k| k.key() == "Escape");
            let row = if is_esc { esc.borrow_mut().row.take() } else { None };
            if let Some(row) = row {
                hush(&e);
                LIFTED.set(false);
                row.go_home();
            }
        }),
    ];
    {
        let mut l = live.borrow_mut();
        l.row = Some(row);
        l.catches = catches;
    }
    // Kéo tới mép thì dock cuộn dần, cả khi tay đứng yên.
    let live = live.clone();
    every_frame(move |time| {
        let mut l = live.borrow_mut();
        let (at, dy) = (l.at.1, l.at.1 - l.from.1);
        let Some(row) = &l.row else { return false };
        if row.roll(at, dy, time) {
            l.follow();
        }
        true
    });
}

/// Dãy khối lúc vừa nhấc lên. Mọi số đo là px của trang, tính từ đầu khối trên cùng.
struct Row {
    all: Vec<HtmlElement>,
    tops: Vec<f64>,
    sizes: Vec<f64>,
    mine: usize,
    least: usize,
    /// Đang ở chỗ thứ mấy.
    to: usize,
    /// Màn đang được phóng to bao nhiêu lần.
    k: f64,
    /// Khung cuộn, và nó đang ở đâu lúc nhấc lên.
    scroll: Option<(Element, i32)>,
}

impl Row {
    fn read(mine: &HtmlElement, area: &str, css: &str, least: usize) -> Option<Row> {
        let list = mine.closest(area).ok()??.query_selector_all(css).ok()?;
        let all: Vec<HtmlElement> = (0..list.length()).filter_map(|i| list.item(i)?.dyn_into().ok()).collect();
        let at = all.iter().position(|e| e == mine)?;
        // Chỉ có một chỗ để đứng thì không có gì để xếp.
        if all.len() < least + 2 {
            return None;
        }
        let boxes: Vec<_> = all.iter().map(|e| e.get_bounding_client_rect()).collect();
        let k = Some(boxes[at].height() / mine.offset_height() as f64).filter(|k| k.is_finite() && *k > 0.0).unwrap_or(1.0);
        let first = boxes[0].top();
        Some(Row {
            tops: boxes.iter().map(|b| (b.top() - first) / k).collect(),
            sizes: boxes.iter().map(|b| b.height() / k).collect(),
            mine: at,
            least,
            to: at,
            k,
            scroll: mine.closest("[data-dock-list],aside,[data-scroll]").ok().flatten().map(|e| {
                let top = e.scroll_top();
                (e, top)
            }),
            all,
        })
    }

    fn raise(&self) {
        let slide = if calm_motion() { "none" } else { "transform .18s ease-out" };
        for (i, e) in self.all.iter().enumerate() {
            set(e, "transition", if i == self.mine { "none" } else { slide });
        }
        for (name, value) in RAISED {
            set(&self.all[self.mine], name, value);
        }
        MOVED.set(self.all.clone());
    }

    fn end(&self, i: usize) -> f64 {
        self.tops[i] + self.sizes[i]
    }

    /// Con trỏ đã đi `dy` px trên màn hình.
    fn follow(&mut self, dy: f64) {
        let rolled = self.scroll.as_ref().map_or(0, |(e, from)| e.scroll_top() - from) as f64;
        let (up, down) = (self.tops[self.least] - self.tops[self.mine], self.end(self.all.len() - 1) - self.end(self.mine));
        let dy = (dy / self.k + rolled).clamp(up.min(0.0) - 10.0, down + 10.0);
        set(&self.all[self.mine], "transform", &format!("translateY({dy}px)"));
        let to = landing(&self.tops, &self.sizes, self.mine, self.least, dy);
        if to != self.to {
            self.to = to;
            self.make_room();
        }
    }

    /// Các khối nằm giữa chỗ cũ và chỗ mới nhường đúng bề cao của khối đang cầm.
    fn make_room(&self) {
        let (mine, to) = (self.mine, self.to);
        for (i, e) in self.all.iter().enumerate().filter(|(i, _)| *i != mine) {
            let by = if (mine + 1..=to).contains(&i) {
                self.tops[mine] - self.tops[mine + 1]
            } else if (to..mine).contains(&i) {
                self.end(mine) - self.end(mine - 1)
            } else {
                0.0
            };
            set(e, "transform", &format!("translateY({by}px)"));
        }
    }

    /// Cuộn khung khi con trỏ ở sát mép. Có khi vừa nhấc lên đã ở sát mép, nên phải kéo về phía mép đó thì mới cuộn.
    fn roll(&self, y: f64, dy: f64, time: f64) -> bool {
        let Some((area, _)) = &self.scroll else { return false };
        let b = area.get_bounding_client_rect();
        let deep = if dy > STILL { (y - b.bottom() + EDGE).max(0.0) } else if dy < -STILL { (y - b.top() - EDGE).min(0.0) } else { 0.0 };
        deep != 0.0 && nudge(area, 0.0, (deep / EDGE).clamp(-1.0, 1.0) * FAST * time)
    }

    fn go_home(mut self) {
        self.to = self.mine;
        self.make_room();
        self.land(|_, _| {});
    }

    /// Khối đang cầm trượt vào chỗ trống, rồi `done` ghi thứ tự mới.
    fn land(self, done: impl FnOnce(usize, Settle) + 'static) {
        let (mine, to) = (self.mine, self.to);
        let seat = if to > mine { self.end(to) - self.end(mine) } else { self.tops[to] - self.tops[mine] };
        let calm = calm_motion();
        set(&self.all[mine], "transition", if calm { "none" } else { "transform .16s ease-out" });
        set(&self.all[mine], "transform", &format!("translateY({seat}px)"));
        let slide = Duration::from_millis(if calm { 0 } else { SLIDE_MS });
        set_timeout(move || if to == mine { put_back() } else { done(to, Settle(())) }, slide);
    }
}

/// Khối đang cầm đi `dy` thì đứng vào chỗ thứ mấy: nó vượt một khối khi mép của nó qua giữa khối đó. Chỉ nhìn vào chỗ lúc
/// đầu của các khối, nên chúng trượt qua lại mà kết quả không nhấp nháy.
fn landing(tops: &[f64], sizes: &[f64], mine: usize, least: usize, dy: f64) -> usize {
    let (top, end) = (tops[mine] + dy, tops[mine] + sizes[mine] + dy);
    let middle = |i: usize| tops[i] + sizes[i] / 2.0;
    let down = (mine + 1..tops.len()).take_while(|i| end > middle(*i)).count();
    let up = (least..mine).rev().take_while(|i| top < middle(*i)).count();
    mine + down - up
}

fn set(e: &HtmlElement, name: &str, value: &str) {
    let _ = HtmlElement::style(e).set_property(name, value);
}

/// Bắt một sự kiện trước khi nó tới màn hình. Bỏ đi thì thôi bắt.
struct Catch(&'static str, Closure<dyn FnMut(web_sys::Event)>);

impl Catch {
    fn new(name: &'static str, f: impl FnMut(web_sys::Event) + 'static) -> Catch {
        let run = Closure::<dyn FnMut(web_sys::Event)>::new(f);
        let _ = window().add_event_listener_with_callback_and_bool(name, run.as_ref().unchecked_ref(), true);
        Catch(name, run)
    }
}

impl Drop for Catch {
    fn drop(&mut self) {
        let _ = window().remove_event_listener_with_callback_and_bool(self.0, self.1.as_ref().unchecked_ref(), true);
    }
}

fn open_menu(target: &Element, at: (f64, f64)) {
    let how = web_sys::MouseEventInit::new();
    how.set_bubbles(true);
    how.set_cancelable(true);
    how.set_client_x(at.0 as i32);
    how.set_client_y(at.1 as i32);
    if let Ok(e) = web_sys::MouseEvent::new_with_mouse_event_init_dict("contextmenu", &how) {
        let _ = target.dispatch_event(&e);
    }
}

/// Đang cầm một khối trên tay thì ngón tay không cuộn khung này. Trình duyệt chỉ nghe hàm đã gắn từ trước lúc chạm, nên
/// gắn sẵn khi khung vừa hiện.
pub fn still_while_sorting(area: &Element) {
    let how = web_sys::AddEventListenerOptions::new();
    how.set_passive(false);
    HUSH.with(|hush| {
        let _ = area.add_event_listener_with_callback_and_add_event_listener_options("touchmove", hush.as_ref().unchecked_ref(), &how);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_takes_a_seat_once_its_edge_is_past_the_middle() {
        // Bốn dòng 48 px cách nhau 2 px, đang cầm dòng thứ hai.
        let (tops, sizes) = ([0.0, 50.0, 100.0, 150.0], [48.0; 4]);
        let at = |dy: f64| landing(&tops, &sizes, 1, 0, dy);
        assert_eq!([at(-500.0), at(-27.0), at(-25.0), at(0.0), at(25.0), at(27.0), at(77.0), at(900.0)], [0, 0, 1, 1, 1, 2, 3, 3]);
    }

    #[test]
    fn a_tall_folder_passes_a_short_one_without_travelling_its_own_height() {
        let (tops, sizes) = ([0.0, 402.0, 452.0], [400.0, 48.0, 48.0]);
        assert_eq!([20.0, 30.0, 80.0].map(|dy| landing(&tops, &sizes, 0, 0, dy)), [0, 1, 2]);
        assert_eq!([-20.0, -30.0, -300.0].map(|dy| landing(&tops, &sizes, 1, 0, dy)), [1, 1, 0]);
    }

    #[test]
    fn a_board_never_goes_above_the_first_folder_name() {
        assert_eq!(landing(&[0.0, 48.0, 88.0], &[48.0, 40.0, 40.0], 2, 1, -900.0), 1);
    }

    #[test]
    fn the_rest_keep_their_order() {
        let all = || ["a", "b", "c"].map(str::to_owned).to_vec();
        assert_eq!(moved_to(all(), "c", 0), ["c", "a", "b"]);
        assert_eq!(moved_to(all(), "a", 2), ["b", "c", "a"]);
        assert_eq!(moved_to(all(), "a", 9), ["b", "c", "a"]);
    }
}
