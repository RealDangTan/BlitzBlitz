//! Ai đang chạm màn hình: ngón tay, hay lòng bàn tay tì lên lúc cầm bút. Có bút ở gần thì mọi cú chạm khác là lòng bàn
//! tay, và [`guard`] chặn nó trước khi nó tới mặt vẽ, khay công cụ hay bất cứ nút nào.

use super::bench::Bench;
use crate::prelude::*;
use kit::view::Catch;
use std::cell::RefCell;
use wasm_bindgen::JsCast;

/// Bút rời đi chừng này mili giây thì cú chạm tiếp theo mới là ngón tay. Bút lơ lửng sát màn hình vẫn báo chỗ của nó, nên
/// vẫn tính là ở gần.
const NEAR: f64 = 300.0;
/// Bút đang chạm mà im lặng lâu chừng này thì là lỡ mất lúc nó nhấc lên. Không có mốc này thì ngón tay bị chặn mãi.
const LOST: f64 = 3000.0;

/// Một cú chạm vừa xuống thì phải làm gì.
#[derive(Debug, PartialEq)]
enum Press {
    /// Để nó đi tiếp như thường.
    Fine,
    /// Lòng bàn tay: không nơi nào được thấy nó.
    Palm,
    /// Bút xuống lúc tay đang ở trên mặt vẽ: bút giành lấy, việc của tay dừng lại.
    Takes,
}

struct Touches {
    /// Các ngón đang chạm mặt vẽ và chỗ của chúng. Bút không nằm ở đây, nên bút với bàn tay không thành hai ngón để zoom.
    fingers: Vec<(i32, f64, f64)>,
    /// Những cú chạm đang tì trên màn hình mà app bỏ qua cho tới khi chúng nhấc lên.
    palms: Vec<i32>,
    /// Lòng bàn tay vừa nhấc lên. Trình duyệt còn gửi một `click` theo sau nó.
    last: Option<i32>,
    /// Bút đang chạm màn hình.
    down: bool,
    /// Lần cuối thấy bút.
    seen: Option<f64>,
}

impl Touches {
    const NONE: Touches = Touches { fingers: Vec::new(), palms: Vec::new(), last: None, down: false, seen: None };

    fn pen_near(&self, now: f64) -> bool {
        self.seen.is_some_and(|at| now - at < if self.down { LOST } else { NEAR })
    }

    fn press(&mut self, id: i32, kind: &str, now: f64) -> Press {
        match kind {
            "pen" => {
                (self.down, self.seen) = (true, Some(now));
                let had = !self.fingers.is_empty();
                self.palms.extend(self.fingers.drain(..).map(|f| f.0));
                if had { Press::Takes } else { Press::Fine }
            }
            "touch" if self.pen_near(now) => {
                self.palms.push(id);
                Press::Palm
            }
            _ => {
                self.last = None;
                Press::Fine
            }
        }
    }

    /// `held` là đang chạm. Bút di chuyển mà không chạm tức là đang lơ lửng.
    fn slide(&mut self, id: i32, kind: &str, (x, y): (f64, f64), held: bool, now: f64) {
        if kind == "pen" {
            (self.down, self.seen) = (held, Some(now));
        }
        self.fingers.iter_mut().filter(|f| f.0 == id).for_each(|f| *f = (id, x, y));
    }

    fn lift(&mut self, id: i32, kind: &str, now: f64) {
        if kind == "pen" {
            (self.down, self.seen) = (false, Some(now));
        }
        self.fingers.retain(|f| f.0 != id);
        if self.is_palm(id) {
            self.palms.retain(|p| *p != id);
            self.last = Some(id);
        }
    }

    fn join(&mut self, id: i32, x: f64, y: f64) -> usize {
        self.fingers.retain(|f| f.0 != id);
        self.fingers.push((id, x, y));
        self.fingers.len()
    }

    fn is_palm(&self, id: i32) -> bool {
        self.palms.contains(&id) || self.last == Some(id)
    }
}

thread_local! {
    static TOUCHES: RefCell<Touches> = const { RefCell::new(Touches::NONE) };
}

/// Một ngón vừa chạm mặt vẽ. Trả về số ngón đang chạm.
pub fn join(id: i32, x: f64, y: f64) -> usize {
    TOUCHES.with_borrow_mut(|t| t.join(id, x, y))
}

/// Các ngón đang chạm mặt vẽ: số của ngón, và chỗ của nó.
pub fn fingers<T>(read: impl FnOnce(&[(i32, f64, f64)]) -> T) -> T {
    TOUCHES.with_borrow(|t| read(&t.fingers))
}

/// Cú chạm này là lòng bàn tay, đang tì hoặc vừa nhấc lên.
pub fn is_palm(id: i32) -> bool {
    TOUCHES.with_borrow(|t| t.is_palm(id))
}

/// Theo dõi bút và các ngón suốt thời gian mặt vẽ đang mở. Nghe ở cửa sổ và nghe trước mọi nơi khác, nên bàn tay tì lên
/// khay công cụ hay thanh màu cũng không bấm trúng gì.
pub fn guard(b: Bench) {
    fn on_pointer(name: &'static str, f: impl Fn(&ev::PointerEvent) + 'static) -> Catch {
        Catch::new(name, move |e| {
            if let Some(e) = e.dyn_ref::<ev::PointerEvent>() {
                f(e);
            }
        })
    }
    fn hush(e: &web_sys::Event) {
        e.prevent_default();
        e.stop_propagation();
    }
    let press = move |e: &ev::PointerEvent| match TOUCHES.with_borrow_mut(|t| t.press(e.pointer_id(), &e.pointer_type(), clock_ms())) {
        Press::Fine => {}
        Press::Palm => hush(e),
        Press::Takes => {
            b.never_mind("hold");
            b.drop_drag();
            b.moved.set_value(false);
        }
    };
    let slide = |e: &ev::PointerEvent| {
        let at = (e.client_x() as f64, e.client_y() as f64);
        TOUCHES.with_borrow_mut(|t| t.slide(e.pointer_id(), &e.pointer_type(), at, e.buttons() != 0, clock_ms()));
    };
    let lift = |e: &ev::PointerEvent| TOUCHES.with_borrow_mut(|t| t.lift(e.pointer_id(), &e.pointer_type(), clock_ms()));
    let live = StoredValue::new_local(vec![
        on_pointer("pointerdown", press),
        on_pointer("pointermove", slide),
        on_pointer("pointerup", lift),
        on_pointer("pointercancel", lift),
        on_pointer("click", |e| {
            if e.pointer_type() == "touch" && is_palm(e.pointer_id()) {
                hush(e);
            }
        }),
        // Bàn tay tì yên một lúc thì trình duyệt coi là giữ để mở menu.
        Catch::new("contextmenu", |e| {
            if TOUCHES.with_borrow(|t| !t.palms.is_empty()) {
                hush(&e);
            }
        }),
    ]);
    on_cleanup(move || {
        live.try_update_value(Vec::clear);
        TOUCHES.set(Touches::NONE);
    });
}

impl Bench {
    /// Bật hay tắt "Chỉ vẽ bằng bút" cho riêng máy này.
    pub fn set_pen_only(self, on: bool) {
        self.app.set_local(|l| l.pen_only = Some(on));
        self.app.say(if on { t!("Giờ chỉ bút mới vẽ. Ngón tay để di chuyển và thu phóng.") } else { t!("Ngón tay lại vẽ được như bút.") });
    }

    /// Bút vừa chạm mặt vẽ. Lần đầu tiên trên máy này thì tự bật "Chỉ vẽ bằng bút"; người dùng đã tự chọn thì giữ nguyên.
    pub fn meet_pen(self) {
        if self.app.local.with_untracked(|l| l.pen_only.is_none()) {
            self.set_pen_only(true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PEN: i32 = 50;

    #[test]
    fn a_hand_resting_while_writing_does_nothing() {
        let mut t = Touches::NONE;
        assert_eq!(t.press(PEN, "pen", 0.0), Press::Fine);
        assert_eq!(t.press(1, "touch", 20.0), Press::Palm);
        // Nhấc bàn tay lên thì cú `click` theo sau nó cũng là của bàn tay.
        t.lift(1, "touch", 40.0);
        assert!(t.is_palm(1) && t.palms.is_empty());
        t.lift(PEN, "pen", 100.0);
        assert_eq!(t.press(2, "touch", 250.0), Press::Palm);
        // Bút đi rồi thì ngón tay dùng được, kể cả khi bàn tay kia còn tì trên màn hình.
        assert_eq!(t.press(3, "touch", 450.0), Press::Fine);
        assert_eq!((t.join(3, 0.0, 0.0), t.is_palm(2), t.is_palm(3)), (1, true, false));
    }

    #[test]
    fn a_pen_hovering_over_the_screen_is_near() {
        let mut t = Touches::NONE;
        t.slide(PEN, "pen", (0.0, 0.0), false, 1000.0);
        assert_eq!(t.press(1, "touch", 1100.0), Press::Palm);
        assert_eq!(t.press(2, "touch", 1400.0), Press::Fine);
    }

    #[test]
    fn the_pen_takes_over_from_a_hand_that_landed_first() {
        let mut t = Touches::NONE;
        assert_eq!(t.press(1, "touch", 0.0), Press::Fine);
        assert_eq!(t.join(1, 5.0, 5.0), 1);
        assert_eq!(t.press(PEN, "pen", 90.0), Press::Takes);
        assert!(t.fingers.is_empty() && t.is_palm(1));
    }

    #[test]
    fn two_fingers_are_counted_and_followed() {
        let mut t = Touches::NONE;
        t.join(1, 0.0, 0.0);
        assert_eq!(t.join(2, 9.0, 9.0), 2);
        t.slide(2, "touch", (30.0, 40.0), true, 0.0);
        assert_eq!(t.fingers, [(1, 0.0, 0.0), (2, 30.0, 40.0)]);
        t.lift(1, "touch", 0.0);
        assert_eq!((t.fingers.len(), t.is_palm(1)), (1, false));
    }

    #[test]
    fn a_pen_that_vanished_does_not_lock_the_screen() {
        let mut t = Touches::NONE;
        t.press(PEN, "pen", 0.0);
        assert_eq!(t.press(1, "touch", 2000.0), Press::Palm);
        assert_eq!(t.press(2, "touch", 3500.0), Press::Fine);
        assert_eq!(t.press(9, "mouse", 10.0), Press::Fine);
    }
}
